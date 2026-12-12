"""Fail when the built-in methodology bundles differ between the two runtimes.

rust/src/methodologies and python/src/kanbus/methodologies must hold the same
files with the same bytes, because both runtimes assemble the generated
CONTRIBUTING_AGENT.md from them.
"""

from __future__ import annotations

import sys
from pathlib import Path
from typing import Dict

REPOSITORY_ROOT = Path(__file__).resolve().parent.parent
RUST_DIRECTORY = REPOSITORY_ROOT / "rust" / "src" / "methodologies"
PYTHON_DIRECTORY = REPOSITORY_ROOT / "python" / "src" / "kanbus" / "methodologies"


def read_tree(root: Path) -> Dict[str, bytes]:
    """Map each file path under root, relative to root, to its bytes."""
    return {
        str(path.relative_to(root)): path.read_bytes()
        for path in sorted(root.rglob("*"))
        if path.is_file()
    }


def main() -> int:
    """Compare both trees and report every difference.

    :return: Process exit code.
    :rtype: int
    """
    rust_tree = read_tree(RUST_DIRECTORY)
    python_tree = read_tree(PYTHON_DIRECTORY)
    problems = []
    for name in sorted(set(rust_tree) | set(python_tree)):
        if name not in python_tree:
            problems.append(f"only in rust: {name}")
        elif name not in rust_tree:
            problems.append(f"only in python: {name}")
        elif rust_tree[name] != python_tree[name]:
            problems.append(f"contents differ: {name}")
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(f"methodologies identical ({len(rust_tree)} files)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
