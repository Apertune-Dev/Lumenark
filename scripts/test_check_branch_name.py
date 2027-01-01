import re
import unittest
from pathlib import Path

from check_branch_name import TYPES, is_allowed


class BranchNames(unittest.TestCase):
    def test_allowed(self):
        for name in ("fix/eject-card", "feat/hdr", "spec/hub-2-sync", "dependabot/cargo/wgpu-31.0.1"):
            self.assertTrue(is_allowed(name), name)

    def test_refused(self):
        names = ("claude/project-thread-yjteg3", "main", "fix/", "fix/Eject_Card", "fix/eject--card", "feature/hdr", "fix/a/b")
        for name in names:
            self.assertFalse(is_allowed(name), name)

    def test_types_are_those_of_the_rules(self):
        rules = (Path(__file__).parent.parent / "AGENTS.md").read_text(encoding="utf-8")
        section = rules.split("\n## Branches\n")[1].split("\n## ")[0]
        listed = section.split("Types:")[1]
        self.assertEqual(set(re.findall(r"`([a-z]+)`", listed)), set(TYPES))


if __name__ == "__main__":
    unittest.main()
