#!/usr/bin/env python3
"""Download the public RAW photos for the check of many cameras.

    python3 fetch.py FOLDER

The photos are from RawDB, https://rawdb.dnglab.org, and only those that are in the public domain there (CC0). They are
only used for testing, and are not part of the repository or the app.

photos.sha256 lists them, in the format of sha256sum and with the paths of RawDB: maker, model, kind, and file. RawDB
allows about 20 downloads in ten minutes, so this takes about an hour. Files that exist already and are complete are not
downloaded again, so the script can be started again.
"""

import argparse
import hashlib
import pathlib
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

ARCHIVE = "https://rawdb.dnglab.org/api/download/"
LIST = pathlib.Path(__file__).with_name("photos.sha256")
AGENT = "lumenark-camera-check/1.0"
# Seconds to wait if the archive does not say how long
PAUSE = 60
TRIES = 20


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
    # Windows does not allow these in names.
    target = folder / re.sub(r'[<>:"|?*]', "_", str(path))
    if target.exists() and checksum_of(target) == checksum:
        return
    target.parent.mkdir(parents=True, exist_ok=True)
    part = target.with_name(target.name + ".part")
    url = archive + urllib.parse.quote(str(path))
    request = urllib.request.Request(url, headers={"User-Agent": AGENT})
    for attempt in range(1, TRIES + 1):
        try:
            with urllib.request.urlopen(request, timeout=60) as response, part.open("wb") as file:
                while block := response.read(1 << 20):
                    file.write(block)
                # A connection that is lost looks like the end of the file.
                if file.tell() != int(response.headers.get("Content-Length", file.tell())):
                    raise OSError("the connection was lost")
            break
        except urllib.error.HTTPError as error:
            # Too many downloads, which ends by waiting. Anything else does not.
            if error.code != 429 or attempt == TRIES:
                raise
            pause = error.headers.get("Retry-After", "")
            time.sleep(int(pause) + 1 if pause.isdecimal() else PAUSE)
        except OSError:
            if attempt >= 3:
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

    try:
        files = list(photos(options.list.read_text(encoding="utf-8")))
    except (OSError, ValueError) as error:
        parser.error(str(error))
    failed = 0
    for number, (checksum, path) in enumerate(files, 1):
        try:
            download(options.archive, options.folder, checksum, path)
            print(f"{number} of {len(files)}: {path}", flush=True)
        except (OSError, ValueError) as error:
            failed += 1
            print(f"{path}: {error}", file=sys.stderr, flush=True)
    print(f"{len(files) - failed} photos, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
