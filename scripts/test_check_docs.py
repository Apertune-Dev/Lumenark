"""Tests of check_docs.py: a small project without problems, and one mistake at a time."""

import subprocess
import tempfile
import unittest
from pathlib import Path

import check_docs

SPEC = """# Library Spec

## Purpose

Photos.

## Requirements

### Requirement: Rating

The system SHALL store ratings.

#### Scenario: Five stars
- **WHEN** a user gives five stars
- **THEN** they SHALL be stored
"""

FILES = {
    "README.md": "[Decisions](docs/decisions/README.md#new-decisions) and `library`\n",
    "AGENTS.md": """# Rules

## What to read

| Task | Spec | Also read | Start |
|---|---|---|---|
| Library | `library` | ADR-001; `docs/architecture.md` | core: `lib.rs`; `lumenark-core` |
""",
    "Cargo.toml": '[workspace.dependencies]\nserde = "1"\n',
    "Cargo.lock": '[[package]]\nname = "serde"\nversion = "1.0.0"\n',
    "crates/lumenark-core/Cargo.toml": "[dependencies]\nserde.workspace = true\n",
    "crates/lumenark-core/src/lib.rs": "",
    "docs/architecture.md": """# Architecture

## Crate Structure

| Crate | Responsibility | Status |
|---|---|---|
| `lumenark-core` | Types | Exists |
| `lumenark-cli` | Commands | Planned |
""",
    "docs/dependencies.md": """# Dependencies

| Need | Crate | License | Notes |
|---|---|---|---|
| Serialization | `serde` | MIT | |

## Reviewed for planned features

| Need | Crate | License | Notes |
|---|---|---|---|
| Commands | `clap` | MIT | |
""",
    "docs/decisions/README.md": """# Decisions

| ADR | Rule |
|---|---|
| [001](001-crates.md) | Crates |

## New decisions
""",
    "docs/decisions/001-crates.md": "# ADR-001: Crates\n\n**Status:** Accepted\n",
    "openspec/config.yaml": "domains:\n  - library\n",
    "openspec/project.md": "`library`\n",
    "openspec/specs/library/spec.md": SPEC,
    "openspec/changes/labels/tasks.md": "- [x] One\n- [ ] Two\n",
    "openspec/changes/labels/specs/library/spec.md": "## MODIFIED Requirements\n"
    + SPEC.split("## Requirements\n")[1],
    "openspec/changes/archive/2026-01-01-old/tasks.md": "- [x] One\n",
    "crates/lumenark-app/src/locales/en.ftl": "rate = Rate…\ntool = { $tool ->\n    [brush] Brush\n   *[sky] Sky\n}\n",
    "docs/feature-map.md": """# Feature Map

| Wants | Starts at | Must see | Requirements |
|---|---|---|---|
| Rate a photo | **Rate…**, then **Brush** | Stars | `library`: Rating |
""",
    ".agents/skills/try/SKILL.md": "---\nname: try\ndescription: Try it.\n---\n\nSteps\n",
    ".claude/skills/try/SKILL.md": "---\nname: try\ndescription: Try it.\n---\n\n"
    "Follow [this](../../../.agents/skills/try/SKILL.md)\n",
    ".github/workflows/ci.yml": """on:
  push:
jobs:
  test:
    runs-on: ubuntu-latest
  # A comment
  docs:
    needs: [test]
  all:
    name: All checks

    # Another one
    needs: [test, docs]
""",
}


class CheckDocs(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name).resolve()
        subprocess.run(["git", "init", "-q"], cwd=self.root, check=True)
        for name, text in FILES.items():
            self.write(name, text)

    def write(self, name, text):
        file = self.root / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def replace(self, name, old, new):
        text = (self.root / name).read_text(encoding="utf-8")
        self.assertIn(old, text)
        self.write(name, text.replace(old, new))

    def assert_problem(self, *expected):
        found = list(check_docs.problems(self.root))
        self.assertEqual(len(found), len(expected), found)
        for text, problem in zip(expected, found):
            self.assertIn(text, problem)

    def test_no_problems(self):
        self.assert_problem()

    def test_broken_link(self):
        self.write("docs/a.md", "[a](missing.md)\n\n```\n[b](block.md)\n```\n")
        self.assert_problem("missing.md is broken")

    def test_broken_anchor(self):
        self.replace("README.md", "#new-decisions", "#old-decisions")
        self.assert_problem("no such heading")

    def test_anchors_like_github(self):
        text = "# A `b_c`: D & E\n## Same\n## Same\n```\n# Code\n```\n"
        self.assertEqual(check_docs.anchors(text), {"a-b_c-d--e", "same", "same-1"})

    def test_finished_change(self):
        self.write("openspec/changes/labels/tasks.md", "- [x] One\n- [X] Two\n")
        self.assert_problem("archive it")

    def test_change_without_tasks(self):
        (self.root / "openspec/changes/labels/tasks.md").unlink()
        self.assert_problem("no tasks.md")

    def test_crate_missing_in_list(self):
        self.write("crates/lumenark-new/Cargo.toml", "")
        self.assert_problem("lumenark-new is missing")

    def test_crate_with_wrong_status(self):
        self.write("crates/lumenark-cli/Cargo.toml", "")
        self.assert_problem('exists, but its status is "Planned"')

    def test_removed_crate(self):
        self.replace("docs/architecture.md", "| Planned |", "| Exists |")
        self.assert_problem("lumenark-cli does not exist")

    def test_decision_missing_in_index(self):
        self.write("docs/decisions/002-new.md", "# ADR-002: New\n\n**Status:** Accepted\n")
        self.assert_problem("must be in the index")

    def test_decisions_with_the_same_number(self):
        self.write("docs/decisions/001-other.md", "# ADR-001: Other\n\n**Status:** Accepted\n")
        self.replace("docs/decisions/README.md", "\n\n## New", "\n| [001](001-other.md) | Other |\n\n## New")
        self.assert_problem("has the same number")

    def test_reading_table(self):
        self.replace("AGENTS.md", "`lib.rs`", "`gone.rs`")
        self.replace("AGENTS.md", "ADR-001", "ADR-099")
        self.replace("AGENTS.md", "| `library` |", "| `photos` |")
        self.assert_problem("spec photos", "ADR-099", "src/gone.rs")

    def test_requirement_without_scenario(self):
        self.write("openspec/specs/library/spec.md", SPEC.split("#### Scenario")[0])
        self.assert_problem("has no scenario")

    def test_requirement_without_shall(self):
        self.replace("openspec/specs/library/spec.md", "The system SHALL store", "The system stores")
        self.assert_problem("neither SHALL, MUST, nor SHOULD")

    def test_scenario_without_then(self):
        self.replace("openspec/specs/library/spec.md", "**THEN**", "Then")
        self.assert_problem("needs WHEN and THEN")

    def test_scenario_with_wrong_level(self):
        self.replace("openspec/specs/library/spec.md", "#### Scenario", "##### Scenario")
        self.assert_problem("has no scenario", "four hashtags")

    def test_requirement_twice(self):
        self.write("openspec/specs/library/spec.md", SPEC + SPEC.split("## Requirements\n")[1])
        self.assert_problem("is there twice")

    def test_change_of_unknown_requirement(self):
        self.replace("openspec/changes/labels/specs/library/spec.md", "Requirement: Rating", "Requirement: Stars")
        self.assert_problem('changes "Stars"')

    def test_domain_missing_in_lists(self):
        self.write("openspec/specs/export/spec.md", SPEC)
        self.assert_problem("config.yaml", "README.md", "project.md", "nothing uses the domain export")

    def test_dependency_missing(self):
        self.replace("crates/lumenark-core/Cargo.toml", "serde.workspace = true", 'serde.workspace = true\nopen = "5"')
        self.assert_problem("dependency open is missing")

    def test_listed_library_is_not_used(self):
        self.write("Cargo.lock", '[[package]]\nname = "open"\nversion = "5.0.0"\n')
        self.assert_problem("serde is not used")

    def test_planned_library_is_used(self):
        self.replace("crates/lumenark-core/Cargo.toml", "serde.workspace = true", 'serde.workspace = true\nclap = "4"')
        self.assert_problem("dependency clap is missing", "clap is used, but")

    def test_feature_map_with_an_old_text(self):
        self.replace("docs/feature-map.md", "**Brush**", "**Pencil**")
        self.assert_problem("**Pencil**, which is not a text of the app")

    def test_feature_map_with_an_old_requirement(self):
        self.replace("docs/feature-map.md", "`library`: Rating", "`library`: Stars; Rating")
        self.assert_problem('names "Stars"', "needs requirements like")

    def test_feature_map_with_commas_in_a_name(self):
        for file in ("openspec/specs", "openspec/changes/labels/specs"):
            self.replace(f"{file}/library/spec.md", "Requirement: Rating", "Requirement: Stars, Colors, and Flags")
        self.replace("docs/feature-map.md", "`library`: Rating", "`library`: Stars, Colors, and Flags, Colors")
        self.assert_problem('names "Colors"')

    def test_feature_map_with_a_missing_column(self):
        self.replace("docs/feature-map.md", "| Stars |", "|")
        self.assert_problem("needs four columns", "nothing uses the domain library")

    def test_skill_without_entry_for_claude(self):
        (self.root / ".claude/skills/try/SKILL.md").unlink()
        self.assert_problem(".claude/skills/try/SKILL.md: is missing")

    def test_skill_only_for_claude(self):
        self.write(".agents/skills/try/SKILL.md", "")
        self.assert_problem("must start with", "starts differently")

    def test_skill_with_another_description(self):
        self.replace(".agents/skills/try/SKILL.md", "Try it.", "Try it well.")
        self.assert_problem("starts differently")

    def test_skill_that_leads_nowhere(self):
        self.write(".claude/skills/try/SKILL.md", "---\nname: try\ndescription: Try it.\n---\n\nSteps\n")
        self.assert_problem("must lead to")

    def test_job_that_does_not_count(self):
        self.replace(".github/workflows/ci.yml", "needs: [test, docs]", "needs: [test]")
        self.assert_problem('the job docs is missing in the needs of "All checks"')

    def test_job_with_a_comment(self):
        self.replace(".github/workflows/ci.yml", "  docs:\n", "  docs: # New\n")
        self.replace(".github/workflows/ci.yml", "needs: [test, docs]", "needs: [test]")
        self.assert_problem("the job docs is missing")

    def test_needs_over_several_lines(self):
        for needs in (
            "needs: [\n      test,\n      docs,\n    ]",
            "needs:\n      - test\n      - docs",
            "needs:\n    - test\n    - docs",
        ):
            self.write(".github/workflows/ci.yml", FILES[".github/workflows/ci.yml"])
            self.replace(".github/workflows/ci.yml", "needs: [test, docs]", needs)
            self.assert_problem()


class BranchTest(unittest.TestCase):
    def test_names(self):
        for name in ("", "feat/choose-photos", "fix/alpha5", "dependabot/cargo/wgpu-31.0.1"):
            self.assertEqual(list(check_docs.branch_problems(name)), [], name)
        for name in ("claude/project-thread-1", "feat/", "feat/Two_Words", "feat/a/b", "feature/a", "a"):
            self.assertEqual(len(list(check_docs.branch_problems(name))), 1, name)


if __name__ == "__main__":
    unittest.main()
