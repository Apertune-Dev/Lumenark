#!/usr/bin/env python3
"""Download freely licensed photos of Open Images, and store parts of them without their noise.

    pip install numpy pillow
    python3 assets/denoise/prepare.py train 4000 <folder for the result>
    python3 assets/denoise/prepare.py validation 100 <folder for the result>

All photos are listed with the license CC BY 2.0. Others are never downloaded. The photos are 1024 pixels
wide. Half of that has hardly any noise and traces of JPEG left.
"""

import csv
import io
import random
import sys
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image

SIDE = 352
LISTS = {
    "train": "https://storage.googleapis.com/openimages/2018_04/train/train-images-boxable-with-rotation.csv",
    "validation": "https://storage.googleapis.com/openimages/2018_04/validation/validation-images-with-rotation.csv",
}
PHOTOS = "https://s3.amazonaws.com/open-images-dataset"
LICENSE = "https://creativecommons.org/licenses/by/2.0/"
# How much of a list is read. The first photos of the list are in no special order.
LIST_BYTES = 40_000_000
# Small files were made smaller or compressed a lot before.
LEAST_BYTES = 1_500_000


def download(url, headers=None):
    for attempt in range(4):
        try:
            request = urllib.request.Request(url, headers=headers or {})
            with urllib.request.urlopen(request, timeout=30) as answer:
                return answer.read()
        except OSError:
            time.sleep(2**attempt)
    return None


def choose(group, most):
    text = download(LISTS[group], {"Range": f"bytes=0-{LIST_BYTES}"}).decode("utf-8", "ignore")
    lines = text.splitlines()
    rows = csv.DictReader(lines if len(text) < LIST_BYTES else lines[:-1])
    numbers = [
        row["ImageID"]
        for row in rows
        if row["License"] == LICENSE and int(row["OriginalSize"] or 0) >= LEAST_BYTES
    ]
    random.seed(1)
    random.shuffle(numbers)
    return numbers[: most * 2]


def part(group, number):
    """A square of the photo with half its size, or nothing if it has no details."""
    data = download(f"{PHOTOS}/{group}/{number}.jpg")
    try:
        photo = Image.open(io.BytesIO(data)).convert("RGB")
    except (OSError, TypeError):
        return None
    width, height = photo.width // 2, photo.height // 2
    if min(width, height) < SIDE:
        return None
    # Averages are correct only in linear light.
    light = (np.asarray(photo, np.float32) / 255) ** 2.2
    light = light[: height * 2, : width * 2].reshape(height, 2, width, 2, 3).mean((1, 3))
    rng = random.Random(number)
    x, y = rng.randint(0, width - SIDE), rng.randint(0, height - SIDE)
    values = light[y : y + SIDE, x : x + SIDE] ** (1 / 2.2)
    if np.abs(np.diff(values, axis=0)).mean() < 0.006:
        return None
    return (values * 255).round().astype(np.uint8)


def main():
    group, most, folder = sys.argv[1], int(sys.argv[2]), Path(sys.argv[3])
    folder.mkdir(parents=True, exist_ok=True)
    result = np.lib.format.open_memmap(
        folder / f"{group}.npy", "w+", np.uint8, (most, SIDE, SIDE, 3)
    )
    used = []
    with ThreadPoolExecutor(24) as pool:
        numbers = choose(group, most)
        for start in range(0, len(numbers), 240):
            names = numbers[start : start + 240]
            for name, values in zip(names, pool.map(lambda name: part(group, name), names)):
                if values is not None and len(used) < most:
                    result[len(used)] = values
                    used.append(name)
            print(len(used), flush=True)
            if len(used) == most:
                break
    result.flush()
    (folder / f"{group}.txt").write_text("\n".join(used) + "\n")


main()
