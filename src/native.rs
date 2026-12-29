//! Supervise a single disposable checkout. No arbitrary selectors or commands.
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader, IsTerminal, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

fn state() -> io::Result<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) {
        "LOCALAPPDATA"
    } else {
        "HOME"
    })
    .map(PathBuf::from)
    .filter(|p| p.is_absolute())
    .ok_or(io::ErrorKind::NotFound)?;
    let dir = home.join(".skyvektor");
    let builder = &mut fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    if let Err(e) = builder.create(&dir)
        && e.kind() != io::ErrorKind::AlreadyExists
    {
        return Err(e);
    }
    let metadata = dir.symlink_metadata()?;
    if !metadata.is_dir() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.mode() & 0o077 != 0 || metadata.uid() != home.metadata()?.uid() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
    }
    Ok(dir)
}
fn sync(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}
fn marker(dir: &Path, name: &str) -> io::Result<()> {
    let mut f = File::create_new(dir.join(name))?;
    writeln!(f, "{}", uuid::Uuid::new_v4())?;
    f.sync_all()?;
    sync(dir)
}
fn guard(dir: &Path, deadline: Instant) -> io::Result<()> {
    if Instant::now() >= deadline || dir.join("stop").try_exists()? {
        return Err(io::ErrorKind::Interrupted.into());
    }
    Ok(())
}
fn receive<T>(rx: &mpsc::Receiver<T>, dir: &Path, deadline: Instant) -> io::Result<T> {
    loop {
        guard(dir, deadline)?;
        match rx.recv_timeout(Duration::from_millis(40)) {
            Ok(data) => return Ok(data),
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            Err(_) => (),
        }
    }
}
fn helper() -> Command {
    #[cfg(windows)]
    {
        let windows =
            PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()));
        let mut c = Command::new(windows.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
        c.args([
            "-NoProfile",
            "-NonInteractive",
            "-STA",
            "-Command",
            &format!(
                "& {{\n{}\n}} -Broker",
                include_str!("../tools/windows_fixture.ps1")
            ),
        ]);
        c
    }
    #[cfg(not(windows))]
    {
        let mut c = Command::new("/usr/bin/python3");
        c.args([
            "-I",
            "-c",
            include_str!("../tools/gtk_fixture.py"),
            "embedded",
        ]);
        c
    }
}
fn supervise(dir: &Path, invoke: bool) -> io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(20);
    guard(dir, deadline)?;
    let mut child = helper()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut input = child.stdin.take().unwrap();
    let output = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str::<Value>(&line)
                && tx.send(v).is_err()
            {
                break;
            }
        }
    });
    let result = (|| {
        #[cfg(not(windows))]
        writeln!(input, "{}", json!(include_str!("../tools/gtk_fixture.py")))?;
        let backend = if cfg!(windows) { "uia" } else { "atspi" };
        let report = receive(&rx, dir, deadline)?;
        if report != json!({"backend":backend,"status":"inspected","counter":0,"protected":true}) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        println!("{report}");
        if !invoke {
            return Ok(());
        }
        let (send, reply) = mpsc::channel();
        eprintln!(
            "Disposable checkout · Add to cart once (0 → 1). Type ADD to approve within this session."
        );
        thread::spawn(move || {
            let mut answer = String::new();
            if io::stdin().read_line(&mut answer).is_ok() {
                let _ = send.send(answer);
            }
        });
        if receive(&reply, dir, deadline)?.trim() != "ADD" {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        guard(dir, deadline)?;
        marker(dir, "pending")?;
        guard(dir, deadline)?;
        writeln!(input, "approve")?;
        let verified = receive(&rx, dir, deadline)?;
        if verified != json!({"status":"verified","counter":1}) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        fs::rename(dir.join("pending"), dir.join("verified"))?;
        sync(dir)?;
        println!("{verified}");
        Ok(())
    })();
    drop(input);
    // Give the helper time to close its owned window on EOF.
    if result.is_ok() {
        for _ in 0..25 {
            if child.try_wait()?.is_some() {
                return result;
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
    let _ = child.kill();
    child.wait()?;
    result
}
pub fn run(command: &str) -> io::Result<()> {
    let dir = state()?;
    let stop = dir.join("stop");
    let pending = dir.join("pending");
    match command {
        "status" => {
            println!(
                "{}",
                json!({"stopped":stop.try_exists()?,"outcome_unknown":pending.try_exists()?,"verified_before":dir.join("verified").try_exists()?})
            );
            return Ok(());
        }
        "stop" => {
            if !stop.try_exists()? {
                marker(&dir, "stop")?
            }
            println!("{}", json!({"status":"stopped"}));
            return Ok(());
        }
        "inspect" | "invoke" | "resume" => (),
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    }
    let lock = File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("writer"))?;
    lock.try_lock().map_err(io::Error::from)?;
    if command != "inspect" && !io::stdin().is_terminal() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    if pending.try_exists()? {
        println!("{}", json!({"status":"outcome_unknown"}));
        return Err(io::ErrorKind::WouldBlock.into());
    }
    if command == "resume" {
        fs::remove_file(stop)?;
        return sync(&dir);
    }
    supervise(&dir, command == "invoke")
}
