#!/usr/bin/env python3
"""Enforce the hard 1,000-line cap on all handwritten source files (Rust, Python, Svelte, TS)."""

from __future__ import annotations

import pathlib
import sys

MAX_LINES = 1000
EXTENSIONS = {".rs", ".py", ".ts", ".tsx", ".svelte", ".js"}
SKIP_DIRS = {
    "target",
    "node_modules",
    ".git",
    ".venv",
    "dist",
    "dist-release",
    "build",
    "agent-dsi-data",
}


def main() -> int:
    root = pathlib.Path(__file__).resolve().parents[1]
    violations: list[tuple[pathlib.Path, int]] = []
    checked = 0

    for path in sorted(root.rglob("*")):
        if not path.is_file():
            continue
        if any(part in SKIP_DIRS for part in path.parts):
            continue
        if path.suffix not in EXTENSIONS:
            continue
        checked += 1
        line_count = sum(1 for _ in path.open("r", encoding="utf-8"))
        if line_count > MAX_LINES:
            violations.append((path.relative_to(root), line_count))

    if violations:
        for rel, count in violations:
            print(f"ERROR: {rel} has {count} lines (limit {MAX_LINES})", file=sys.stderr)
        return 1

    print(f"OK: checked {checked} source files; all <= {MAX_LINES} lines.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
