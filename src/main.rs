mod mcp;
mod native;
mod teach;
fn doctor() -> serde_json::Value {
    serde_json::json!({"status":"ok","backend":"mock","profile":"dry_run","native":false,"native_fixture_cli":cfg!(any(windows,target_os="linux")),"mcp":true})
}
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
    if let ["test", "run", path] | ["test", "run", path, "--junit"] = args.as_slice() {
        let mut input = String::new();
        let n = std::fs::File::open(path)
            .map_err(|_| ())?
            .take(65537)
            .read_to_string(&mut input)
            .map_err(|_| ())?;
        if n > 65536 {
            return Err(());
        }
        let result = suite::run(&input);
        let passed = result.is_ok();
        let report = result.unwrap_or_else(|e| e);
        if args.len() == 4 {
            let steps = report["steps"]
                .as_array()
                .or_else(|| report["completed"].as_array())
                .map(Vec::as_slice)
                .unwrap_or_default();
            let tests = steps.len() + usize::from(!passed);
            println!(
                r#"<testsuite name="skyvektor" tests="{tests}" failures="{}">"#,
                u8::from(!passed)
            );
            for (index, step) in steps.iter().enumerate() {
                println!(
                    r#"<testcase name="step {}"><system-out>{}</system-out></testcase>"#,
                    index + 1,
                    step
                );
            }
            // Fixed labels only. Suite names and payloads may contain sensitive text.
            if !passed {
                println!(
                    r#"<testcase name="step {}"><failure type="{}"/></testcase>"#,
                    report["step"].as_u64().unwrap_or(0),
                    report["status"].as_str().unwrap_or("failed")
                );
            }
            println!("</testsuite>");
        } else {
            emit(report)?;
        }
        return if passed { Ok(()) } else { Err(()) };
    }
    let mut desktop = Session::new(Profile::DryRun, args.get(1) == Some(&"--fixture"));
    match args.as_slice() {
        ["teach", "--fixture"] => emit(teach::teach()?),
        ["compare", "--fixture"] => emit(teach::compare()?),
        ["native", command] => native::run(command).map_err(|_| ()),
        ["mcp"] => mcp::serve(false),
        ["mcp", "--fixture"] => mcp::serve(true),
        ["doctor"] => emit(doctor()),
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
                "Request failed. Use doctor, inspect [--fixture], act --fixture, mcp [--fixture], native inspect|invoke|stop|status|resume, teach --fixture, compare --fixture or test run <file> [--junit]."
            );
            ExitCode::FAILURE
        }
    }
}
