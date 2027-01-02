#!/usr/bin/env python3
"""Download public photos for the evaluation of faces in similar photos (about 3 GB).

    python3 fetch.py FOLDER

The photos are only used for measuring. They are not part of the repository or the app.

- FOLDER/photos: the photos of eyes.tsv, from Open Images (CC BY 2.0).
  https://storage.googleapis.com/openimages/web/index.html
- FOLDER/bursts/NAME: three RAW files of each burst that shows people, from the HDR+ dataset
  (CC BY-SA 4.0). https://hdrplusdata.org

Files that exist already are not downloaded again, so the script can be started again.
"""

import concurrent.futures
import importlib.util
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
BURSTS = """
0006_20160727_185921_651 0039_20141007_135645_851 0039_20141009_180342_102 0543_20150918_175650_498
33TJ_20150612_205903_877 33TJ_20150613_161602_882 33TJ_20150722_171315_319 33TJ_20150729_181237_134
33TJ_20150731_214303_007 4WBR_20150516_112748_501 5066_20160504_181920_148 5066_20160504_184741_899
5a9e_20141007_135000_213 5a9e_20141007_173602_240 6FHF_20150307_215759_906 6G7M_20150307_163718_374
6G7M_20150307_164205_458 6G7M_20150321_145055_658 6G7M_20150325_113420_008 6G7M_20150415_183910_626
6G7M_20150415_185322_439
"""


def similar_photos():
    """The script for similar photos knows how to download from both places."""
    path = HERE.parents[2] / "lumenark-image/examples/similar_photos/fetch.py"
    spec = importlib.util.spec_from_file_location("similar_photos_fetch", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main():
    folder = pathlib.Path(sys.argv[1])
    other = similar_photos()
    lines = (HERE / "eyes.tsv").read_text().splitlines()[1:]
    files = []
    for name in sorted({line.split("\t")[1] for line in lines}):
        files.append((f"{other.PHOTOS}{name}.jpg", pathlib.Path("photos", f"{name}.jpg")))
    for burst in BURSTS.split():
        found = other.objects(f"{other.SET}/bursts/{burst}/")["items"]
        frames = sorted(item["name"] for item in found if item["name"].endswith(".dng"))
        for frame in {frames[0], frames[len(frames) // 2], frames[-1]}:
            path = pathlib.Path("bursts", burst, pathlib.Path(frame).name)
            files.append((f"{other.BURSTS}{other.BUCKET}/{frame}", path))
    with concurrent.futures.ThreadPoolExecutor(16) as pool:
        list(pool.map(lambda file: other.download(file[0], folder / file[1]), files))
    print(f"{len(files)} files")


if __name__ == "__main__":
    main()
