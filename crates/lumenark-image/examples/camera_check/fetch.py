#!/usr/bin/env python3
"""Download the public RAW photos for the check of many cameras.

    python3 fetch.py FOLDER

The photos are from https://raw.pixls.us, from the set that only has photos in the public domain (CC0). They are only
used for testing, and are not part of the repository or the app.

photos.sha256 lists them, in the format of sha256sum and with the paths of the archive. Files that exist already and
are complete are not downloaded again, so the script can be started again.
"""

import argparse
import concurrent.futures
import hashlib
import pathlib
import sys
import urllib.parse
import urllib.request

ARCHIVE = "https://raw.pixls.us/data-unique/"
LIST = pathlib.Path(__file__).with_name("photos.sha256")
# The archive is run by volunteers.
AT_ONCE = 3


def photos(text):
    """The checksum and the path of each photo."""
    for line in text.splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        checksum, path = line.split(maxsplit=1)
        path = pathlib.PurePosixPath(path.removeprefix("*"))
        if path.is_absolute() or ".." in path.parts:
            raise ValueError(f"{path} is outside of the folder")
        yield checksum, path


def checksum_of(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def download(archive, folder, checksum, path):
    target = folder / path
    if target.exists() and checksum_of(target) == checksum:
        return
    target.parent.mkdir(parents=True, exist_ok=True)
    part = target.with_name(target.name + ".part")
    url = archive + urllib.parse.quote(str(path))
    for attempt in range(3):
        try:
            with urllib.request.urlopen(url, timeout=60) as response, part.open("wb") as file:
                while block := response.read(1 << 20):
                    file.write(block)
            break
        except OSError:
            if attempt == 2:
                raise
    if checksum_of(part) != checksum:
        part.unlink()
        raise ValueError("the file is not the one in the list")
    part.replace(target)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("folder", type=pathlib.Path)
    parser.add_argument("--archive", default=ARCHIVE, help="another copy of the archive")
    parser.add_argument("--list", type=pathlib.Path, default=LIST)
    options = parser.parse_args()

    files = list(photos(options.list.read_text(encoding="utf-8")))
    failed = 0
    with concurrent.futures.ThreadPoolExecutor(AT_ONCE) as pool:
        tasks = {
            pool.submit(download, options.archive, options.folder, checksum, path): path
            for checksum, path in files
        }
        for task in concurrent.futures.as_completed(tasks):
            if task.exception():
                failed += 1
                print(f"{tasks[task]}: {task.exception()}", file=sys.stderr)
    print(f"{len(files) - failed} photos, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
