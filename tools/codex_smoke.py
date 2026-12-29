"""Local Codex application-server check. No model turn or account is required."""

import json
import os
import subprocess
import tempfile
from pathlib import Path


def main():
    binary = Path("target/debug/skyvektor").resolve(strict=True)
    with tempfile.TemporaryDirectory(dir="target") as tmp:
        home = Path(tmp).resolve()
        (home / "config.toml").write_text(
            "[mcp_servers.skyvektor]\ncommand = "
            + json.dumps(str(binary))
            + '\nargs = ["mcp","--fixture"]\n'
        )
        proc = subprocess.Popen(
            ["codex", "app-server"],
            cwd=home,
            env={
                "PATH": os.environ["PATH"],
                "HOME": str(home),
                "CODEX_HOME": str(home),
            },
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            stderr=subprocess.DEVNULL,
        )

        def request(i, method, **params):
            msg = {"method": method, "params": params}
            if i is not None:
                msg["id"] = i
            print(json.dumps(msg), file=proc.stdin, flush=True)
            if i is None:
                return
            for line in proc.stdout:
                response = json.loads(line)
                if response.get("id") == i:
                    if "error" in response:
                        raise RuntimeError(response["error"]["message"][:160])
                    return response["result"]
            raise RuntimeError("client closed")

        try:
            request(
                1,
                "initialize",
                clientInfo={"name": "skyvektor_lab", "version": "1"},
                capabilities={"experimentalApi": True},
            )
            request(None, "initialized")
            thread = request(
                2,
                "thread/start",
                ephemeral=True,
                cwd=str(home),
                approvalPolicy="never",
                sandbox="read-only",
            )

            def call(i, verb, args):
                return request(
                    i,
                    "mcpServer/tool/call",
                    threadId=thread["thread"]["id"],
                    server="skyvektor",
                    tool="skyvektor_" + verb,
                    arguments=args,
                )

            view = call(3, "inspect", {})["structuredContent"]
            args = {
                "operation_id": "demo",
                "action": "invoke",
                "mode": "preview",
                "target": {"snapshot_id": view["snapshot_id"], "control_id": 12},
            }
            assert call(4, "act", args)["structuredContent"]["status"] == "preview"
            assert call(5, "act", dict(args, operation_id="try", mode="execute"))[
                "isError"
            ]
            print("Codex local MCP inspection, preview and refusal passed")
        finally:
            proc.terminate()
            proc.wait(timeout=10)


if __name__ == "__main__":
    main()
