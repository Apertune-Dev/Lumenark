#!/usr/bin/env python3
"""Generate or verify the root NOTICE from locked dependencies and assets."""

from __future__ import annotations

import argparse
import difflib
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path
from typing import Any
from urllib.parse import quote

ROOT = Path(__file__).resolve().parents[1]
NOTICE_PATH = ROOT / "NOTICE"
CRATE_FILE_PREFIXES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "PATENTS", "COPYRIGHT")


class NoticeError(RuntimeError):
    """A notice cannot be generated completely and deterministically."""


def read_toml(path: Path) -> dict[str, Any]:
    with path.open("rb") as handle:
        return tomllib.load(handle)


def version_parts(version: str) -> tuple[int, ...]:
    try:
        return tuple(int(part) for part in version.split("."))
    except ValueError as error:
        raise NoticeError(f"invalid version: {version}") from error


def verify_tools(config: dict[str, Any]) -> str:
    minimum = version_parts(config.get("python-minimum", "3.11"))
    if sys.version_info[: len(minimum)] < minimum:
        raise NoticeError(
            f"Python {config.get('python-minimum', '3.11')}+ is required; "
            f"running {sys.version.split()[0]}"
        )

    executable = os.environ.get("CARGO_ABOUT", "cargo-about")
    result = subprocess.run(
        [executable, "--version"], capture_output=True, text=True, check=False
    )
    if result.returncode != 0:
        raise NoticeError(
            f"could not run {executable}: {result.stderr.strip() or result.stdout.strip()}"
        )
    actual = result.stdout.strip()
    expected = f"cargo-about {config['cargo-about-version']}"
    if actual != expected:
        raise NoticeError(f"expected `{expected}`, found `{actual}`")
    return executable


def validate_data(data: dict[str, Any]) -> None:
    for key in ("overview", "licenses", "crates"):
        if not isinstance(data.get(key), list):
            raise NoticeError(f"cargo-about JSON is missing the `{key}` array")
    used_crates: set[tuple[str, str]] = set()
    for license_info in data["licenses"]:
        if not isinstance(license_info.get("text"), str) or not license_info["text"].strip():
            name = license_info.get("name", "<unnamed>")
            raise NoticeError(f"empty license text for {name}")
        if not isinstance(license_info.get("used_by"), list):
            raise NoticeError("license entry is missing its `used_by` array")
        for used in license_info["used_by"]:
            crate = used.get("crate", {}) if isinstance(used, dict) else {}
            if not crate.get("name") or not crate.get("version"):
                raise NoticeError("license used_by entry is missing its crate identity")
            used_crates.add((crate["name"], crate["version"]))
    crates: set[tuple[str, str]] = set()
    for entry in data["crates"]:
        package = entry.get("package", {})
        for field in ("name", "version", "manifest_path"):
            if not package.get(field):
                raise NoticeError(f"crate entry is missing `{field}`")
        crates.add((package["name"], package["version"]))
    if crates != used_crates:
        missing = sorted(crates - used_crates)
        unknown = sorted(used_crates - crates)
        raise NoticeError(
            f"crate/license coverage differs; missing={missing}, unknown={unknown}"
        )


def read_text_exact(path: Path) -> str:
    """Read UTF-8 without universal-newline conversion."""
    with path.open("r", encoding="utf-8", newline="") as handle:
        return handle.read()


def run_cargo_about(executable: str, root: Path) -> dict[str, Any]:
    with tempfile.TemporaryDirectory(prefix="lumenark-notices-") as temporary:
        output = Path(temporary) / "licenses.json"
        command = [
            executable,
            "generate",
            "--config",
            str(root / "about.toml"),
            "--manifest-path",
            str(root / "Cargo.toml"),
            "--workspace",
            "--all-features",
            "--locked",
            "--fail",
            "--format",
            "json",
            "--output-file",
            str(output),
        ]
        result = subprocess.run(
            command, cwd=root, capture_output=True, text=True, check=False
        )
        if result.returncode != 0:
            detail = result.stderr.strip() or result.stdout.strip()
            raise NoticeError(f"cargo-about generation failed:\n{detail}")
        try:
            data = json.loads(read_text_exact(output))
        except (OSError, json.JSONDecodeError) as error:
            raise NoticeError(f"could not read cargo-about JSON: {error}") from error
    validate_data(data)
    return data


def text_hash(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def text_block(text: str) -> str:
    """Fence text without altering it, even when it contains Markdown fences."""
    longest = max((len(match.group()) for match in re.finditer(r"`+", text)), default=0)
    fence = "`" * max(3, longest + 1)
    ending = "" if text.endswith("\n") else "\n"
    return f"{fence}text\n{text}{ending}{fence}\n\n"


def read_within_root(root: Path, relative: str) -> str:
    root = root.resolve()
    path = (root / relative).resolve()
    try:
        path.relative_to(root)
    except ValueError as error:
        raise NoticeError(f"notice input escapes the repository: {relative}") from error
    try:
        return read_text_exact(path)
    except (OSError, UnicodeError) as error:
        raise NoticeError(f"could not read UTF-8 notice input {relative}: {error}") from error


def read_crate_file_with_hash(
    package_root: Path, relative: Path, encoding: str = "utf-8"
) -> tuple[str, str]:
    """Read a crate file without following links or escaping its package root.

    Bytes are decoded with the reviewed encoding and are never newline-normalized.
    The returned hash covers the original bytes, so a legacy-encoding transcode is
    still pinned to its exact source file.
    """
    if relative.is_absolute() or ".." in relative.parts:
        raise NoticeError(f"unsafe crate-relative notice path: {relative}")
    resolved_root = package_root.resolve()
    current = package_root
    for part in relative.parts:
        current = current / part
        if current.is_symlink():
            raise NoticeError(f"symbolic link in crate notice path: {current}")
    resolved = current.resolve()
    try:
        resolved.relative_to(resolved_root)
    except ValueError as error:
        raise NoticeError(f"crate notice path escapes package root: {relative}") from error
    if not resolved.is_file():
        raise NoticeError(f"crate notice file is missing: {resolved}")
    try:
        source = resolved.read_bytes()
        text = source.decode(encoding)
    except (OSError, UnicodeError, LookupError) as error:
        raise NoticeError(
            f"could not read crate notice file {resolved} as {encoding}: {error}"
        ) from error
    return text, hashlib.sha256(source).hexdigest()


def read_crate_file(package_root: Path, relative: Path, encoding: str = "utf-8") -> str:
    """Compatibility wrapper returning only the decoded crate file text."""
    return read_crate_file_with_hash(package_root, relative, encoding)[0]


def markdown_url(url: str) -> str:
    return quote(url.replace(" ", "%20"), safe=":/?&=#%+;-_.!~*'")


def render_header(config: dict[str, Any], about: dict[str, Any]) -> str:
    targets = ", ".join(f"`{target}`" for target in about.get("targets", []))
    return f"""# Third-Party Notices

<!-- Generated by packaging/generate_notices.py; do not edit manually. -->

Lumenark itself is licensed under Apache-2.0; see the accompanying `LICENSE`.
This file preserves third-party license and attribution texts for distribution.

## Scope and regeneration

- Generator: `cargo-about {config['cargo-about-version']}` with Python {config.get('python-minimum', '3.11')}+.
- Dependency scope: normal runtime dependencies with all features for {targets}.
- Crate files: standard license, copying, NOTICE, patent, and copyright files,
  reviewed additional files, and every validated `cargo-about` source path. Symlinks,
  external/ambiguous ownership, and paths outside a package root are rejected.
  Legacy encodings require an explicit reviewed entry; text is transcoded to UTF-8
  without newline conversion and the source bytes are hashed.
- Canonical SPDX fallbacks require an exact reviewed crate set per unsourced crate:
  the complete set for sourceless variants or the unsourced subset for mixed variants.
  External fetched-source paths are rejected pending explicit reviewed provenance.
- Build-only and dev-only dependency branches are excluded. Review any build script
  that embeds third-party source or data separately.
- Run `python3 packaging/generate_notices.py` after changing relevant inputs and
  review the resulting diff. Run `python3 packaging/generate_notices.py --check`
  to verify freshness. Generation can require network access to retrieve license
  files omitted from published crates; packaging this committed file is offline.

"""


def render_assets(config: dict[str, Any], root: Path) -> str:
    output = ["## Bundled third-party assets\n\n"]
    for asset in sorted(config.get("assets", []), key=lambda item: item["name"]):
        output.append(f"### {asset['name']}\n\n")
        output.append(f"- Component: `{asset['path']}`\n")
        output.append(f"- License: `{asset['license']}`\n")
        output.append(f"- Source: <{markdown_url(asset['source'])}>\n")
        if asset.get("attribution"):
            output.append(f"- Attribution: {asset['attribution']}\n")
        if asset.get("notes"):
            output.append(f"- Notes: {asset['notes']}\n")
        output.append("\n")
        for relative in asset["files"]:
            text = read_within_root(root, relative)
            output.append(f"#### `{relative}`\n\n")
            output.append(f"**Text SHA-256:** `{text_hash(text)}`\n\n")
            output.append(text_block(text))
    return "".join(output)


def package_roots(
    data: dict[str, Any], external_only: bool = False
) -> dict[tuple[str, str], Path]:
    packages: dict[tuple[str, str], Path] = {}
    for entry in data["crates"]:
        package = entry["package"]
        package_root = Path(package["manifest_path"]).parent
        # Copies of the crates of others have no source either.
        is_own = package.get("source") is None and package_root.parent.name != "vendor"
        if external_only and is_own:
            continue
        key = package["name"], package["version"]
        if not package_root.is_dir():
            raise NoticeError(
                f"package source is unavailable for {package['name']} {package['version']}: "
                f"{package_root}"
            )
        if key in packages and packages[key] != package_root:
            raise NoticeError(f"ambiguous package sources for {key[0]} {key[1]}")
        packages[key] = package_root
    return packages


def collect_crate_files(data: dict[str, Any], config: dict[str, Any]) -> list[dict[str, str]]:
    packages = package_roots(data, external_only=True)

    # Explicit entries control both nonstandard files and legacy encodings. An
    # encoding is never guessed from the contents of a legal notice.
    additional_files: dict[tuple[str, str, str], dict[str, Any]] = {}
    for additional in config.get("crate_files", []):
        try:
            key = (additional["crate"], additional["version"], additional["path"])
        except (KeyError, TypeError) as error:
            raise NoticeError("each crate file needs crate, version, and path") from error
        relative = Path(key[2])
        normalized = (key[0], key[1], relative.as_posix())
        if normalized in additional_files:
            raise NoticeError(f"duplicate additional crate file: {normalized}")
        encoding = additional.get("encoding", "utf-8")
        if encoding not in {"utf-8", "cp1252"}:
            raise NoticeError(f"unapproved crate file encoding {encoding!r}: {normalized}")
        additional_files[normalized] = additional

    records: dict[tuple[str, str, str], dict[str, str]] = {}
    for (name, version), package_root in packages.items():
        for path in package_root.rglob("*"):
            if path.is_symlink():
                raise NoticeError(f"symbolic link in crate notice path: {path}")
            if not path.name.upper().startswith(CRATE_FILE_PREFIXES):
                continue
            relative = path.relative_to(package_root)
            if any(part in {".git", "target"} for part in relative.parts):
                continue
            if not path.is_file():
                continue
            key = name, version, relative.as_posix()
            additional = additional_files.get(key, {})
            encoding = additional.get("encoding", "utf-8")
            text, source_hash = read_crate_file_with_hash(package_root, relative, encoding)
            records[key] = {
                "name": name,
                "version": version,
                "path": relative.as_posix(),
                "text": text,
                "source_sha256": source_hash,
                "encoding": encoding,
                "reason": additional.get("reason", ""),
            }

    for key, additional in additional_files.items():
        package_key = key[0], key[1]
        if package_key not in packages:
            raise NoticeError(
                f"additional file references an unknown crate version: {key[0]} {key[1]}"
            )
        if key in records:
            continue
        relative = Path(key[2])
        encoding = additional.get("encoding", "utf-8")
        text, source_hash = read_crate_file_with_hash(
            packages[package_key], relative, encoding
        )
        records[key] = {
            "name": key[0],
            "version": key[1],
            "path": relative.as_posix(),
            "text": text,
            "source_sha256": source_hash,
            "encoding": encoding,
            "reason": additional.get("reason", ""),
        }

    return sorted(
        records.values(),
        key=lambda item: (item["name"], item["version"], item["path"], text_hash(item["text"])),
    )


def crate_record_key(record: dict[str, str]) -> tuple[str, str, str]:
    return record["name"], record["version"], record["path"]


def merge_crate_records(
    records: list[dict[str, str]], additional: list[dict[str, str]]
) -> list[dict[str, str]]:
    merged = {crate_record_key(record): record for record in records}
    for record in additional:
        key = crate_record_key(record)
        previous = merged.get(key)
        if previous is not None:
            if (
                previous["text"] != record["text"]
                or previous["source_sha256"] != record["source_sha256"]
            ):
                raise NoticeError(f"conflicting crate notice records for {key}")
            continue
        merged[key] = record
    return sorted(
        merged.values(),
        key=lambda item: (item["name"], item["version"], item["path"], text_hash(item["text"])),
    )


def prepare_crate_files(data: dict[str, Any], config: dict[str, Any]) -> list[dict[str, str]]:
    records = collect_crate_files(data, config)
    source_records = validate_provenance(data, config, records)
    return merge_crate_records(records, source_records)


def render_crate_records(records: list[dict[str, str]]) -> str:
    output = ["## Crate license and notice files\n\n"]
    if not records:
        output.append("No crate license or notice files were found.\n\n")
        return "".join(output)
    for record in records:
        output.append(
            f"### `{record['name']} {record['version']}` — `{record['path']}`\n\n"
        )
        if record["reason"]:
            output.append(f"**Review note:** {record['reason']}\n\n")
        output.append(f"**Source SHA-256:** `{record['source_sha256']}`\n\n")
        output.append(f"**Text SHA-256:** `{text_hash(record['text'])}`\n\n")
        if record["encoding"] != "utf-8":
            output.append(
                f"**Source encoding:** `{record['encoding']}`; decoded to UTF-8 "
                "without newline conversion.\n\n"
            )
        output.append(text_block(record["text"]))
    return "".join(output)


def render_crate_files(data: dict[str, Any], config: dict[str, Any]) -> str:
    return render_crate_records(prepare_crate_files(data, config))


def crate_sort_key(item: dict[str, Any]) -> tuple[str, ...]:
    crate = item["crate"]
    return (
        crate["name"],
        crate["version"],
        crate.get("repository") or "",
        crate.get("license") or "",
    )


def license_sort_key(item: dict[str, Any]) -> tuple[Any, ...]:
    used_by = tuple(sorted(crate_sort_key(entry) for entry in item["used_by"]))
    return item["name"], item["id"], text_hash(item["text"]), used_by


def render_crates(data: dict[str, Any]) -> str:
    output = ["## Crate licenses\n\n"]
    output.append("| License | Crate count |\n|---|---:|\n")
    for overview in sorted(
        data["overview"],
        key=lambda item: (item["name"], item.get("id", ""), item["count"]),
    ):
        name = overview["name"].replace("|", "\\|")
        output.append(f"| {name} | {overview['count']} |\n")
    output.append("\n")

    licenses = sorted(data["licenses"], key=license_sort_key)
    for license_info in licenses:
        digest = text_hash(license_info["text"])
        output.append(
            f"### {license_info['name']} — `{license_info['id']}` — `{digest[:12]}`\n\n"
        )
        output.append(f"**Text SHA-256:** `{digest}`\n\n")
        output.append("**Used by:**\n\n")
        used_by = sorted(license_info["used_by"], key=crate_sort_key)
        for item in used_by:
            crate = item["crate"]
            url = crate.get("repository") or f"https://crates.io/crates/{crate['name']}"
            expression = crate.get("license") or license_info["id"]
            output.append(
                f"- [`{crate['name']} {crate['version']}`]({markdown_url(url)}) — `{expression}`\n"
            )
        output.append("\n**License and notice text:**\n\n")
        output.append(text_block(license_info["text"]))
    return "".join(output)


def crate_identity(key: tuple[str, str]) -> str:
    return f"{key[0]} {key[1]}"


def source_encoding(
    config: dict[str, Any], owner_keys: list[tuple[str, str]], relative: Path
) -> str:
    encodings = set()
    for additional in config.get("crate_files", []):
        key = (additional.get("crate"), additional.get("version"))
        if key in owner_keys and Path(additional.get("path", "")).as_posix() == relative.as_posix():
            encodings.add(additional.get("encoding", "utf-8"))
    if len(encodings) > 1:
        raise NoticeError(f"conflicting encodings for crate source {relative}")
    return next(iter(encodings), "utf-8")


def validate_source_records(
    license_info: dict[str, Any],
    packages: dict[tuple[str, str], Path],
    config: dict[str, Any],
) -> list[dict[str, str]]:
    """Validate one harvested source path and return crate-relative records."""
    source_path = license_info.get("source_path")
    if not isinstance(source_path, str) or not source_path.strip():
        raise NoticeError(f"invalid license source path for {license_info['id']}")
    original = Path(source_path)
    if not original.is_absolute() or ".." in original.parts:
        raise NoticeError(f"unsafe license source path for {license_info['id']}: {source_path}")
    path = Path(os.path.abspath(source_path))
    owners: dict[Path, list[tuple[tuple[str, str], Path]]] = {}
    for used in license_info["used_by"]:
        crate = used["crate"]
        key = (crate["name"], crate["version"])
        package_root = packages.get(key)
        if package_root is None:
            raise NoticeError(f"license source references an unknown crate: {key}")
        root = Path(os.path.abspath(str(package_root)))
        try:
            relative = path.relative_to(root)
        except ValueError:
            continue
        owners.setdefault(root, []).append((key, relative))
    if not owners:
        raise NoticeError(
            f"external or fetched license source is not allowed without reviewed "
            f"provenance for {license_info['id']}: {source_path}"
        )
    if len(owners) != 1:
        raise NoticeError(f"ambiguous license source ownership for {source_path}")
    root, entries = next(iter(owners.items()))
    relatives = {relative.as_posix() for _, relative in entries}
    if len(relatives) != 1:
        raise NoticeError(f"ambiguous license source path for {source_path}")
    relative = entries[0][1]
    owner_keys = sorted({key for key, _ in entries})
    encoding = source_encoding(config, owner_keys, relative)
    text, source_hash = read_crate_file_with_hash(root, relative, encoding)
    if text != license_info["text"]:
        raise NoticeError(
            f"license source bytes do not match cargo-about text for {license_info['id']}: "
            f"{relative}"
        )
    return [
        {
            "name": key[0],
            "version": key[1],
            "path": relative.as_posix(),
            "text": text,
            "source_sha256": source_hash,
            "encoding": encoding,
            "reason": "Validated cargo-about source path.",
        }
        for key in owner_keys
    ]


def validate_provenance(
    data: dict[str, Any],
    config: dict[str, Any],
    records: list[dict[str, str]] | None = None,
) -> list[dict[str, str]]:
    """Validate source files and require fallback approval per unsourced crate."""
    if records is None:
        records = collect_crate_files(data, config)
    packages = package_roots(data)
    source_records: list[dict[str, str]] = []
    for item in data["licenses"]:
        if item.get("source_path") is not None:
            source_records.extend(validate_source_records(item, packages, config))
    all_records = merge_crate_records(records, source_records)
    by_crate: dict[tuple[str, str], list[dict[str, str]]] = {}
    for record in all_records:
        by_crate.setdefault((record["name"], record["version"]), []).append(record)

    variants: dict[tuple[str, str], dict[str, Any]] = {}
    required: dict[tuple[str, str], set[tuple[str, str]]] = {}
    for item in data["licenses"]:
        key = (item["id"], text_hash(item["text"]))
        if key in variants:
            raise NoticeError(f"ambiguous aggregated license variant: {key!r}")
        variants[key] = item
        used_keys = {
            (used["crate"]["name"], used["crate"]["version"])
            for used in item["used_by"]
        }
        if item.get("source_path") is None:
            # Keep sourceless variants conservative even if another collector
            # finds a matching file; the complete set remains explicitly reviewed.
            required[key] = used_keys
        else:
            required[key] = {
                crate_key
                for crate_key in used_keys
                if not any(
                    record["text"] == item["text"]
                    for record in by_crate.get(crate_key, [])
                )
            }

    entries = config.get("canonical_fallbacks", [])
    if not isinstance(entries, list):
        raise NoticeError("canonical_fallbacks must be an array of tables")
    approved: dict[tuple[str, str], tuple[str, ...]] = {}
    for entry in entries:
        if not isinstance(entry, dict):
            raise NoticeError("each canonical fallback must be a table")
        key = (str(entry.get("id", "")), str(entry.get("text_sha256", "")))
        if not all(key) or key in approved:
            raise NoticeError(f"duplicate or incomplete canonical fallback: {key!r}")
        reason = str(entry.get("reason", "")).strip()
        crates = entry.get("crates")
        if not reason or not isinstance(crates, list) or not crates:
            raise NoticeError(f"canonical fallback {key!r} needs a reason and crate list")
        if any(not isinstance(crate, str) or not crate.strip() for crate in crates):
            raise NoticeError(f"canonical fallback {key!r} has an invalid crate entry")
        normalized = tuple(sorted(crate.strip() for crate in crates))
        if len(set(normalized)) != len(normalized):
            raise NoticeError(f"canonical fallback {key!r} repeats a crate")
        approved[key] = normalized

    for key in approved:
        if key not in variants:
            raise NoticeError(f"canonical fallback {key!r} matches no license variant")
    for key, item in variants.items():
        expected = {crate_identity(crate_key) for crate_key in required[key]}
        actual = set(approved.get(key, ()))
        if expected and key not in approved:
            raise NoticeError(
                f"license variant {item['id']} ({key[1]}) has unsourced crates; "
                "add a reviewed [[canonical_fallbacks]] entry"
            )
        if actual != expected:
            missing = sorted(expected - actual)
            unexpected = sorted(actual - expected)
            raise NoticeError(
                f"canonical fallback {key!r} crate set changed; "
                f"missing={missing}, unexpected={unexpected}"
            )
    return merge_crate_records([], source_records)


def render_notice(
    data: dict[str, Any], config: dict[str, Any], about: dict[str, Any], root: Path
) -> str:
    validate_data(data)
    records = prepare_crate_files(data, config)
    return "".join(
        (
            render_header(config, about),
            render_assets(config, root),
            render_crate_records(records),
            render_crates(data),
        )
    )


def generate(root: Path = ROOT) -> str:
    config = read_toml(root / "packaging" / "notices.toml")
    about = read_toml(root / "about.toml")
    executable = verify_tools(config)
    data = run_cargo_about(executable, root)
    return render_notice(data, config, about, root)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check", action="store_true", help="fail instead of writing when NOTICE is stale"
    )
    args = parser.parse_args()
    try:
        rendered = generate()
        if args.check:
            current = read_text_exact(NOTICE_PATH) if NOTICE_PATH.exists() else ""
            if current != rendered:
                print("NOTICE is stale; run python3 packaging/generate_notices.py", file=sys.stderr)
                difference = difflib.unified_diff(
                    current.splitlines(), rendered.splitlines(), lineterm=""
                )
                for line in list(difference)[:120]:
                    print(line, file=sys.stderr)
                return 1
            print(f"NOTICE is up to date: {text_hash(rendered)}")
        else:
            with NOTICE_PATH.open("w", encoding="utf-8", newline="") as handle:
                handle.write(rendered)
            print(f"wrote {NOTICE_PATH} ({len(rendered.encode('utf-8'))} bytes)")
    except NoticeError as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
