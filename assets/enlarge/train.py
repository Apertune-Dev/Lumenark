#!/usr/bin/env python3
"""Train the network that enlarges photos, with the files of `../denoise/prepare.py`, and write it as ONNX.

    pip install numpy pillow torch onnx
    python3 assets/enlarge/train.py <folder of prepare.py> 90 assets/enlarge/enlarge.onnx

The number is how many minutes the training takes. It was made for a computer without a graphics card.
"""

import copy
import io
import queue
import sys
import threading
import time
from pathlib import Path

import numpy as np
import torch
import torch.nn.functional as F
from PIL import Image
from torch import nn

# Sizes of the small photos. The large ones have twice of that.
SIDE = 48
BATCH = 32
CHANNELS = 48
BLOCKS = 10
# How far the network and the interpolation look. The edge of a photo is not judged.
EDGE = 4


class Block(nn.Module):
    def __init__(self, size):
        super().__init__()
        self.first = nn.Conv2d(size, size, 3, padding=1)
        self.second = nn.Conv2d(size, size, 3, padding=1)

    def forward(self, x):
        return x + self.second(F.relu(self.first(x)))


class Enlarge(nn.Module):
    """Returns what to add to a photo that was enlarged with the usual interpolation."""

    def __init__(self):
        super().__init__()
        self.start = nn.Conv2d(3, CHANNELS, 3, padding=1)
        self.blocks = nn.Sequential(*[Block(CHANNELS) for _ in range(BLOCKS)])
        self.end = nn.Conv2d(CHANNELS, 12, 3, padding=1)
        # It starts with changing nothing.
        nn.init.zeros_(self.end.weight)
        nn.init.zeros_(self.end.bias)

    def forward(self, x):
        start = self.start(x)
        return F.pixel_shuffle(self.end(start + self.blocks(start)), 2)


def interpolated(small):
    """Twice the size with cubic curves (Catmull-Rom), exactly as `enlarge.rs` in the app does it."""
    # The new pixels are a quarter of a pixel left and right of the old ones.
    weights = [
        [-0.0703125, 0.8671875, 0.2265625, -0.0234375],
        [-0.0234375, 0.2265625, 0.8671875, -0.0703125],
    ]
    for axis in (2, 3):
        padded = F.pad(small, (0, 0, 2, 2) if axis == 2 else (2, 2, 0, 0), mode="replicate")
        size = small.shape[axis]
        # The left one is between the pixel before and this one, the right one between this and the next.
        left = sum(w * padded.narrow(axis, place, size) for place, w in enumerate(weights[1]))
        right = sum(w * padded.narrow(axis, place + 1, size) for place, w in enumerate(weights[0]))
        small = torch.stack([left, right], axis + 1).flatten(axis, axis + 1)
    return small


def to_light(values):
    return torch.where(values <= 0.04045, values / 12.92, ((values.clamp(min=0) + 0.055) / 1.055) ** 2.4)


def to_values(light):
    return torch.where(
        light <= 0.0031308, light * 12.92, 1.055 * light.clamp(min=1e-9) ** (1 / 2.4) - 0.055
    )


def blurred(light, sigma):
    if sigma < 0.2:
        return light
    places = torch.arange(-5, 6, dtype=torch.float32)
    weights = torch.exp(-(places**2) / (2 * sigma**2))
    weights = (weights / weights.sum()).expand(3, 1, 11)
    light = F.conv2d(F.pad(light, (5, 5, 0, 0), mode="reflect"), weights[:, :, None, :], groups=3)
    return F.conv2d(F.pad(light, (0, 0, 5, 5), mode="reflect"), weights[:, :, :, None], groups=3)


def as_jpeg(values, quality):
    data = io.BytesIO()
    pixels = (values.permute(1, 2, 0).numpy().clip(0, 1) * 255).round().astype(np.uint8)
    Image.fromarray(pixels).save(data, "JPEG", quality=quality, subsampling=0 if quality > 88 else 2)
    return torch.from_numpy(np.asarray(Image.open(data), np.float32) / 255).permute(2, 0, 1)


def pairs(large, rng, is_clean=False):
    """What a camera with half as many pixels would see of photos (count, 3, side, side)."""
    light = to_light(large)
    # Lenses and the interpolation of a sensor make photos softer. Photos that were made smaller are sharp.
    sigma = rng.uniform(0, 1.4) if rng.random() < 0.8 else 0
    small = to_values(F.avg_pool2d(blurred(light, sigma), 2))
    if is_clean:
        return small
    for number in range(len(small)):
        kind = rng.random()
        if kind < 0.35:
            # What stays after removing noise, or was added as film grain, must not become worms.
            amount = np.exp(rng.uniform(np.log(0.002), np.log(0.02)))
            grey = torch.from_numpy(rng.standard_normal((1, *small.shape[2:]), np.float32))
            color = torch.from_numpy(rng.standard_normal(small.shape[1:], np.float32))
            share = rng.uniform(0.4, 1)
            small[number] += (grey * share + color * (1 - share)) * float(amount)
        elif kind < 0.6:
            small[number] = as_jpeg(small[number], int(rng.integers(78, 98)))
    return small


def prepare(data, ready, number):
    rng = np.random.default_rng([number, 11])
    side = SIDE * 2
    while True:
        parts = []
        for index in rng.integers(0, len(data), BATCH):
            y, x = rng.integers(0, data.shape[1] - side, 2)
            part = np.rot90(data[index, y : y + side, x : x + side], rng.integers(4))
            parts.append(part[::-1] if rng.random() < 0.5 else part)
        large = torch.from_numpy(np.stack(parts).astype(np.float32) / 255).permute(0, 3, 1, 2)
        # Also darker and brighter photos, with highlights that are cut off.
        if rng.random() < 0.4:
            large = to_values((to_light(large) * float(2 ** rng.uniform(-3, 0.6))).clamp(max=1))
        ready.put((pairs(large, rng).contiguous(), large.contiguous()))


def quality(result, large):
    """Signal to noise in decibels."""
    cut = slice(2 * EDGE, -2 * EDGE)
    wrong = ((result.clamp(0, 1) - large)[:, :, cut, cut] ** 2).mean((1, 2, 3))
    return float((-10 * torch.log10(wrong + 1e-8)).mean())


def report(net, checked):
    texts = []
    for name, small, large in checked:
        with torch.no_grad(), torch.autocast("cpu", torch.bfloat16):
            change = torch.cat([net(part).float() for part in small.split(8)])
        base = interpolated(small)
        texts.append(f"{name} {quality(base, large):.2f} -> {quality(base + change, large):.2f}")
    return ", ".join(texts)


def checks(folder):
    data = np.load(folder / "validation.npy")[:64, :256, :256]
    large = torch.from_numpy(data.astype(np.float32) / 255).permute(0, 3, 1, 2)
    light = to_light(large)
    return [
        (name, to_values(F.avg_pool2d(blurred(light, sigma), 2)), large)
        for name, sigma in [("sharp", 0), ("camera", 0.8), ("soft", 1.3)]
    ]


def train(folder, minutes):
    torch.manual_seed(1)
    # Reading parts from the disk would take longer than the training.
    data = np.load(folder / "train.npy")
    # Fewer photos than planned leave black ones at the end.
    data = data[: 1 + max(row for row in range(len(data)) if data[row].any())]
    print(f"{len(data)} photos", flush=True)
    checked = checks(folder)
    net = Enlarge().to(memory_format=torch.channels_last)
    # The average of the last steps is better than each of them.
    average = copy.deepcopy(net)
    optimizer = torch.optim.AdamW(net.parameters(), 1e-3, betas=(0.9, 0.98), weight_decay=1e-4)
    ready = queue.Queue(8)
    threading.Thread(target=prepare, args=(data, ready, 0), daemon=True).start()
    started, step, total, told = time.time(), 0, 0.0, 0
    while (done := (time.time() - started) / (minutes * 60)) < 1:
        small, large = ready.get()
        rate = 1.2e-3 * min(1, (step + 1) / 200) * (0.5 + 0.5 * np.cos(np.pi * done)) + 1e-6
        for group in optimizer.param_groups:
            group["lr"] = rate
        with torch.autocast("cpu", torch.bfloat16):
            change = net(small.contiguous(memory_format=torch.channels_last))
        wrong = interpolated(small) + change.float() - large
        cut = slice(2 * EDGE, -2 * EDGE)
        loss = torch.sqrt(wrong[:, :, cut, cut] ** 2 + 1e-6).mean()
        optimizer.zero_grad()
        loss.backward()
        nn.utils.clip_grad_norm_(net.parameters(), 0.5)
        optimizer.step()
        step += 1
        total += float(loss.detach())
        keep = min(0.998, (1 + step) / (10 + step))
        with torch.no_grad():
            for old, new in zip(average.parameters(), net.parameters()):
                old.mul_(keep).add_(new, alpha=1 - keep)
        if time.time() - started > (told + 1) * 60 * min(5, minutes / 4):
            told += 1
            torch.save(average.state_dict(), folder / "enlarge.pt")
            spent = time.time() - started
            print(f"{spent:.0f} s, {step}: loss {total / step:.4f}, {report(average, checked)}", flush=True)
    print(f"{step} steps, {report(average, checked)}", flush=True)
    torch.save(average.state_dict(), folder / "enlarge.pt")
    return average


def write(net, path):
    """Write the network with half precision, for photos of any size."""
    import onnx
    from onnx import TensorProto, helper, numpy_helper

    nodes, values = [], []

    def add(kind, inputs, **settings):
        name = f"n{len(nodes)}"
        nodes.append(helper.make_node(kind, inputs, [name], **settings))
        return name

    def weight(tensor):
        name = f"w{len(values)}"
        values.append(numpy_helper.from_array(tensor.detach().numpy().astype(np.float16), name))
        return add("Cast", [name], to=TensorProto.FLOAT)

    def conv(layer, x):
        inputs = [x, weight(layer.weight), weight(layer.bias)]
        return add("Conv", inputs, kernel_shape=[3, 3], strides=[1, 1], pads=[1] * 4)

    start = x = conv(net.start, "photo")
    for block in net.blocks:
        x = add("Add", [x, conv(block.second, add("Relu", [conv(block.first, x)]))])
    x = conv(net.end, add("Add", [start, x]))
    nodes.append(helper.make_node("DepthToSpace", [x], ["change"], blocksize=2, mode="CRD"))
    graph = helper.make_graph(
        nodes,
        "enlarge",
        [helper.make_tensor_value_info("photo", TensorProto.FLOAT, [1, 3, "height", "width"])],
        [helper.make_tensor_value_info("change", TensorProto.FLOAT, [1, 3, "large_height", "large_width"])],
        values,
    )
    model = helper.make_model(graph, opset_imports=[helper.make_opsetid("", 13)])
    model.ir_version = 8
    onnx.checker.check_model(model)
    onnx.save(model, path)


if __name__ == "__main__":
    write(train(Path(sys.argv[1]), float(sys.argv[2])), sys.argv[3])
