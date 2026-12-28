#!/usr/bin/env python3
"""Train the network that removes noise, with the files of `prepare.py`, and write it as ONNX.

    pip install numpy torch onnx
    cargo build --release -p lumenark-image --example linear_pixels
    python3 assets/denoise/train.py <folder of prepare.py> target/release/examples/linear_pixels 90 assets/denoise/denoise.onnx

The number is how many minutes the training takes. It was made for a computer without a graphics card.
"""

import copy
import queue
import sys
import tempfile
import threading
import time
from pathlib import Path

import numpy as np
import torch
import torch.nn.functional as F
from torch import nn

import noise

SIDE = 128
BATCH = 16
# Photos that are developed together. More of them need more memory.
SHEET = 160
# Darker and brighter values are cut off for the network, but not in the photo.
LOWEST, HIGHEST = -0.5, 1.0


class Block(nn.Module):
    def __init__(self, size):
        super().__init__()
        self.first = nn.Conv2d(size, size, 3, padding=1)
        self.second = nn.Conv2d(size, size, 3, padding=1)

    def forward(self, x):
        return x + self.second(F.relu(self.first(x)))


def blocks(size, count):
    return nn.Sequential(*[Block(size) for _ in range(count)])


class Up(nn.Module):
    """Twice as many pixels in both directions."""

    def __init__(self, before, after):
        super().__init__()
        self.spread = nn.Conv2d(before, after * 4, 1)

    def forward(self, x):
        return F.pixel_shuffle(self.spread(x), 2)


class Denoise(nn.Module):
    """Looks at the photo with 1/2, 1/4, and 1/8 of its size, and returns what to add to it."""

    def __init__(self, sizes=(32, 64, 96)):
        super().__init__()
        a, b, c = sizes
        self.start = nn.Conv2d(3, a, 4, 2, 1)
        self.a = blocks(a, 2)
        self.to_b = nn.Conv2d(a, b, 2, 2)
        self.b = blocks(b, 2)
        self.to_c = nn.Conv2d(b, c, 2, 2)
        self.c = blocks(c, 4)
        self.from_c = Up(c, b)
        self.b_again = blocks(b, 2)
        self.from_b = Up(b, a)
        self.a_again = blocks(a, 2)
        self.end = Up(a, 3)
        # It starts with changing nothing.
        nn.init.zeros_(self.end.spread.weight)
        nn.init.zeros_(self.end.spread.bias)

    def forward(self, x):
        a = self.a(self.start(x))
        b = self.b(self.to_b(a))
        c = self.c(self.to_c(b))
        b = self.b_again(b + self.from_c(c))
        a = self.a_again(a + self.from_b(b))
        return self.end(a)


def blurred(light, rng):
    """Lenses are never as sharp as a photo that was made smaller."""
    result = light.copy()
    for number, sigma in enumerate(rng.uniform(0, 0.9, len(light))):
        if sigma > 0.25:
            places = np.arange(-3, 4)
            weights = np.exp(-(places**2) / (2 * sigma**2)).astype(np.float32)
            weights /= weights.sum()
            for axis in (0, 1):
                result[number] = sum(
                    weight * np.roll(result[number], place, axis) for place, weight in zip(places, weights)
                )
    return result


def strengths(count, rng):
    """From ISO 100 to more than 100,000, and some photos without noise."""
    of_light = np.exp(rng.uniform(np.log(3e-5), np.log(2.5e-2), count))
    of_camera = of_light**0.75 * np.exp(rng.uniform(np.log(0.05), np.log(0.7), count))
    result = np.stack([of_light, of_camera], 1).astype(np.float32)
    result[rng.random(count) < 0.05] = 0
    return result


def finished(values, rng):
    """Noise as in finished pictures, such as JPEG files, where cameras already smoothed it."""
    count, side = values.shape[:2]
    spread = torch.from_numpy(rng.standard_normal((count, 3, side, side), np.float32))
    for number, size in enumerate(rng.integers(0, 3, count)):
        if size:
            spread[number] = F.avg_pool2d(spread[number], 2 * size + 1, 1, size) * (2 * size + 1) * 0.8
    grey = spread.mean(1, keepdim=True) * 3**0.5
    share = torch.from_numpy(rng.uniform(0, 1, (count, 1, 1, 1)).astype(np.float32))
    amount = np.exp(rng.uniform(np.log(0.004), np.log(0.09), (count, 1, 1, 1))).astype(np.float32)
    spread = (grey * share + spread * (1 - share)).numpy().transpose(0, 2, 3, 1) * amount
    # The noise is weaker in bright places.
    return np.clip(values + spread * (1.3 - values.mean(3, keepdims=True)), 0, 1)


def sheet(data, rng, tool, folder, name):
    """Photos with noise, and what they show without it."""
    numbers = np.sort(rng.choice(len(data), SHEET, replace=False))
    light = blurred(noise.to_light(data[numbers].astype(np.float32) / 255), rng)
    light *= np.exp2(rng.uniform(-3, 0.3, (SHEET, 1, 1, 1))).astype(np.float32)
    shown = noise.develop(light, strengths(SHEET, rng), rng, tool, folder, name)
    # The white balance of the app is not exactly the one here.
    known = light[:, 8:-8:5, 8:-8:5].reshape(-1, 3)
    colors, *_ = np.linalg.lstsq(known, shown[:, 8:-8:5, 8:-8:5].reshape(-1, 3), rcond=None)
    clean = np.minimum(noise.to_values(light @ colors.astype(np.float32)), HIGHEST)
    noisy = noise.to_values(shown)
    for number in np.flatnonzero(rng.random(SHEET) < 0.12):
        noisy[number] = finished(clean[number : number + 1].clip(0, 1), rng)[0]
    # Some files have no light below black.
    for number in np.flatnonzero(rng.random(SHEET) < 0.3):
        noisy[number] = noisy[number].clip(0)
    return noisy.clip(LOWEST, HIGHEST).astype(np.float32), clean.astype(np.float32)


def prepare(data, tool, folder, ready, number):
    rng = np.random.default_rng([number, 7])
    while True:
        noisy, clean = sheet(data, rng, tool, folder, f"sheet{number}")
        ready.put((torch.from_numpy(noisy), torch.from_numpy(clean)))


def batches(ready, rng):
    """Parts of the photos, turned and mirrored."""
    while True:
        noisy, clean = ready.get()
        room = noisy.shape[1] - SIDE - 8
        for _ in range(5):
            order = rng.permutation(SHEET)
            for start in range(0, SHEET, BATCH):
                parts = []
                for number in order[start : start + BATCH]:
                    y, x = rng.integers(4, 4 + room, 2)
                    pair = torch.stack([noisy[number], clean[number]])[:, y : y + SIDE, x : x + SIDE]
                    pair = torch.rot90(pair, int(rng.integers(4)), (1, 2))
                    parts.append(pair.flip(1) if rng.random() < 0.5 else pair)
                pairs = torch.stack(parts, 1).permute(0, 1, 4, 2, 3)
                yield pairs[0].contiguous(), pairs[1].contiguous()


def error(result, clean):
    return torch.sqrt((result - clean) ** 2 + 1e-6).mean()


def report(net, noisy, clean):
    """Signal to noise in decibels, before and after."""

    def quality(values):
        wrong = ((values.clamp(0, 1) - clean.clamp(0, 1))[:, :, 8:-8, 8:-8] ** 2).mean((1, 2, 3))
        return float((-10 * torch.log10(wrong + 1e-8)).mean())

    with torch.no_grad(), torch.autocast("cpu", torch.bfloat16):
        results = [part + net(part).float() for part in noisy.split(8)]
    return f"{quality(noisy):.2f} dB before, {quality(torch.cat(results)):.2f} dB after"


def train(folder, tool, minutes):
    torch.manual_seed(1)
    rng = np.random.default_rng(1)
    data = np.load(folder / "train.npy", mmap_mode="r")
    data = data[: int((data[:, ::50, ::50].reshape(len(data), -1).max(1) > 0).sum())]
    print(len(data), "photos", flush=True)
    net = Denoise().to(memory_format=torch.channels_last)
    # The average of the last steps is better than each of them.
    average = copy.deepcopy(net)
    optimizer = torch.optim.AdamW(net.parameters(), 1e-3, betas=(0.9, 0.98), weight_decay=1e-4)
    with tempfile.TemporaryDirectory(dir="/dev/shm" if Path("/dev/shm").exists() else None) as space:
        others = np.load(folder / "validation.npy")
        global SHEET
        size, SHEET = SHEET, 64
        checked = sheet(others, np.random.default_rng(5), tool, space, "check")
        SHEET = size
        checked = [torch.from_numpy(part).permute(0, 3, 1, 2)[:, :, :256, :256] for part in checked]
        ready = queue.Queue(1)
        arguments = (data, tool, space, ready, 0)
        threading.Thread(target=prepare, args=arguments, daemon=True).start()
        started, step, total, told = time.time(), 0, 0.0, 0
        for noisy, clean in batches(ready, rng):
            done = (time.time() - started) / (minutes * 60)
            if done >= 1:
                break
            rate = 1.2e-3 * min(1, (step + 1) / 200) * (0.5 + 0.5 * np.cos(np.pi * done)) + 1e-6
            for group in optimizer.param_groups:
                group["lr"] = rate
            with torch.autocast("cpu", torch.bfloat16):
                change = net(noisy.contiguous(memory_format=torch.channels_last))
            loss = error(noisy + change.float(), clean)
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
                torch.save(average.state_dict(), folder / "denoise.pt")
                spent = time.time() - started
                print(f"{spent:.0f} s, {step}: loss {total / step:.4f}, {report(average, *checked)}", flush=True)
    print(f"{step} steps, {report(average, *checked)}", flush=True)
    torch.save(average.state_dict(), folder / "denoise.pt")
    return average


def write(net, path):
    """Write the network with half precision, for photos of any size that can be divided by 8."""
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
        side, step, edge = layer.kernel_size[0], layer.stride[0], layer.padding[0]
        inputs = [x, weight(layer.weight), weight(layer.bias)]
        return add("Conv", inputs, kernel_shape=[side] * 2, strides=[step] * 2, pads=[edge] * 4)

    def body(layers, x):
        for block in layers:
            x = add("Add", [x, conv(block.second, add("Relu", [conv(block.first, x)]))])
        return x

    def up(layer, x):
        return add("DepthToSpace", [conv(layer.spread, x)], blocksize=2, mode="CRD")

    a = body(net.a, conv(net.start, "photo"))
    b = body(net.b, conv(net.to_b, a))
    c = body(net.c, conv(net.to_c, b))
    b = body(net.b_again, add("Add", [b, up(net.from_c, c)]))
    a = body(net.a_again, add("Add", [a, up(net.from_b, b)]))
    nodes.append(helper.make_node("Identity", [up(net.end, a)], ["change"]))
    shape = [1, 3, "height", "width"]
    graph = helper.make_graph(
        nodes,
        "denoise",
        [helper.make_tensor_value_info("photo", TensorProto.FLOAT, shape)],
        [helper.make_tensor_value_info("change", TensorProto.FLOAT, shape)],
        values,
    )
    model = helper.make_model(graph, opset_imports=[helper.make_opsetid("", 13)])
    model.ir_version = 8
    onnx.checker.check_model(model)
    onnx.save(model, path)


if __name__ == "__main__":
    write(train(Path(sys.argv[1]), sys.argv[2], float(sys.argv[3])), sys.argv[4])
