use serde_json::{Value, json};
use skyvektor::{Profile, Session, suite};
use std::io::{self, BufRead, Read, Write};
use std::process::ExitCode;

fn emit(value: Value) -> Result<(), ()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{value}").map_err(|_| ())
}
fn run() -> Result<(), ()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    if let ["test", "run", path] = args.as_slice() {
        let mut input = String::new();
        let n = std::fs::File::open(path)
            .map_err(|_| ())?
            .take(65537)
            .read_to_string(&mut input)
            .map_err(|_| ())?;
        if n > 65536 {
            return Err(());
        }
        return match suite::run(&input) {
            Ok(report) => emit(report),
            Err(report) => {
                emit(report)?;
                Err(())
            }
        };
    }
    let mut desktop = Session::new(Profile::DryRun, args.get(1) == Some(&"--fixture"));
    match args.as_slice() {
        ["doctor"] => {
            emit(json!({"backend":"mock","profile":"dry_run","native":false,"mcp":false}))
        }
        ["inspect"] | ["inspect", "--fixture"] => emit(desktop.inspect()),
        ["act", "--fixture"] => {
            emit(desktop.inspect())?;
            let mut stdin = io::stdin().lock();
            loop {
                let mut line = String::new();
                let n = stdin
                    .by_ref()
                    .take(4097)
                    .read_line(&mut line)
                    .map_err(|_| ())?;
                if n == 0 {
                    break;
                }
                if n > 4096 {
                    return Err(());
                }
                match line.trim() {
                    "stop" => {
                        emit(json!({"status":desktop.stop()}))?;
                        break;
                    }
                    "inspect" => emit(desktop.inspect())?,
                    _ => {
                        let req = serde_json::from_str(&line).map_err(|_| ())?;
                        emit(json!({"status":desktop.act(&req)}))?
                    }
                }
            }
            Ok(())
        }
        _ => Err(()),
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(()) => {
            eprintln!(
                "Request failed. Use doctor, inspect [--fixture], act --fixture or test run <file>."
            );
            ExitCode::FAILURE
        }
    }
}
