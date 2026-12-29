"""GTK4 and AT-SPI probe. Only the child fixture belongs to the allowed scope."""

import json
import os
import subprocess
import sys
import time
from pathlib import Path

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib, Gtk


def fixture():
    GLib.set_prgname("skyvektor-fixture")
    app = Gtk.Application(application_id=None)

    def activate(app):
        win = Gtk.ApplicationWindow(application=app, title="SkyVektor checkout")
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        counter = Gtk.Label(label="Count 0")
        button = Gtk.Button(label="Add to cart")

        def add(*_):
            counter.set_label(
                "Count 1" if counter.get_label() == "Count 0" else "Count 2"
            )
            print("effect", flush=True)

        button.connect("clicked", add)
        protected = Gtk.PasswordEntry()
        protected.set_text("fixture-sentinel")
        for item in (button, counter, protected, Gtk.Button(label="Pay")):
            box.append(item)
        win.set_child(box)
        win.present()
        if sys.argv[1] == "child":
            GLib.io_add_watch(sys.stdin, GLib.IO_HUP, lambda *_: app.quit())
        GLib.timeout_add_seconds(25, lambda: app.quit())

    app.connect("activate", activate)
    app.run([])


def nodes(root, depth=0):
    if depth > 10:
        return
    role = root.get_role()
    if role == Atspi.Role.PASSWORD_TEXT:
        yield ("protected", None)
        return
    if role in (Atspi.Role.PUSH_BUTTON, Atspi.Role.LABEL):
        yield (root.get_name(), root)
        return
    for i in range(min(32, root.get_child_count())):
        child = root.get_child_at_index(i)
        if child:
            yield from nodes(child, depth + 1)


def observe(pid):
    desktop = Atspi.get_desktop(0)
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app and app.get_process_id() == pid and app.get_child_count() == 1:
            return list(nodes(app))
    return []


def inspect_child(child):
    last = []
    for _ in range(100):
        if child.poll() is not None:
            break
        while GLib.MainContext.default().iteration(False):
            pass
        last = observe(child.pid)
        if (
            len([x for k, x in last if k == "Add to cart"]) == 1
            and any(k == "Count 0" for k, x in last)
            and any(k == "Pay" for k, x in last)
        ):
            return last
        time.sleep(0.05)
    raise RuntimeError("fixture unavailable")


def main():
    if sys.argv[1] == "child":
        fixture()
        return
    # In embedded mode the parent sends the same reviewed script through stdin.
    source = (
        json.loads(sys.stdin.readline())
        if sys.argv[1] == "embedded"
        else Path(__file__).read_text(encoding="utf-8")
    )
    Atspi.init()
    Atspi.set_timeout(1000, 2000)
    child = subprocess.Popen(
        [sys.executable, "-I", "-c", source, "child"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        text=True,
        env={**os.environ, "GTK_A11Y": "atspi"},
    )
    try:
        controls = inspect_child(child)
        if not any(k == "protected" for k, _ in controls):
            raise RuntimeError("protected role missing")
        if sys.argv[1] == "compare":
            apps = json.loads(
                subprocess.check_output([sys.argv[2], "list-apps"], timeout=10)
            )["data"]["apps"]
            app_name = next(row["name"] for row in apps if row["pid"] == child.pid)
            if sum(row["name"] == app_name for row in apps) != 1:
                raise RuntimeError("ambiguous app")
            tool = subprocess.run(
                [sys.argv[2], "snapshot", "--app", app_name, "-i"],
                capture_output=True,
                check=False,
                timeout=10,
            )
            print(
                json.dumps(
                    {
                        "adapter": "agent-desktop",
                        "exit": tool.returncode,
                        "button": b"Add to cart" in tool.stdout,
                        "sentinel": b"fixture-sentinel" in tool.stdout,
                    }
                )
            )
            if (
                tool.returncode
                or b"fixture-sentinel" in tool.stdout
                or b"Add to cart" not in tool.stdout
            ):
                raise RuntimeError("comparison failed")
        print(
            json.dumps(
                {
                    "status": "inspected",
                    "backend": "atspi",
                    "protected": True,
                    "counter": 0,
                }
            ),
            flush=True,
        )
        if sys.argv[1] == "embedded":
            if sys.stdin.readline() != "approve\n":
                return
        elif sys.argv[-1] != "invoke":
            return
        button = next(x for k, x in inspect_child(child) if k == "Add to cart")
        actions = [
            i
            for i in range(button.get_n_actions())
            if button.get_action_name(i) in ("click", "activate")
        ]
        if len(actions) != 1 or not button.do_action(actions[0]):
            raise RuntimeError("action unavailable")
        for _ in range(50):
            while GLib.MainContext.default().iteration(False):
                pass
            if (
                any(k == "Count 1" for k, _ in observe(child.pid))
                and child.stdout.readline().strip() == "effect"
            ):
                print(json.dumps({"status": "verified", "counter": 1}), flush=True)
                return
            time.sleep(0.05)
        raise RuntimeError("unverified")
    finally:
        if child.poll() is None:
            child.terminate()
        child.wait(timeout=3)


if __name__ == "__main__":
    main()
