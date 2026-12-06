#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Exercise the installed English Day-Showcase using real Android tasks, views, and input.

Tested on API 36 with the current Showcase installed. The Android SDK, adb,
javac, and an installed build-tools package must be available on the host. The test
replaces Showcase's foreground task, opens a second one, and leaves the original
window open. The application data and device configuration are preserved.
"""

import argparse
from contextlib import contextmanager
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time
import uuid
import xml.etree.ElementTree as ET


PACKAGE = "dev.daybrite.showcase"
PRIMARY = "dev.daybrite.day.bridge.DayActivity"
SECONDARY = "dev.daybrite.day.bridge.DayWindowActivity"
DIRECTION_MARKS = str.maketrans("", "", "\u2066\u2067\u2068\u2069")


def run(*args):
    return subprocess.run(args, check=True, capture_output=True, text=True, timeout=30).stdout


class Showcase:
    def __init__(self, serial):
        self.serial = serial
        self.secondary_task = None

    def adb(self, *args):
        return run("adb", "-s", self.serial, *args)

    def shell(self, *args):
        return self.adb("shell", *args)

    def task(self):
        activities = self.shell("dumpsys", "activity", "activities").splitlines()
        resumed = next((line for line in activities if "topResumedActivity=" in line), "")
        match = re.search(rf"{re.escape(PACKAGE)}/([\w.]+).*?\bt(\d+)\b", resumed)
        return match.groups() if match else (None, None)

    def wait_for_activity(self, name):
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            cls, task = self.task()
            if cls == name:
                return task
            time.sleep(0.2)
        raise RuntimeError(f"Android did not foreground the expected {name}")

    def nodes(self):
        raw = self.adb("exec-out", "uiautomator", "dump", "/dev/tty")
        start = raw.find("<?xml")
        end = raw.rfind("</hierarchy>")
        if start < 0 or end < start:
            return []
        document = ET.fromstring(raw[start : end + len("</hierarchy>")])
        return list(document.iter("node"))

    @staticmethod
    def label(node):
        return (node.get("text") or node.get("content-desc", "")).translate(DIRECTION_MARKS)

    def wait_for(self, expected):
        deadline = time.monotonic() + 12
        while time.monotonic() < deadline:
            for node in self.nodes():
                if self.label(node) == expected:
                    return node
        raise RuntimeError(f"Expected {expected!r} in the current Showcase window")

    def tap(self, label):
        node = self.wait_for(label)
        x, y, right, bottom = map(int, re.findall(r"\d+", node.get("bounds", "")))
        self.shell("input", "tap", str((x + right) // 2), str((y + bottom) // 2))
        time.sleep(0.3)

    def key(self, key):
        self.shell("input", "keyevent", "KEYCODE_" + key)
        time.sleep(0.4)

    def link(self, route, fresh=False):
        flags = ["-f", "0x10008000"] if fresh else []
        self.shell("am", "start", "-W", *flags, "-a", "android.intent.action.VIEW", "-d",
                   "dayshowcase://" + route, PACKAGE)

    def new_window(self):
        if "New Window" not in [self.label(node) for node in self.nodes()]:
            self.tap("More options")
        self.tap("New Window")


@contextmanager
def recents(app, sdk):
    # The shell helper avoids guessing task-card coordinates on different launchers.
    source = Path(__file__).resolve().parents[1] / "tests/android/ShowcaseRecentTask.java"
    platforms = [p for p in (sdk / "platforms").glob("android-*") if p.name[8:].isdigit()]
    platform = max(platforms, key=lambda p: int(p.name[8:])) / "android.jar"
    versions = [p for p in (sdk / "build-tools").iterdir() if re.fullmatch(r"\d+(\.\d+)+", p.name)]
    d8 = max(versions, key=lambda p: tuple(map(int, p.name.split(".")))) / "d8"
    remote = "/data/local/tmp/showcase-recents-" + uuid.uuid4().hex + ".jar"
    with tempfile.TemporaryDirectory() as build:
        dex = str(Path(build) / "recents.jar")
        run("javac", "-source", "8", "-target", "8", "-classpath", str(platform), "-d", build, str(source))
        run(str(d8), "--lib", str(platform), "--output", dex, str(Path(build) / "ShowcaseRecentTask.class"))
        app.adb("push", dex, remote)
        try:
            def operate(task, action="select"):
                if action == "dismiss" and task != app.secondary_task:
                    raise RuntimeError("Only the secondary Showcase task created by this test may be closed")
                app.shell("CLASSPATH=" + remote, "app_process", "/system/bin", "ShowcaseRecentTask", action, task)
                time.sleep(0.5)
                if action == "select" and app.task()[1] != task:
                    raise RuntimeError(f"Android did not foreground Showcase task {task}")
            yield operate
        finally:
            app.shell("rm", "-f", remote)


def check(app, recents_task):
    app.link("stack/1/2", fresh=True)
    app.wait_for("Level 2")
    cls, primary = app.task()
    if cls != PRIMARY:
        raise RuntimeError("The primary Showcase Activity did not receive the launch link")
    app.new_window()
    app.wait_for("Push a detail")
    cls, secondary = app.task()
    if cls != SECONDARY or secondary == primary:
        raise RuntimeError("New Window did not create a separate Android document task")
    app.tap("Push a detail")
    app.wait_for("Level 1")
    app.key("HOME")
    recents_task(secondary)
    app.wait_for("Level 1")
    recents_task(primary)
    app.wait_for("Level 2")
    recents_task(secondary)
    app.wait_for("Level 1")
    print("Both tasks retained their independent histories through Home and Recents.", flush=True)

    app.key("HOME")
    app.link("stack/item-93?hint=primary")
    app.wait_for("Opened with hint: primary")
    if app.task()[1] != primary:
        raise RuntimeError("The warm link did not target the primary Activity")
    recents_task(secondary)
    app.wait_for("Level 1")
    app.key("BACK")
    app.wait_for("Pages")
    app.key("BACK")
    if app.task()[1] == secondary:
        app.key("BACK")
    if app.task()[1] == secondary:
        raise RuntimeError("Native Back failed to close the secondary task")
    if app.task()[1] != primary:
        recents_task(primary)
    app.wait_for("Item 93")
    app.wait_for("Opened with hint: primary")
    print("The primary link and the secondary Back sequence preserved both windows.")

    app.new_window()
    other = app.wait_for_activity(SECONDARY)
    if other == primary:
        raise RuntimeError("A second New Window did not create a secondary Showcase task")
    app.secondary_task = other
    recents_task(primary)
    recents_task(other, "dismiss")
    if app.task()[1] != primary:
        raise RuntimeError("Dismissing the background task changed the foreground window")
    app.wait_for("Opened with hint: primary")
    print("Dismissing a background secondary task preserved the active primary window.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--device", required=True, help="Android test device serial")
    parser.add_argument("--sdk", type=Path, default=os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT"))
    args = parser.parse_args()
    if not args.sdk:
        parser.error("set ANDROID_HOME or pass --sdk /path/to/android-sdk")
    app = Showcase(args.device)
    with recents(app, args.sdk) as select_task:
        check(app, select_task)


if __name__ == "__main__":
    main()
