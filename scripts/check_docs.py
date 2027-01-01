#!/usr/bin/env python3
"""Checks that the documents fit together, and fit to the code.

Run it from anywhere: python3 scripts/check_docs.py
It needs only the standard library of Python 3.11 or newer.
"""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DELTAS = ("ADDED", "MODIFIED", "REMOVED", "RENAMED")
NOT_USED = "Reviewed for planned features"
# From "Branches" in AGENTS.md. Dependabot chooses its own names.
BRANCH = r"(feat|fix|docs|refactor|perf|test|chore|spec)/[a-z0-9]+(-[a-z0-9]+)*|dependabot/.+"


def without_code(text):
    """The text without code blocks, whose content is neither a link nor a heading."""
    return re.sub(r"^( *)(```|~~~).*?^\1\2[ \t]*$", "", text, flags=re.M | re.S)


def anchors(text):
    """The anchors that GitHub makes for the headings of a document."""
    found = {}
    for heading in re.findall(r"^#{1,6} +(.+?) *#*$", without_code(text), re.M):
        heading = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", heading).lower()
        name = re.sub(r"[^\w\- ]", "", heading).replace(" ", "-")
        count = found.get(name, 0)
        found[name] = count + 1
        if count:
            found[f"{name}-{count}"] = 1
    return set(found)


def section(text, title):
    """The text below a heading, up to the next one of the same or a higher level."""
    match = re.search(rf"^(#+) {re.escape(title)}$", text, re.M)
    if not match:
        return None
    rest = text[match.end() :]
    end = re.search(rf"^#{{1,{len(match[1])}}} ", rest, re.M)
    return rest[: end.start()] if end else rest


def rows(text):
    """The cells of all rows of the tables in a text, without their headers."""
    result = []
    lines = text.splitlines()
    for number, line in enumerate(lines):
        if not line.startswith("|") or re.match(r"^\|[\s:|-]+$", line):
            continue
        if number + 1 < len(lines) and re.match(r"^\|[\s:|-]+$", lines[number + 1]):
            continue
        result.append([cell.strip() for cell in line.strip().strip("|").split("|")])
    return result


def markdown_files(root):
    command = ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "*.md"]
    names = subprocess.check_output(command, cwd=root, text=True).split("\0")
    return sorted(
        root / name
        for name in set(names)
        if name and not name.startswith("vendor/") and (root / name).is_file()
    )


def check_links(root, files):
    known = {}
    for file in files:
        text = without_code(file.read_text(encoding="utf-8"))
        for target in re.findall(r"\]\(<?([^)\s>]+)>?(?: \"[^\"]*\")?\)", text):
            if re.match(r"[a-z][a-z0-9+.-]*:", target):
                continue
            path, _, anchor = target.partition("#")
            place = (file.parent / path).resolve() if path else file
            name = file.relative_to(root)
            if not place.exists():
                yield f"{name}: the link to {target} is broken"
            elif anchor and place.suffix == ".md":
                if place not in known:
                    known[place] = anchors(place.read_text(encoding="utf-8"))
                if anchor not in known[place]:
                    yield f"{name}: {target} has no such heading"


def check_changes(root):
    """Changes without open tasks belong to the archive."""
    for folder in sorted((root / "openspec/changes").iterdir()):
        if not folder.is_dir() or folder.name == "archive":
            continue
        name = folder.relative_to(root)
        tasks = folder / "tasks.md"
        if not tasks.is_file():
            yield f"{name}: has no tasks.md"
            continue
        boxes = re.findall(r"^\s*[-*] \[([ xX])\]", tasks.read_text(encoding="utf-8"), re.M)
        if not boxes:
            yield f"{name}/tasks.md: has no tasks"
        elif " " not in boxes:
            yield f'{name}: is finished, so archive it (see "Changes and specs" in AGENTS.md)'


def check_crates(root):
    """The list of crates has all that exist, with the right status."""
    text = (root / "docs/architecture.md").read_text(encoding="utf-8")
    listed = {row[0].strip("`"): row[-1] for row in rows(section(text, "Crate Structure") or "")}
    existing = {file.parent.name for file in (root / "crates").glob("*/Cargo.toml")}
    place = "docs/architecture.md"
    for name in sorted(existing - listed.keys()):
        yield f"{place}: the crate {name} is missing in the list"
    for name, status in sorted(listed.items()):
        if name in existing and status != "Exists":
            yield f'{place}: the crate {name} exists, but its status is "{status}"'
        elif name not in existing and status != "Planned":
            yield f'{place}: the crate {name} does not exist, but its status is "{status}"'


def check_decisions(root):
    """Every decision has one row in the index, and a number of its own."""
    folder = root / "docs/decisions"
    index = (folder / "README.md").read_text(encoding="utf-8")
    linked = re.findall(r"^\| \[(\d+)\]\(([^)]+)\)", index, re.M)
    names = [name for _, name in linked]
    numbers = {}
    for file in sorted(folder.glob("*.md")):
        if file.name == "README.md":
            continue
        place = file.relative_to(root)
        number = file.name[:3]
        if not re.match(r"\d{3}-", file.name):
            yield f"{place}: the name must start with a number like 048-"
            continue
        if number in numbers:
            yield f"{place}: {numbers[number]} has the same number"
        numbers[number] = file.name
        if names.count(file.name) != 1:
            yield f"{place}: must be in the index docs/decisions/README.md once"
        text = file.read_text(encoding="utf-8")
        if not text.startswith(f"# ADR-{number}: "):
            yield f'{place}: must start with "# ADR-{number}: "'
        if "**Status:**" not in text:
            yield f"{place}: has no status"
    for number, name in linked:
        if not name.startswith(f"{number}-"):
            yield f"docs/decisions/README.md: {number} links to {name}"


def check_reading_table(root):
    """The specs, decisions, and files that AGENTS.md sends agents to exist."""
    text = section((root / "AGENTS.md").read_text(encoding="utf-8"), "What to read")
    table = rows(text or "")
    if not table:
        yield 'AGENTS.md: the table in "What to read" is missing'
    decisions = {file.name[:3] for file in (root / "docs/decisions").glob("[0-9]*.md")}
    for task, specs, reading, code in table:
        place = f'AGENTS.md: "{task}" names'
        for spec in re.findall(r"`([^`]+)`", specs):
            if not (root / "openspec/specs" / spec / "spec.md").is_file():
                yield f"{place} the spec {spec}, which does not exist"
        for number in re.findall(r"\b\d{3}\b", reading):
            if number not in decisions:
                yield f"{place} ADR-{number}, which does not exist"
        paths = [root / path for path in re.findall(r"`([^`]+)`", reading)]
        for part in code.split(";"):
            crate, colon, _ = part.partition(":")
            for name in re.findall(r"`([^`]+)`", part):
                if colon:
                    paths.append(root / f"crates/lumenark-{crate.strip()}/src" / name)
                elif name.startswith("lumenark-"):
                    paths.append(root / "crates" / name)
                else:
                    paths.append(root / name)
        for path in paths:
            if not path.exists():
                yield f"{place} {path.relative_to(root)}, which does not exist"


def requirements(text):
    """The name and text of each requirement."""
    parts = re.split(r"^### Requirement: (.+)$", without_code(text), flags=re.M)
    for name, body in zip(parts[1::2], parts[2::2]):
        yield name.strip(), re.split(r"^#{1,3} ", body, flags=re.M)[0]


def check_requirements(place, found):
    """The format of requirements, which is the same in specs and in changes."""
    names = set()
    for name, body in found:
        where = f'{place}: "{name}"'
        if name in names:
            yield f"{where} is there twice"
        names.add(name)
        parts = re.split(r"^#### Scenario: (.+)$", body, flags=re.M)
        if not re.search(r"\b(SHALL|MUST|SHOULD)\b", parts[0]):
            yield f"{where} says neither SHALL, MUST, nor SHOULD"
        if len(parts) == 1:
            yield f"{where} has no scenario"
        for scenario, steps in zip(parts[1::2], parts[2::2]):
            if "**WHEN**" not in steps or "**THEN**" not in steps:
                yield f'{where}: the scenario "{scenario}" needs WHEN and THEN'
        if re.search(r"^#{5,} *Scenario", body, re.M) or re.search(r"^\*\*Scenario", body, re.M):
            yield f"{where}: scenarios need exactly four hashtags"


def check_specs(root):
    specs = {}
    for file in sorted((root / "openspec/specs").glob("*/spec.md")):
        place = file.relative_to(root)
        text = file.read_text(encoding="utf-8")
        for title in ("Purpose", "Requirements"):
            if section(text, title) is None:
                yield f'{place}: has no heading "## {title}"'
        found = list(requirements(text))
        specs[file.parent.name] = {name for name, _ in found}
        yield from check_requirements(place, found)

    config = (root / "openspec/config.yaml").read_text(encoding="utf-8")
    domains = re.search(r"^domains:\n((?:  - .+\n?)+)", config, re.M)
    listed = set(re.findall(r"- (\S+)", domains[1])) if domains else set()
    for name in sorted(specs.keys() ^ listed):
        yield f"openspec/config.yaml: the domain {name} is only in one of the list and openspec/specs"
    for document in ("README.md", "openspec/project.md"):
        text = (root / document).read_text(encoding="utf-8")
        for name in sorted(specs):
            if f"`{name}`" not in text:
                yield f"{document}: the domain {name} is missing"

    for file in sorted((root / "openspec/changes").glob("*/specs/*/spec.md")):
        place = file.relative_to(root)
        domain = file.parent.name
        text = file.read_text(encoding="utf-8")
        titles = [kind for kind in DELTAS if section(text, f"{kind} Requirements") is not None]
        if not titles:
            yield f'{place}: needs a heading like "## ADDED Requirements"'
        for kind in titles:
            found = list(requirements(section(text, f"{kind} Requirements")))
            if kind in ("ADDED", "MODIFIED"):
                yield from check_requirements(place, found)
            if kind in ("MODIFIED", "REMOVED"):
                for name, _ in found:
                    if name not in specs.get(domain, ()):
                        yield f'{place}: changes "{name}", which openspec/specs/{domain} does not have'


def direct_dependencies(root):
    """The names of all crates that the workspace uses directly."""
    names = set()
    shared = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    shared = shared.get("workspace", {}).get("dependencies", {})
    for file in sorted((root / "crates").glob("*/Cargo.toml")):
        manifest = tomllib.loads(file.read_text(encoding="utf-8"))
        for table in [manifest, *manifest.get("target", {}).values()]:
            for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
                for name, value in table.get(kind, {}).items():
                    if isinstance(value, dict) and value.get("workspace"):
                        value = shared.get(name, {})
                    if isinstance(value, dict):
                        if "path" in value:
                            continue
                        name = value.get("package", name)
                    names.add(name)
    return names


def check_dependencies(root):
    """Direct dependencies are listed, and libraries that are listed are used."""
    place = "docs/dependencies.md"
    text = (root / place).read_text(encoding="utf-8")
    planned = section(text, NOT_USED) or ""
    used_text = text.replace(planned, "") if planned else text
    direct = direct_dependencies(root)
    lock = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))
    locked = {package["name"] for package in lock["package"]}

    def crates(table):
        for row in rows(table):
            if len(row) == 4:
                yield re.findall(r"`([^`\s]+)[^`]*`", row[1])

    listed = {name for names in crates(used_text) for name in names}
    for name in sorted(direct - listed):
        yield f"{place}: the dependency {name} is missing"
    tools = section(text, "Release Tooling") or ""
    for names in crates(used_text.replace(tools, "") if tools else used_text):
        if names and not any(n in locked or ("/" in n and (root / n).exists()) for n in names):
            yield f'{place}: {names[0]} is not used. Remove it, or move it to "{NOT_USED}"'
    for names in crates(planned):
        for name in names:
            if name in direct:
                yield f'{place}: {name} is used, but it is still in "{NOT_USED}"'


def check_feature_map(root):
    """The feature map names requirements and texts of the app that exist, and has all domains."""
    place = "docs/feature-map.md"
    text = (root / place).read_text(encoding="utf-8")
    catalog = (root / "crates/lumenark-app/src/locales/en.ftl").read_text(encoding="utf-8")
    # The values of messages, and of their variants like "[brush] Brush"
    values = re.findall(r"^(?:[a-z][\w-]* =|\s+\.[\w-]+ =|\s+\*?\[[^\]]+\]) *(.+?) *$", catalog, re.M)
    specs = {
        file.parent.name: {name for name, _ in requirements(file.read_text(encoding="utf-8"))}
        for file in (root / "openspec/specs").glob("*/spec.md")
    }
    named = set()
    for row in rows(text):
        where = f'{place}: "{row[0]}"'
        if len(row) != 4:
            yield f"{where} needs four columns"
            continue
        for label in re.findall(r"\*\*([^*]+)\*\*", " ".join(row[:3])):
            if label not in values:
                yield f"{where} names **{label}**, which is not a text of the app in en.ftl"
        for part in row[3].split(";"):
            match = re.fullmatch(r"\s*`([^`]+)`: (.+)", part)
            if not match:
                yield f"{where} needs requirements like `library`: Star Ratings"
                continue
            domain, names = match[1], match[2]
            named.add(domain)
            # Some names contain commas, so take out the longest ones first.
            for name in sorted(specs.get(domain, ()), key=len, reverse=True):
                names = re.sub(rf"(^|, ){re.escape(name)}(?=,|$)", r"\1", names.strip())
            for name in names.split(","):
                if name.strip():
                    yield f'{where} names "{name.strip()}", which openspec/specs/{domain} does not have'
    for domain in sorted(specs.keys() - named):
        yield f"{place}: nothing uses the domain {domain}"


def check_skills(root):
    """Claude reads only .claude/skills, so each skill has an entry there that leads to it."""
    shared = root / ".agents/skills"
    claude = root / ".claude/skills"
    names = {file.parent.name for file in [*shared.glob("*/SKILL.md"), *claude.glob("*/SKILL.md")]}
    for name in sorted(names):
        heads = []
        for folder in (shared, claude):
            file = folder / name / "SKILL.md"
            place = file.relative_to(root)
            if not file.is_file():
                yield f"{place}: is missing"
                continue
            text = file.read_text(encoding="utf-8")
            head = re.match(r"---\n(.*?)^---$", text, re.M | re.S)
            heads.append(head[1] if head else "")
            if f"name: {name}\n" not in heads[-1] or "\ndescription: " not in heads[-1]:
                yield f"{place}: must start with its name and description"
            if folder == claude and f".agents/skills/{name}/SKILL.md" not in text:
                yield f"{place}: must lead to .agents/skills/{name}/SKILL.md"
        if len(heads) == 2 and heads[0] != heads[1]:
            yield f".claude/skills/{name}/SKILL.md: starts differently than the one in .agents/skills"


def check_ci(root):
    """Every job counts for "All checks", or it could fail without anybody noticing."""
    place = ".github/workflows/ci.yml"
    text = (root / place).read_text(encoding="utf-8")
    jobs = re.split(r"^jobs:$", text, flags=re.M)[-1]
    names = set(re.findall(r"^  ([\w-]+):(?: *#.*)?$", jobs, re.M)) - {"all"}
    # A list in one line or over several, with brackets or with dashes
    needs = re.search(r"^  all:.*\n(?:(?:    .*)?\n)*?    needs:((?:.*\n)(?:      .*\n|    [\]-].*\n)*)", jobs, re.M)
    needed = set(re.findall(r"[\w-]*\w", re.sub(r"#.*", "", needs[1]))) if needs else set()
    for name in sorted(names - needed):
        yield f'{place}: the job {name} is missing in the needs of "All checks"'


def problems(root):
    yield from check_links(root, markdown_files(root))
    yield from check_changes(root)
    yield from check_crates(root)
    yield from check_decisions(root)
    yield from check_reading_table(root)
    yield from check_specs(root)
    yield from check_dependencies(root)
    yield from check_feature_map(root)
    yield from check_skills(root)
    yield from check_ci(root)


def branch_problems(branch):
    """Checks the name of a branch. It is empty if there is no pull request."""
    if branch and not re.fullmatch(BRANCH, branch):
        yield f"The branch {branch!r} needs a name like feat/short-description, see Branches in AGENTS.md"


def main():
    # GitHub sets this for pull requests.
    branch = os.environ.get("GITHUB_HEAD_REF", "")
    found = [*problems(ROOT), *branch_problems(branch)]
    for problem in found:
        print(problem)
    print(f"{len(found)} problems in the documents" if found else "The documents are fine")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
