use serde_json::Value;
use std::process::Command;

#[test]
fn checkout_suites() {
    for name in [
        "checkout",
        "ambiguous",
        "lost-reply",
        "unresolved",
        "spanish",
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_skyvektor"))
            .args(["test", "run", &format!("examples/{name}.skytest.toml")])
            .output()
            .unwrap();
        assert!(out.status.success(), "{name}");
        let result: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(result["status"], "passed");
    }
}

#[test]
fn interactive_session_denies_execution_and_stops() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;
    let mut child = Command::new(env!("CARGO_BIN_EXE_skyvektor"))
        .args(["act", "--fixture"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut read = || serde_json::from_str::<Value>(&lines.next().unwrap().unwrap()).unwrap();
    let snapshot = read()["snapshot_id"].clone();
    for (mode, expected) in [("preview", "preview"), ("execute", "denied")] {
        writeln!(input,"{}",serde_json::json!({"action":"invoke","mode":mode,"operation_id":mode,"target":{"snapshot_id":snapshot,"control_id":12}})).unwrap();
        assert_eq!(read()["status"], expected);
    }
    writeln!(input, "stop").unwrap();
    assert_eq!(read()["status"], "stopped");
    assert!(child.wait().unwrap().success());
}
#[test]
fn malformed_input_is_never_echoed() {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new(env!("CARGO_BIN_EXE_skyvektor"))
        .args(["act", "--fixture"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "private-sentinel").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(!out.status.success());
    for stream in [out.stdout, out.stderr] {
        assert!(!String::from_utf8_lossy(&stream).contains("private-sentinel"));
    }
}

#[test]
fn junit_reports_failure_without_echoing_input() {
    let path = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let broken = include_str!("../examples/checkout.skytest.toml").replacen(
        "counter = 0",
        "counter = 42",
        1,
    );
    std::fs::write(&path, broken).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_skyvektor"))
        .args(["test", "run"])
        .arg(&path)
        .arg("--junit")
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(!out.status.success());
    let xml = String::from_utf8(out.stdout).unwrap();
    assert!(xml.contains("failures=\"1\"") && xml.contains("<failure "));
    assert!(!xml.contains("checkout_requires_a_person"));
}

#[test]
fn junit_matches_all_checkout_steps() {
    let out = Command::new(env!("CARGO_BIN_EXE_skyvektor"))
        .args(["test", "run", "examples/checkout.skytest.toml", "--junit"])
        .output()
        .unwrap();
    let xml = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success());
    assert_eq!(xml.matches("<testcase ").count(), 5);
    assert!(xml.contains("approval_required") && xml.contains("verified"));
}
