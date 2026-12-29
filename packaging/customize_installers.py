"""Add and verify the handling of notices and languages in pinned cargo-dist global artifacts.

cargo-dist 0.34.0 generates the installer templates. This script deliberately uses
exact markers so a tool upgrade cannot silently drop the redistribution files.
Run it after `dist build --artifacts=global`; use `--check` to verify without writing.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

import check_package_notices as package_check

ROOT = Path(__file__).resolve().parents[1]
DISTRIB = ROOT / "target" / "distrib"
# Keep this release inventory explicit so a missing application cannot be
# silently ignored. Additional generated applications are checked automatically.
# The MCP server is part of the app (ADR-062).
REQUIRED_APPLICATIONS = ("lumenark-app",)

SHELL_MARKER = """    ignore rm -rf \"$_install_temp\" \"$_lib_install_temp\"

    say \"everything's installed!\"
"""
SHELL_INJECTION = """    # Lumenark: preserve redistribution notices with the installed application.
    need_cmd cp
    _notice_install_dir=\"$_receipt_install_dir/share/doc/lumenark\"
    ensure mkdir -p \"$_notice_install_dir\"
    ensure cp \"$_src_dir/LICENSE\" \"$_notice_install_dir/LICENSE\"
    ensure cp \"$_src_dir/NOTICE\" \"$_notice_install_dir/NOTICE\"
    # The app looks for its languages here.
    _language_install_dir=\"$_receipt_install_dir/share/lumenark/locales\"
    ensure mkdir -p \"$_language_install_dir\"
    ensure cp \"$_src_dir/locales/\"*.ftl \"$_language_install_dir/\"

"""
SHELL_REPLACEMENT = """    ignore rm -rf \"$_install_temp\" \"$_lib_install_temp\"

""" + SHELL_INJECTION + """    say \"everything's installed!\"
"""

POWERSHELL_RETURN_MARKER = """  return @{
    \"bin_paths\" = $bin_paths
    \"lib_paths\" = $lib_paths
    \"staticlib_paths\" = $staticlib_paths
  }
"""
POWERSHELL_RETURN_REPLACEMENT = """  return @{
    \"bin_paths\" = $bin_paths
    \"lib_paths\" = $lib_paths
    \"staticlib_paths\" = $staticlib_paths
    \"notice_dir\" = $tmp
  }
"""
POWERSHELL_INSTALL_MARKER = """  $formatted_bins = ($info[\"bins\"] | ForEach-Object { '\"' + $_ + '\"' }) -join \",\"
"""
POWERSHELL_INSTALL_INJECTION = """  # Lumenark: preserve redistribution notices with the installed application.
  $notice_source_dir = $artifacts[\"notice_dir\"]
  $notice_dest_dir = Join-Path $receipt_dest_dir \"share/doc/lumenark\"
  $null = New-Item -Force -ItemType Directory -Path $notice_dest_dir
  Copy-Item (Join-Path $notice_source_dir \"LICENSE\") -Destination $notice_dest_dir -ErrorAction Stop
  Copy-Item (Join-Path $notice_source_dir \"NOTICE\") -Destination $notice_dest_dir -ErrorAction Stop
  # The app looks for its languages here.
  $language_dest_dir = Join-Path $receipt_dest_dir \"share/lumenark/locales\"
  $null = New-Item -Force -ItemType Directory -Path $language_dest_dir
  Copy-Item (Join-Path $notice_source_dir \"locales/*.ftl\") -Destination $language_dest_dir -Force -ErrorAction Stop

"""
POWERSHELL_INSTALL_REPLACEMENT = POWERSHELL_INSTALL_INJECTION + POWERSHELL_INSTALL_MARKER

HOMEBREW_MARKER = """    leftover_contents = Dir[\"*\"] - doc_files
"""
HOMEBREW_INJECTION = """    # Lumenark: install NOTICE explicitly rather than relying on leftovers.
    pkgshare.install \"NOTICE\"
    # The app looks for its languages here.
    (share/\"lumenark\").install \"locales\"
    leftover_contents = Dir[\"*\"] - doc_files - [\"NOTICE\", \"locales\"]
"""


class CustomizeError(RuntimeError):
    """A generated installer changed or a global artifact failed verification."""


def read_text_exact(path: Path) -> str:
    with path.open("r", encoding="utf-8", newline="") as handle:
        return handle.read()


def write_text_exact(path: Path, text: str) -> None:
    with path.open("w", encoding="utf-8", newline="") as handle:
        handle.write(text)


def apply_marker(
    text: str,
    marker: str,
    replacement: str,
    injection: str,
    path: Path,
    check: bool,
) -> str:
    """Apply one exact template edit, or require it in --check mode."""
    marker_count = text.count(marker)
    replacement_count = text.count(replacement)
    injection_count = text.count(injection)
    expected_marker_count = replacement.count(marker)
    if injection_count:
        if (
            injection_count != 1
            or replacement_count != 1
            or marker_count != expected_marker_count
        ):
            raise CustomizeError(
                f"incomplete, duplicate, or mixed customization in {path}"
            )
        return text
    if replacement_count:
        raise CustomizeError(f"malformed customization in {path}")
    if marker_count != 1:
        raise CustomizeError(
            f"expected exactly one cargo-dist marker in {path}, found {marker_count}"
        )
    if check:
        raise CustomizeError(f"missing customization in {path}")
    return text.replace(marker, replacement, 1)


def customize_shell(text: str, path: Path, check: bool = False) -> str:
    return apply_marker(
        text, SHELL_MARKER, SHELL_REPLACEMENT, SHELL_INJECTION, path, check
    )


def customize_powershell(text: str, path: Path, check: bool = False) -> str:
    text = apply_marker(
        text,
        POWERSHELL_RETURN_MARKER,
        POWERSHELL_RETURN_REPLACEMENT,
        '    "notice_dir" = $tmp\n',
        path,
        check,
    )
    return apply_marker(
        text,
        POWERSHELL_INSTALL_MARKER,
        POWERSHELL_INSTALL_REPLACEMENT,
        POWERSHELL_INSTALL_INJECTION,
        path,
        check,
    )


def customize_homebrew(text: str, path: Path, check: bool = False) -> str:
    return apply_marker(
        text,
        HOMEBREW_MARKER,
        HOMEBREW_INJECTION,
        HOMEBREW_INJECTION,
        path,
        check,
    )


def application_names(distrib: Path) -> list[str]:
    names = sorted(
        path.name[: -len("-installer.sh")]
        for path in distrib.glob("*-installer.sh")
        if path.is_file()
    )
    missing = sorted(set(REQUIRED_APPLICATIONS) - set(names))
    if missing:
        raise CustomizeError(
            f"missing required application installers in {distrib}: {missing}"
        )
    return names


def customize_all(distrib: Path = DISTRIB, check: bool = False) -> list[Path]:
    """Customize every generated installer, requiring all current applications."""
    changed: list[Path] = []
    for app in application_names(distrib):
        editors = (
            (distrib / f"{app}-installer.sh", customize_shell),
            (distrib / f"{app}-installer.ps1", customize_powershell),
            (distrib / f"{app}.rb", customize_homebrew),
        )
        for path, editor in editors:
            if not path.is_file():
                raise CustomizeError(f"missing generated installer: {path}")
            original = read_text_exact(path)
            updated = editor(original, path, check)
            if updated != original:
                if check:
                    raise CustomizeError(f"installer is not customized: {path}")
                write_text_exact(path, updated)
                changed.append(path)
    return changed


def source_prefix(archive: Path) -> str:
    """Require one safe source root, then use that exact root for verification."""
    try:
        return package_check.single_archive_root(archive)
    except package_check.PackageError as error:
        raise CustomizeError(str(error)) from error


def verify_npm_archive(archive: Path, root: Path) -> str:
    prefix = source_prefix(archive)
    if prefix != "package":
        raise CustomizeError(
            f"npm archive must have exactly the package root: {archive} ({prefix})"
        )
    return package_check.verify_archive(
        archive, root / "NOTICE", root / "LICENSE", "package"
    )


def verify_global_artifacts(
    distrib: Path = DISTRIB, root: Path = ROOT
) -> int:
    """Verify every enabled global package and all downloaded app archives."""
    expected_notice = root / "NOTICE"
    expected_license = root / "LICENSE"
    checked = 0
    for app in application_names(distrib):
        npm = distrib / f"{app}-npm-package.tar.gz"
        if not npm.is_file():
            raise CustomizeError(f"missing npm package: {npm}")
        verify_npm_archive(npm, root)
        checked += 1

    source = distrib / "source.tar.gz"
    if not source.is_file():
        raise CustomizeError(f"missing source archive: {source}")
    package_check.verify_archive(
        source, expected_notice, expected_license, source_prefix(source)
    )
    checked += 1

    for archive in sorted(distrib.iterdir()):
        if not archive.is_file():
            continue
        if archive.name.endswith(".tar.xz"):
            prefix = archive.name[: -len(".tar.xz")]
        elif archive.name.endswith(".zip"):
            if archive.name.startswith("Lumenark-") and archive.name.endswith(".app.zip"):
                prefix = "Lumenark.app/Contents/Resources"
            else:
                # cargo-dist Windows zip archives unpack at their root.
                prefix = ""
        else:
            continue
        package_check.verify_archive(archive, expected_notice, expected_license, prefix)
        checked += 1
    return checked


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--distrib", type=Path, default=DISTRIB)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--check", action="store_true", help="verify without writing files")
    args = parser.parse_args()
    try:
        changed = customize_all(args.distrib, args.check)
        checked = verify_global_artifacts(args.distrib, args.root)
        if args.check:
            print(f"verified customized installers and {checked} global archives")
        else:
            print(f"customized {len(changed)} installers; verified {checked} global archives")
        return 0
    except (OSError, CustomizeError, package_check.PackageError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
