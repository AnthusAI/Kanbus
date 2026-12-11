#!/usr/bin/env python3
"""
Fail when a top-level command exists in only one of the two CLIs.

Both CLIs are full implementations, so a command that one of them lacks is a
parity gap unless it appears in tools/parity/one_sided_commands.txt. Each
allowlist line is `rust-only <name>` or `python-only <name>`; the check also
fails on allowlist lines that no longer describe a real difference, so the
list only ever shrinks.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path
from typing import Set

ALLOWLIST_PATH = Path(__file__).resolve().parent / "parity" / "one_sided_commands.txt"
COMMAND_LINE_PATTERN = re.compile(r"^  ([a-z][a-z0-9-]*)\b")
IGNORED_COMMANDS = {"help"}


def list_top_level_commands(command: list[str]) -> Set[str]:
    """Return the top-level command names printed by `--help`."""
    help_text = subprocess.run(
        [*command, "--help"], capture_output=True, text=True, check=True
    ).stdout
    commands_section = help_text.split("Commands:", 1)[1]
    names: Set[str] = set()
    for line in commands_section.splitlines():
        match = COMMAND_LINE_PATTERN.match(line)
        if match:
            names.add(match.group(1))
        elif line.strip() and not line.startswith(" "):
            break
    return names - IGNORED_COMMANDS


def read_allowlist(path: Path) -> Set[str]:
    """Return allowlist entries such as `rust-only cloud`."""
    entries: Set[str] = set()
    for line in path.read_text(encoding="utf-8").splitlines():
        stripped = line.strip()
        if stripped and not stripped.startswith("#"):
            entries.add(" ".join(stripped.split()))
    return entries


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust", required=True, help="path to the kbs binary")
    parser.add_argument("--python", required=True, help="path to the kanbus executable")
    parser.add_argument("--allowlist", type=Path, default=ALLOWLIST_PATH)
    arguments = parser.parse_args()

    rust_commands = list_top_level_commands([arguments.rust])
    python_commands = list_top_level_commands(arguments.python.split())
    actual = {f"rust-only {name}" for name in rust_commands - python_commands} | {
        f"python-only {name}" for name in python_commands - rust_commands
    }
    allowed = read_allowlist(arguments.allowlist)

    unlisted = sorted(actual - allowed)
    stale = sorted(allowed - actual)
    for entry in unlisted:
        print(f"UNLISTED DIFFERENCE: {entry}")
    for entry in stale:
        print(f"STALE ALLOWLIST ENTRY: {entry}")
    print(f"command parity: {len(actual)} differences, {len(unlisted)} unlisted, {len(stale)} stale")
    return 1 if unlisted or stale else 0


if __name__ == "__main__":
    sys.exit(main())
