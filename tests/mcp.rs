use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
fn discovery_compatibility_and_policy() {
    for modern in [false, true] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_skyvektor"))
            .args(["mcp", "--fixture"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let info = json!({"name":"wire","version":"1"});
        let mut rpc = |id: i32, method: &str, mut params: Value| {
            if modern {
                params["_meta"] = json!({"io.modelcontextprotocol/protocolVersion":if id==9{"2099-01-01"}else{"2026-07-28"},"io.modelcontextprotocol/clientInfo":info,"io.modelcontextprotocol/clientCapabilities":{}});
            }
            let mut req = json!({"jsonrpc":"2.0","method":method,"params":params});
            if id != 0 {
                req["id"] = json!(id)
            }
            writeln!(stdin, "{req}").unwrap();
            if id == 0 {
                return Value::Null;
            }
            let value: Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
            assert_eq!(value["id"], id);
            value
        };
        if modern {
            assert_eq!(
                rpc(1, "server/discover", json!({}))["result"]["cacheScope"],
                "private"
            );
            assert_eq!(rpc(9, "tools/list", json!({}))["error"]["code"], -32022);
        } else {
            let got = rpc(
                1,
                "initialize",
                json!({"clientInfo":info,"protocolVersion":"2025-11-25","capabilities":{}}),
            );
            assert_eq!(got["result"]["protocolVersion"], "2025-11-25");
            rpc(0, "notifications/initialized", json!({}));
        }
        let list = rpc(2, "tools/list", json!({}));
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 4);
        let mut call = |id, name, args| {
            rpc(id, "tools/call", json!({"name":name,"arguments":args}))["result"].clone()
        };
        let view = call(3, "skyvektor_inspect", json!({}));
        let mut args = json!({"operation_id":"x","mode":"preview","action":"invoke","target":{"snapshot_id":view["structuredContent"]["snapshot_id"],"control_id":12}});
        assert_eq!(
            call(4, "skyvektor_act", args.clone())["structuredContent"]["status"],
            "preview"
        );
        args["approval_token"] = json!("fake");
        assert_eq!(call(5, "skyvektor_act", args)["isError"], true);
        assert_eq!(
            call(6, "skyvektor_stop", json!({}))["structuredContent"]["status"],
            "stopped"
        );
        assert_eq!(call(7, "skyvektor_inspect", json!({}))["isError"], true);
        drop(stdin);
        assert!(child.wait().unwrap().success());
    }
}

#[test]
fn direct_first_call_without_fixture_cannot_inspect() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_skyvektor"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let req = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
        "name":"skyvektor_inspect","arguments":{},
        "_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28",
        "io.modelcontextprotocol/clientInfo":{"name":"direct","version":"1"},
        "io.modelcontextprotocol/clientCapabilities":{}}}});
    writeln!(stdin, "{req}").unwrap();
    let line = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .next()
        .unwrap()
        .unwrap();
    let response: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(
        response["result"]["structuredContent"]["status"], "denied",
        "{line}"
    );
    drop(stdin);
    assert!(child.wait().unwrap().success());
}
