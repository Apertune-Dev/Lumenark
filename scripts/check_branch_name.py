#!/usr/bin/env python3
"""Check that the branch of a pull request is named as AGENTS.md says: `<type>/<short-kebab-case-description>`.

Usage: python3 scripts/check_branch_name.py <name>
"""

import re
import sys

TYPES = ("feat", "fix", "docs", "refactor", "perf", "test", "chore", "spec")
NAME = re.compile(rf"(?:{'|'.join(TYPES)})/[a-z0-9]+(?:-[a-z0-9]+)*")


def is_allowed(name: str) -> bool:
    # Dependabot chooses its own names.
    return name.startswith("dependabot/") or NAME.fullmatch(name) is not None


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    if is_allowed(sys.argv[1]):
        return 0
    print(
        f"The branch {sys.argv[1]!r} needs a name like fix/short-description, see Branches in AGENTS.md. "
        f"Types: {', '.join(TYPES)}",
        file=sys.stderr,
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
