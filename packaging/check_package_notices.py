"""Verify exact LICENSE and NOTICE bytes in a directory or release archive."""

from __future__ import annotations

import argparse
import hashlib
import stat
import sys
import tarfile
import zipfile
from pathlib import Path, PurePosixPath, PureWindowsPath

ROOT = Path(__file__).resolve().parents[1]


class PackageError(ValueError):
    """A package does not contain the required files at the exact location."""


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def prefix_parts(prefix: str | Path) -> tuple[str, ...]:
    """Return a canonical, relative POSIX prefix without repairing aliases."""
    text = str(prefix)
    if text == "":
        return ()
    pure = PurePosixPath(text)
    windows = PureWindowsPath(text)
    parts = text.split("/")
    if (
        "\\" in text
        or pure.is_absolute()
        or windows.is_absolute()
        or windows.drive
        or any(part in {"", ".", ".."} for part in parts)
    ):
        raise PackageError(f"package prefix must be canonical, relative, and contained: {prefix}")
    return tuple(parts)


def member_name(prefix: str | Path, filename: str) -> str:
    parts = prefix_parts(prefix)
    return "/".join((*parts, filename))


def expected_bytes(expected_notice: Path, expected_license: Path) -> tuple[bytes, bytes]:
    return expected_notice.read_bytes(), expected_license.read_bytes()


def verify_directory(
    root: Path,
    expected_notice: Path,
    expected_license: Path,
    prefix: str | Path = "",
) -> Path:
    """Verify only root/prefix/LICENSE and root/prefix/NOTICE."""
    if not root.is_dir():
        raise PackageError(f"package root is not a directory: {root}")
    parts = prefix_parts(prefix)
    resolved_root = root.resolve()
    directory = (root / Path(*parts)).resolve()
    try:
        directory.relative_to(resolved_root)
    except ValueError as error:
        raise PackageError(f"package prefix escapes its root: {prefix}") from error

    notice = directory / "NOTICE"
    license_path = directory / "LICENSE"
    for path in (notice, license_path):
        if path.is_symlink() or not path.is_file():
            raise PackageError(f"required regular file is missing: {path}")
    expected_notice_bytes, expected_license_bytes = expected_bytes(
        expected_notice, expected_license
    )
    if notice.read_bytes() != expected_notice_bytes:
        raise PackageError(f"NOTICE bytes differ: {notice}")
    if license_path.read_bytes() != expected_license_bytes:
        raise PackageError(f"LICENSE bytes differ: {license_path}")
    return notice


def _member_name(member) -> str:
    name = getattr(member, "name", None)
    return name if name is not None else member.filename


def _member_is_dir(member) -> bool:
    is_dir = getattr(member, "is_dir", None)
    return is_dir() if is_dir is not None else member.isdir()


def canonical_member_name(member, archive: Path) -> str:
    """Reject unsafe or aliased archive names instead of normalizing them."""
    raw = _member_name(member)
    if (
        not raw
        or "\\" in raw
        or raw.startswith("/")
        or PureWindowsPath(raw).drive
    ):
        raise PackageError(f"unsafe archive member path in {archive}: {raw!r}")
    is_dir = _member_is_dir(member)
    trailing = raw.endswith("/")
    if trailing and not is_dir:
        raise PackageError(f"file archive member has a directory path in {archive}: {raw!r}")
    parts = raw.split("/")
    if trailing:
        parts = parts[:-1]
    if not parts or any(part in {"", ".", ".."} for part in parts):
        raise PackageError(f"non-canonical archive member path in {archive}: {raw!r}")
    return "/".join(parts)


def canonical_members(members: list, archive: Path) -> dict[str, object]:
    canonical: dict[str, object] = {}
    for member in members:
        name = canonical_member_name(member, archive)
        if name in canonical:
            raise PackageError(f"duplicate or aliased archive member in {archive}: {name}")
        canonical[name] = member
    for name in canonical:
        parts = name.split("/")
        for index in range(1, len(parts)):
            parent = "/".join(parts[:index])
            parent_member = canonical.get(parent)
            if parent_member is not None and not _member_is_dir(parent_member):
                raise PackageError(
                    f"file/directory prefix collision in {archive}: {parent} and {name}"
                )
    return canonical


def _one_member(members: dict[str, object], name: str, archive: Path):
    member = members.get(name)
    if member is None:
        raise PackageError(f"expected exactly one {name!r} member in {archive}, found 0")
    return member


def verify_archive(
    archive: Path,
    expected_notice: Path,
    expected_license: Path,
    prefix: str | Path = "",
) -> str:
    """Verify exact members without extracting or recursively searching."""
    if not archive.is_file():
        raise PackageError(f"archive is not a file: {archive}")
    notice_name = member_name(prefix, "NOTICE")
    license_name = member_name(prefix, "LICENSE")
    expected_notice_bytes, expected_license_bytes = expected_bytes(
        expected_notice, expected_license
    )

    try:
        if zipfile.is_zipfile(archive):
            with zipfile.ZipFile(archive) as bundle:
                members = canonical_members(bundle.infolist(), archive)
                notice = _one_member(members, notice_name, archive)
                license_member = _one_member(members, license_name, archive)
                for member in (notice, license_member):
                    mode = member.external_attr >> 16
                    file_type = stat.S_IFMT(mode)
                    if member.is_dir() or file_type not in (0, stat.S_IFREG):
                        raise PackageError(
                            f"required archive member is not a regular file: {_member_name(member)}"
                        )
                if bundle.read(notice) != expected_notice_bytes:
                    raise PackageError(f"NOTICE bytes differ in {archive}!{notice_name}")
                if bundle.read(license_member) != expected_license_bytes:
                    raise PackageError(f"LICENSE bytes differ in {archive}!{license_name}")
        else:
            with tarfile.open(archive, mode="r:*") as bundle:
                members = canonical_members(bundle.getmembers(), archive)
                notice = _one_member(members, notice_name, archive)
                license_member = _one_member(members, license_name, archive)
                for member in (notice, license_member):
                    if not member.isfile():
                        raise PackageError(
                            f"required archive member is not a regular file: {_member_name(member)}"
                        )
                notice_file = bundle.extractfile(notice)
                license_file = bundle.extractfile(license_member)
                if notice_file is None or license_file is None:
                    raise PackageError(f"could not read required members in {archive}")
                if notice_file.read() != expected_notice_bytes:
                    raise PackageError(f"NOTICE bytes differ in {archive}!{notice_name}")
                if license_file.read() != expected_license_bytes:
                    raise PackageError(f"LICENSE bytes differ in {archive}!{license_name}")
    except PackageError:
        raise
    except (OSError, tarfile.TarError, zipfile.BadZipFile) as error:
        raise PackageError(f"could not inspect archive {archive}: {error}") from error
    return notice_name


def single_archive_root(archive: Path) -> str:
    """Return the only safe root in a tar/zip archive, or fail closed."""
    if not archive.is_file():
        raise PackageError(f"archive is not a file: {archive}")
    try:
        if zipfile.is_zipfile(archive):
            with zipfile.ZipFile(archive) as bundle:
                members = canonical_members(bundle.infolist(), archive)
        else:
            with tarfile.open(archive, mode="r:*") as bundle:
                members = canonical_members(bundle.getmembers(), archive)
    except PackageError:
        raise
    except (OSError, tarfile.TarError, zipfile.BadZipFile) as error:
        raise PackageError(f"could not inspect archive {archive}: {error}") from error
    roots = {name.split("/", 1)[0] for name in members}
    if len(roots) != 1:
        raise PackageError(f"expected one archive root in {archive}: {sorted(roots)}")
    root = next(iter(roots))
    if root in {"", "."}:
        raise PackageError(f"invalid archive root in {archive}: {root!r}")
    return root


def verify_package(
    package: Path,
    expected_notice: Path,
    expected_license: Path,
    prefix: str | Path = "",
) -> str:
    """Verify an extracted directory or an archive at one exact prefix."""
    if package.is_dir():
        return str(verify_directory(package, expected_notice, expected_license, prefix))
    return verify_archive(package, expected_notice, expected_license, prefix)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path, help="extracted package, prefix, or archive")
    parser.add_argument("--notice", type=Path, default=ROOT / "NOTICE")
    parser.add_argument("--license", type=Path, default=ROOT / "LICENSE")
    parser.add_argument(
        "--prefix",
        default="",
        help="exact relative directory/member prefix containing LICENSE and NOTICE",
    )
    parser.add_argument(
        "--single-root",
        action="store_true",
        help="require one safe archive root and verify the pair there",
    )
    args = parser.parse_args()
    try:
        if args.single_root and args.prefix:
            raise PackageError("--single-root and --prefix are mutually exclusive")
        prefix = single_archive_root(args.package) if args.single_root else args.prefix
        match = verify_package(args.package, args.notice, args.license, prefix)
        print(f"verified exact LICENSE and NOTICE: {match}")
        return 0
    except (OSError, PackageError) as error:
        print(f"error: {error}", file=sys.stderr)
        print(
            f"expected NOTICE {digest(args.notice)} and LICENSE {digest(args.license)}",
            file=sys.stderr,
        )
        return 1


if __name__ == "__main__":
    sys.exit(main())
