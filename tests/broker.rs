use std::fs::{self, File};
use std::process::{Command, Stdio};
#[test]
fn stop_is_independent_and_uncertain_effects_block_reentry() {
    let home = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    fs::create_dir(&home).unwrap();
    let run = |cmd: &str| {
        Command::new(env!("CARGO_BIN_EXE_skyvektor"))
            .env("HOME", &home)
            .env("LOCALAPPDATA", &home)
            .stdin(Stdio::null())
            .args(["native", cmd])
            .output()
            .unwrap()
    };
    assert!(run("status").status.success());
    assert!(!run("invoke").status.success());
    let dir = home.join(".skyvektor");
    let writer = File::options()
        .read(true)
        .write(true)
        .open(dir.join("writer"))
        .unwrap();
    writer.try_lock().unwrap();
    assert!(!run("inspect").status.success());
    assert!(run("stop").status.success());
    drop(writer);
    assert!(!run("inspect").status.success());
    assert!(!run("resume").status.success());
    fs::remove_file(dir.join("stop")).unwrap();
    File::create_new(dir.join("pending")).unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&run("inspect").stdout).unwrap()["status"],
        "outcome_unknown"
    );
    fs::remove_dir_all(home).unwrap();
}
