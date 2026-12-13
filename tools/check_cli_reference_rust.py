#!/usr/bin/env python3
"""Fail when the Rust clap command tree has a command or flag the reference lacks.

docs/CLI_REFERENCE.md is generated from the Python click tree
(tools/generate_cli_reference.py). Both CLIs are full implementations, so this
walks the Rust ``kbs --help`` tree and requires every command path and every
long flag to appear in the generated block. Top-level commands listed as
rust-only in tools/parity/one_sided_commands.txt are exempt.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path
from typing import Dict, List, Set

REPOSITORY_ROOT = Path(__file__).resolve().parent.parent
REFERENCE_PATH = REPOSITORY_ROOT / "docs" / "CLI_REFERENCE.md"
ALLOWLIST_PATH = Path(__file__).resolve().parent / "parity" / "one_sided_commands.txt"
BEGIN_MARKER = "<!-- BEGIN GENERATED: command-index -->"
END_MARKER = "<!-- END GENERATED: command-index -->"
PROGRAM_NAME = "kanbus"
COMMAND_LINE_PATTERN = re.compile(r"^  ([a-z][a-z0-9-]*)\b")
FLAG_PATTERN = re.compile(r"(--[a-z][a-z0-9-]*)")
IGNORED_NAMES = {"help"}
IGNORED_FLAGS = {"--help", "--version"}


def read_help(binary: str, path: List[str]) -> str:
    """Return the ``--help`` text for a command path."""
    return subprocess.run(
        [binary, *path, "--help"], capture_output=True, text=True, check=True
    ).stdout


def parse_subcommands(help_text: str) -> List[str]:
    """Return subcommand names from a help text, empty for a leaf command."""
    if "Commands:" not in help_text:
        return []
    names: List[str] = []
    for line in help_text.split("Commands:", 1)[1].splitlines():
        match = COMMAND_LINE_PATTERN.match(line)
        if match:
            names.append(match.group(1))
        elif line.strip() and not line.startswith(" "):
            break
    return [name for name in names if name not in IGNORED_NAMES]


def parse_flags(help_text: str) -> Set[str]:
    """Return long flags from the Options section of a help text."""
    if "Options:" not in help_text:
        return set()
    section = help_text.split("Options:", 1)[1]
    flags: Set[str] = set()
    for line in section.splitlines():
        if line.strip() and not line.startswith(" "):
            break
        if re.match(r"^\s{2,8}(-\w, )?--", line):
            flags.add(FLAG_PATTERN.search(line).group(1))
    return flags - IGNORED_FLAGS


def collect_tree(binary: str, path: List[str], tree: Dict[str, Set[str]]) -> None:
    """Record flags for each command path, recursing into subcommands."""
    help_text = read_help(binary, path)
    tree[" ".join([PROGRAM_NAME, *path])] = parse_flags(help_text)
    for name in parse_subcommands(help_text):
        collect_tree(binary, [*path, name], tree)


def rust_only_commands() -> Set[str]:
    """Return top-level commands allowed to exist only in the Rust CLI."""
    names: Set[str] = set()
    for line in ALLOWLIST_PATH.read_text().splitlines():
        parts = line.split()
        if len(parts) == 2 and parts[0] == "rust-only":
            names.add(parts[1])
    return names


def split_sections(generated_block: str) -> Dict[str, str]:
    """Map each documented command path to its section text."""
    sections: Dict[str, str] = {}
    current = None
    for line in generated_block.splitlines():
        heading = re.match(r"^#{2,6} `([^`]+)`$", line)
        if heading:
            current = heading.group(1)
            sections[current] = ""
        elif current is not None:
            sections[current] += line + "\n"
    return sections


def main() -> int:
    """Compare the Rust command tree with the generated reference."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust", required=True, help="path to the kbs binary")
    arguments = parser.parse_args()

    text = REFERENCE_PATH.read_text()
    block = text.split(BEGIN_MARKER, 1)[1].split(END_MARKER, 1)[0]
    sections = split_sections(block)
    handwritten = text.split(END_MARKER, 1)[1]

    tree: Dict[str, Set[str]] = {}
    top_level = parse_subcommands(read_help(arguments.rust, []))
    exempt = rust_only_commands()
    for name in top_level:
        if name not in exempt:
            collect_tree(arguments.rust, [name], tree)

    problems: List[str] = []
    for command_path, flags in sorted(tree.items()):
        rust_name = command_path.replace(PROGRAM_NAME, "kbs", 1)
        mentions = [
            line for line in handwritten.splitlines() if f"`{rust_name}" in line
        ]
        section = sections.get(command_path)
        if section is None and not mentions:
            problems.append(f"command missing from reference: {command_path}")
            continue
        for flag in sorted(flags):
            documented = flag in handwritten and any(flag in m for m in mentions)
            if f"`{flag}`" not in (section or "") and not documented:
                problems.append(f"flag missing from reference: {command_path} {flag}")
    if problems:
        print("\n".join(problems), file=sys.stderr)
        print(
            f"{len(problems)} Rust CLI items are missing from docs/CLI_REFERENCE.md",
            file=sys.stderr,
        )
        return 1
    print(f"Rust CLI tree ({len(tree)} commands) is covered by docs/CLI_REFERENCE.md")
    return 0


if __name__ == "__main__":
    sys.exit(main())
