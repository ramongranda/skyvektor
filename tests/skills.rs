//! Exercise the public fixture workflows through the actual CLI.
use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

fn fixture(verb: &str, input: &str) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_skyvektor"))
        .args([verb, "--fixture"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    if !input.is_empty() {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn catalog_and_documented_preview() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("skills");
    let names = [
        "guide", "inspect", "automate", "test", "verify", "recover", "teach", "compare", "diagnose",
    ];
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), names.len());
    for name in names {
        let id = format!("skyvektor-{name}");
        let dir = root.join(&id);
        let doc = std::fs::read_to_string(dir.join("SKILL.md")).unwrap();
        assert_eq!(doc.lines().nth(1), Some(format!("name: {id}").as_str()));
        let ui = std::fs::read_to_string(dir.join("agents/openai.yaml")).unwrap();
        assert!(ui.contains(&format!("Use ${id} ")));
    }
    let doc = include_str!("../skills/skyvektor-automate/SKILL.md");
    let example = doc
        .split("```json")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let mut request: Value = serde_json::from_str(example).unwrap();
    let mut session = skyvektor::Session::new(skyvektor::Profile::DryRun, true);
    let view = session.inspect();
    let button = view["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["untrusted_ui_content"]["name"] == "Add to cart")
        .unwrap();
    request["target"]["control_id"] = button["control_id"].clone();
    request["target"]["snapshot_id"] = view["snapshot_id"].clone();
    assert_eq!(
        session.act(&serde_json::from_value(request).unwrap()),
        skyvektor::Status::Preview
    );
    assert_eq!(session.inspect()["counter"], 0);
}

#[test]
fn teach_compare_and_cancel() {
    let draft = fixture("teach", "start\nadd\nstop\n");
    assert_eq!(draft["status"], "review_required");
    for key in ["positive", "refusal"] {
        assert!(skyvektor::suite::run(draft[key].as_str().unwrap()).is_ok());
    }
    assert_eq!(
        fixture("teach", "start\ncancel\n"),
        serde_json::json!({"status":"cancelled"})
    );
    let comparison = fixture("compare", "");
    assert_eq!(comparison["recommendation"], "once");
    assert_eq!(comparison["candidates"][0]["dispatches"], 2);
    assert_eq!(comparison["candidates"][0]["eligible"], false);
}
