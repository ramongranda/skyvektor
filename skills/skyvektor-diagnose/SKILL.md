---
name: skyvektor-diagnose
description: "Diagnose SkyVektor installation and backend failures. Use for missing MCP tools, GTK accessibility or Windows UI Automation errors."
---

# SkyVektor diagnostics

Start with `skyvektor doctor` and `skyvektor native status`. Check executable path and client arguments. For stdio use `skyvektor mcp --fixture` through the client. Expect doctor, inspect, act and stop with the skyvektor_ prefix. An unselected fixture denies access. Registration alone does not prove a tool call.

Check the mock first with `skyvektor inspect --fixture`. If a native probe is requested, inspect a disposable checkout. Linux requires system Python, GTK4, AT-SPI and a session bus. For an isolated display try `dbus-run-session -- xvfb-run -a skyvektor native inspect`. Windows uses Windows PowerShell, WPF and UI Automation. A virtual display does not qualify a real desktop.

For pending state use skyvektor-recover. Report versions, the first failing layer and sanitized outcome. Never disable accessibility safeguards, clear pending state or dump credentials to diagnose a failure.
