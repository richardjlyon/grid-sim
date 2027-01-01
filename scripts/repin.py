#!/usr/bin/env python3
"""Measure the pinned numbers, list the moves, and (only with --write) re-pin.

    scripts/repin.py LOG                     list the moves in LOG
    scripts/repin.py LOG --write --item "4 pathway-supply-basis" --reason "..."

LOG is what the tests write when GRIDSIM_PIN_LOG points at it:

    GRIDSIM_PIN_LOG=/tmp/pins.log cargo test --release -p grid-adequacy

Writing also appends old value, new value and the reason to the record,
docs/notes/pin-changes.md (or --record PATH). The record is committed with
the pins it explains (second hostile review, F-27). The publication gate
(docs/notes/publication-gate.md) comes BEFORE --write.
"""

import argparse
import json
import tomllib
from pathlib import Path

PINS = Path(__file__).resolve().parent.parent / "grid-adequacy/tests/pins.toml"
HEADER = """\
# Pinned numbers read by grid-adequacy/tests (tests/common/pins.rs).
# Changed only by scripts/repin.py, after the publication gate.
"""


def same(old, new) -> bool:
    if isinstance(old, float) and isinstance(new, float):
        return abs(old - new) <= 1e-9 * max(1.0, abs(old))
    return old == new


def show(value) -> str:
    if value is None:
        return "new"
    return f"{value:,.6g}" if isinstance(value, float) and abs(value) < 1e5 else (
        f"{value:,.0f}" if isinstance(value, float) else str(value))


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("log", type=Path)
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--item")
    ap.add_argument("--reason")
    ap.add_argument("--record", type=Path, default=Path(__file__).resolve().parent.parent / "docs/notes/pin-changes.md")
    args = ap.parse_args()
    pins = tomllib.loads(PINS.read_text()) if PINS.exists() else {}
    measured = {}
    for line in args.log.read_text().splitlines():
        key, _, new = line.split("\t")
        value = tomllib.loads(f"v = {new}")["v"]
        if key in measured and not same(measured[key], value):
            raise SystemExit(f"{key} measured twice with different values: {measured[key]} and {value}")
        measured[key] = value
    moves = [(k, pins.get(k), v) for k, v in sorted(measured.items()) if not same(pins.get(k), v)]
    for key, old, new in moves:
        change = f"{100 * (new / old - 1):+.1f}%" if isinstance(old, float) and old and isinstance(new, float) else ""
        print(f"{key}: {show(old)} -> {show(new)} {change}")
    print(f"{len(measured)} measured, {len(moves)} moved")
    if not args.write:
        return
    if pins and not (args.item and args.reason):
        raise SystemExit("--write needs --item and --reason")
    for key, _, new in moves:
        pins[key] = new
    PINS.write_text(HEADER + "".join(f"{json.dumps(k)} = {json.dumps(v) if isinstance(v, str) else repr(v)}\n" for k, v in sorted(pins.items())))
    if args.item and moves:
        with args.record.open("a") as record:
            record.write(f"\n## Item {args.item}\n\nReason: {args.reason}\n\n| Number | Old | New |\n|---|---|---|\n")
            record.writelines(f"| `{k}` | {show(o)} | {show(n)} |\n" for k, o, n in moves)


if __name__ == "__main__":
    main()
