#!/usr/bin/env python3
"""Headless screenshot capture for the OpenPrompter Rune desktop app.

Rune's ``--snap`` renders the view tree offscreen to PNG, so no window or
Screen Recording permission is needed. RUNE_THEME forces light/dark output.
Scenarios replay JSON keypress scripts so playback states are captured
deterministically.

    python3 e2e/capture.py

Output: screenshots/{light,dark}/NN-name.png
"""

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

APP_DIR = Path(__file__).resolve().parent.parent
E2E_DIR = Path(__file__).resolve().parent
SHOTS = APP_DIR / "screenshots"
BINARY = APP_DIR / "target" / "debug" / "open-prompter"
SIZE = "1200x800"
SCALE = "1"


def write_script(name: str, events: list) -> Path:
    path = E2E_DIR / f"{name}.script.json"
    path.write_text(json.dumps(events))
    return path


# name -> dict(at, script, size, scale, window)
def scenarios() -> dict:
    play = write_script("play", [{"t": 0.2, "type": "key", "name": "p", "cmd": True}])
    pill = write_script(
        "pill",
        [
            {"t": 0.1, "window": "main"},
            {"t": 0.3, "type": "tap", "key": "floating-pill-mode"},
            {"t": 1.0, "window": "floating-pill"},
            {"t": 1.2, "type": "tap", "key": "pill-play-toggle"},
        ],
    )
    return {
        "00-studio": {"at": "2", "script": None, "size": SIZE, "scale": SCALE, "window": None},
        "01-playing": {"at": "6", "script": play, "size": SIZE, "scale": SCALE, "window": None},
        "02-pill": {"at": "5", "script": pill, "size": "760x72", "scale": "2", "window": "floating-pill"},
    }


def run(binary: Path, theme: str, name: str, sc: dict) -> bool:
    env = dict(os.environ)
    env["RUNE_THEME"] = theme
    out = SHOTS / theme / f"{name}.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    cmd = [
        str(binary),
        "--snap", str(out),
        "--at", sc["at"],
        "--size", sc["size"],
        "--scale", sc["scale"],
    ]
    if sc["script"]:
        cmd += ["--script", str(sc["script"])]
    if sc["window"]:
        cmd += ["--window", sc["window"]]
    proc = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=120)
    if proc.returncode != 0 or not out.exists():
        print(f"FAIL {theme}/{name}: rc={proc.returncode}\n{proc.stderr[-1000:]}")
        return False
    print(f"shot {out}")
    return True


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--theme", choices=["light", "dark", "both"], default="both")
    parser.add_argument("--scenario", help="run scenarios whose name starts with this")
    args = parser.parse_args()

    if not BINARY.exists():
        sys.exit(f"error: no binary at {BINARY}; run `cargo build` first")

    themes = ["light", "dark"] if args.theme == "both" else [args.theme]
    results = []
    for theme in themes:
        for name, sc in scenarios().items():
            if args.scenario and not name.startswith(args.scenario):
                continue
            results.append(run(BINARY, theme, name, sc))

    ok = all(results)
    print(f"\n{'PASS' if ok else 'FAIL'}: {sum(results)}/{len(results)} scenarios")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
