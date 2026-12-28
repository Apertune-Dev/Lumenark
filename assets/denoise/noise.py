"""Give clean photos the noise of a camera, by developing RAW files that never existed with the app itself.

The interpolation of a RAW photo turns the independent noise of the pixels into spots and lines. No formula describes
them well, so `linear_pixels`, an example of `lumenark-image`, does it exactly as for real photos.
"""

import struct
import subprocess
from pathlib import Path

import numpy as np

# How cameras see XYZ, in parts of 10,000: Canon 5D Mark II, 6D, Nikon D3S, D810, Sony A7, and Olympus E-M1.
CAMERAS = [
    [4716, 603, -830, -7798, 15474, 2480, -1496, 1937, 6651],
    [7034, -804, -1014, -4420, 12564, 2058, -851, 1994, 5758],
    [8828, -2406, -694, -4874, 12603, 2541, -660, 1509, 7587],
    [9369, -3195, -791, -4488, 12430, 2301, -893, 1796, 6872],
    [5271, -712, -347, -6153, 13653, 2763, -1601, 2366, 7242],
    [7687, -1984, -606, -4327, 11928, 2721, -1381, 2339, 6452],
]
SRGB_TO_XYZ = np.array(
    [[0.4124564, 0.3575761, 0.1804375], [0.2126729, 0.7151522, 0.0721750], [0.0193339, 0.1191920, 0.9503041]]
)
BLACK, WHITE = 4096, 65535


def to_light(values):
    values = np.asarray(values, np.float32)
    size = np.abs(values)
    light = np.where(size <= 0.04045, size / 12.92, ((size + 0.055) / 1.055) ** 2.4)
    return np.sign(values) * light


def to_values(light):
    """The curve of sRGB. Light below black is mirrored."""
    size = np.abs(light)
    values = np.where(size <= 0.0031308, size * 12.92, 1.055 * np.maximum(size, 1e-9) ** (1 / 2.4) - 0.055)
    return np.sign(light) * values


def dng(mosaic, camera, neutral):
    """A RAW file with these values of a sensor, in the order red, green, green, blue."""
    height, width = mosaic.shape
    pixels = mosaic.astype("<u2").tobytes()

    def numbers(*values):
        return struct.pack(f"<{len(values)}I", *values)

    entries = [
        (254, 4, 1, numbers(0)),
        (256, 4, 1, numbers(width)),
        (257, 4, 1, numbers(height)),
        (258, 3, 1, numbers(16)),
        (259, 3, 1, numbers(1)),
        (262, 3, 1, numbers(32803)),
        (271, 2, 5, b"Test\0"),
        (272, 2, 5, b"Test\0"),
        (273, 4, 1, None),
        (274, 3, 1, numbers(1)),
        (277, 3, 1, numbers(1)),
        (278, 4, 1, numbers(height)),
        (279, 4, 1, numbers(len(pixels))),
        (33421, 3, 2, bytes([2, 0, 2, 0])),
        (33422, 1, 4, bytes([0, 1, 1, 2])),
        (50706, 1, 4, bytes([1, 4, 0, 0])),
        (50708, 2, 5, b"Test\0"),
        (50714, 4, 1, numbers(BLACK)),
        (50717, 4, 1, numbers(WHITE)),
        (50721, 10, 9, struct.pack("<18i", *[part for value in camera for part in (value, 10000)])),
        (50728, 5, 3, numbers(*[part for value in neutral for part in (round(value * 1e6), 1000000)])),
        (50778, 3, 1, numbers(21)),
    ]
    start = 8 + 2 + len(entries) * 12 + 4
    size = sum(len(entry[3]) for entry in entries if entry[3] and len(entry[3]) > 4)
    header, data = b"II\x2a\0\x08\0\0\0" + struct.pack("<H", len(entries)), b""
    for tag, kind, count, value in entries:
        value = numbers(start + size) if value is None else value
        header += struct.pack("<HHI", tag, kind, count)
        if len(value) <= 4:
            header += value.ljust(4, b"\0")
        else:
            header += numbers(start + len(data))
            data += value
    return header + bytes(4) + data + pixels


def develop(light, strengths, rng, tool, folder, name="noise"):
    """Photos with linear light (count, side, side, 3), as the app shows them with the noise of a camera.

    `strengths` has two numbers for each photo: how much noise the light has, and how much the camera adds.
    """
    count, side = light.shape[:2]
    columns = int(np.ceil(np.sqrt(count)))
    rows = int(np.ceil(count / columns))
    camera = CAMERAS[rng.integers(len(CAMERAS))]
    to_camera = np.array(camera).reshape(3, 3) / 10000 @ SRGB_TO_XYZ
    # White light is equally strong in all channels after the white balance.
    to_camera /= to_camera.sum(1, keepdims=True)
    neutral = np.array([rng.uniform(0.35, 0.75), 1.0, rng.uniform(0.35, 0.85)])
    seen = np.clip(light @ (to_camera * neutral[:, None]).T.astype(np.float32), 0, None)
    mosaic = seen[:, :, :, 1].copy()
    mosaic[:, 0::2, 0::2] = seen[:, 0::2, 0::2, 0]
    mosaic[:, 1::2, 1::2] = seen[:, 1::2, 1::2, 2]
    of_light, of_camera = strengths[:, 0, None, None], strengths[:, 1, None, None]
    # Few photons do not follow a bell curve.
    noisy = rng.poisson(mosaic / np.maximum(of_light, 1e-7)).astype(np.float32) * np.maximum(of_light, 1e-7)
    noisy += rng.standard_normal(mosaic.shape, np.float32) * of_camera
    sheet = np.full((rows * side, columns * side), BLACK, np.uint16)
    levels = np.clip(noisy * (WHITE - BLACK) + BLACK, 0, WHITE).round().astype(np.uint16)
    for number, values in enumerate(levels):
        y, x = number // columns * side, number % columns * side
        sheet[y : y + side, x : x + side] = values
    source, result = Path(folder) / f"{name}.dng", Path(folder) / f"{name}.bin"
    source.write_bytes(dng(sheet, camera, neutral))
    subprocess.run([tool, source, result], check=True)
    width, height = np.fromfile(result, "<u4", 2)
    assert (height, width) == sheet.shape
    pixels = np.fromfile(result, "<f2", offset=8).reshape(height, width, 4)[:, :, :3]
    shown = np.empty((count, side, side, 3), np.float32)
    for number in range(count):
        y, x = number // columns * side, number % columns * side
        shown[number] = pixels[y : y + side, x : x + side]
    return shown
