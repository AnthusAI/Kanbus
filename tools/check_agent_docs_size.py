"""Fail when AGENTS.md plus CONTRIBUTING_AGENT.md exceed the combined size budget.

Both files are loaded into every agent session, so long reference material
belongs in ``docs/`` with a link from these files.
"""

from __future__ import annotations

import sys
from pathlib import Path

REPOSITORY_ROOT = Path(__file__).resolve().parent.parent
AGENT_DOCUMENTS = ("AGENTS.md", "CONTRIBUTING_AGENT.md")
COMBINED_BYTE_BUDGET = 25 * 1024


def main() -> int:
    """Report the combined size and fail when it exceeds the budget.

    :return: Process exit code.
    :rtype: int
    """
    sizes = {
        name: len((REPOSITORY_ROOT / name).read_bytes()) for name in AGENT_DOCUMENTS
    }
    total = sum(sizes.values())
    detail = ", ".join(f"{name} {size} B" for name, size in sizes.items())
    if total > COMBINED_BYTE_BUDGET:
        print(
            f"agent docs are {total} B ({detail}); budget is {COMBINED_BYTE_BUDGET} B. "
            "Move reference material into docs/ and link it."
        )
        return 1
    print(f"agent docs are {total} B ({detail}); budget {COMBINED_BYTE_BUDGET} B.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
