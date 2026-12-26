#!/usr/bin/env python3
"""Download public photos for the evaluation of perceptual hashes.

    python3 fetch.py FOLDER [--photos 4000] [--bursts 100]

The photos are only used for measuring. They are not part of the repository or the app.

- FOLDER/photos: different photos, from the validation set of Open Images. The photos have the
  license CC BY 2.0. https://storage.googleapis.com/openimages/web/index.html
- FOLDER/bursts/NAME: two RAW files of a burst, and the finished JPEG of the phone, from the
  HDR+ dataset (CC BY-SA 4.0). https://hdrplusdata.org

Files that exist already are not downloaded again, so the script can be started again.
"""

import argparse
import concurrent.futures
import json
import pathlib
import shutil
import sys
import urllib.parse
import urllib.request
import xml.etree.ElementTree

PHOTOS = "https://open-images-dataset.s3.amazonaws.com/"
BURSTS = "https://storage.googleapis.com/"
BUCKET = "hdrplusdata"
SET = "20171106_subset"


def read(url):
    with urllib.request.urlopen(url, timeout=60) as response:
        return response.read()


def photos(count):
    """The first photos in the order of their names, which are random."""
    names, last = [], ""
    while len(names) < count:
        query = urllib.parse.urlencode(
            {"list-type": 2, "prefix": "validation/", "start-after": last or "validation/"}
        )
        root = xml.etree.ElementTree.fromstring(read(f"{PHOTOS}?{query}"))
        found = [item.text for item in root.iter() if item.tag.endswith("}Key")]
        if not found:
            break
        names += found
        last = found[-1]
    for name in names[:count]:
        yield PHOTOS + name, pathlib.Path("photos", pathlib.Path(name).name)


def objects(prefix, **options):
    query = urllib.parse.urlencode({"prefix": prefix, "maxResults": 1000, **options})
    return json.loads(read(f"{BURSTS}storage/v1/b/{BUCKET}/o?{query}"))


def bursts(count):
    """The first and the last RAW file of each burst, which are up to a second apart."""
    prefixes = objects(f"{SET}/bursts/", delimiter="/")["prefixes"][:count]

    def files(prefix):
        name = prefix.rstrip("/").rsplit("/", 1)[1]
        items = [item["name"] for item in objects(prefix)["items"]]
        frames = sorted(item for item in items if item.endswith(".dng"))
        folder = pathlib.Path("bursts", name)
        for item in {frames[0], frames[-1]}:
            yield f"{BURSTS}{BUCKET}/{item}", folder / pathlib.Path(item).name
        yield f"{BURSTS}{BUCKET}/{SET}/results_20171023/{name}/final.jpg", folder / "final.jpg"

    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        for found in pool.map(lambda prefix: list(files(prefix)), prefixes):
            yield from found


def download(url, path):
    if path.exists():
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    part = path.with_name(path.name + ".part")
    for attempt in range(3):
        try:
            with urllib.request.urlopen(url, timeout=60) as response, part.open("wb") as file:
                shutil.copyfileobj(response, file)
            part.replace(path)
            return
        except OSError:
            if attempt == 2:
                raise


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("folder", type=pathlib.Path)
    parser.add_argument("--photos", type=int, default=4000)
    parser.add_argument("--bursts", type=int, default=100)
    options = parser.parse_args()

    files = [*photos(options.photos), *bursts(options.bursts)]
    failed = 0
    with concurrent.futures.ThreadPoolExecutor(16) as pool:
        tasks = {pool.submit(download, url, options.folder / path): url for url, path in files}
        for task in concurrent.futures.as_completed(tasks):
            if task.exception():
                failed += 1
                print(f"{tasks[task]}: {task.exception()}", file=sys.stderr)
    print(f"{len(files) - failed} files, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
