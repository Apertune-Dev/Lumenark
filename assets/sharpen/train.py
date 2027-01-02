#!/usr/bin/env python3
"""Train the network that sharpens photos, with the files of `../denoise/prepare.py`, and write it as ONNX.

    pip install numpy pillow torch onnx
    python3 assets/sharpen/train.py <folder of prepare.py> 120 assets/sharpen/sharpen.onnx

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

SIDE = 128
BATCH = 16
# Half the side of the largest blur.
REACH = 10
# The edge of a photo is not judged, because the blur there reads what is outside.
EDGE = 8
# Darker and brighter values are cut off for the network, but not in the photo. As in `ai_denoise.rs`.
LOWEST, HIGHEST = -0.5, 1.0
# The most that light changes, in stops. As in `ai_sharpen.rs`.
MOST_STOPS = 3.0
SIZES = (32, 64, 96)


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


class Sharpen(nn.Module):
    """Returns by how many stops the light of each pixel has to change. All colors change by the same, so
    that edges get no colored lines."""

    def __init__(self, sizes=SIZES):
        super().__init__()
        a, b, c = sizes
        self.start = nn.Conv2d(3, a, 4, 2, 1)
        self.a = blocks(a, 3)
        self.to_b = nn.Conv2d(a, b, 2, 2)
        self.b = blocks(b, 2)
        self.to_c = nn.Conv2d(b, c, 2, 2)
        self.c = blocks(c, 3)
        self.from_c = Up(c, b)
        self.b_again = blocks(b, 2)
        self.from_b = Up(b, a)
        self.a_again = blocks(a, 3)
        self.end = Up(a, 1)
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


def to_light(values):
    size = values.abs()
    light = torch.where(size <= 0.04045, size / 12.92, ((size + 0.055) / 1.055) ** 2.4)
    return light.copysign(values)


def to_values(light):
    size = light.abs()
    values = torch.where(size <= 0.0031308, size * 12.92, 1.055 * size.clamp(min=1e-9) ** (1 / 2.4) - 0.055)
    return values.copysign(light)


PLACES = np.arange(-REACH, REACH + 1, dtype=np.float32)
ACROSS, DOWN = np.meshgrid(PLACES, PLACES)


def bell(wide, narrow, angle):
    """A soft lens, which can be softer in one direction."""
    x = ACROSS * np.cos(angle) + DOWN * np.sin(angle)
    y = DOWN * np.cos(angle) - ACROSS * np.sin(angle)
    return np.exp(-(x**2) / (2 * wide**2) - y**2 / (2 * narrow**2))


def disk(radius):
    """A wrong focus."""
    return np.clip(radius + 0.5 - np.hypot(ACROSS, DOWN), 0, 1)


def line(length, angle, bend):
    """A camera that moved."""
    kernel = np.zeros_like(ACROSS)
    for at in np.linspace(-0.5, 0.5, 24):
        x = at * length * np.cos(angle) - bend * (at**2 - 0.08) * np.sin(angle)
        y = at * length * np.sin(angle) + bend * (at**2 - 0.08) * np.cos(angle)
        kernel += np.clip(1 - np.abs(ACROSS - x), 0, 1) * np.clip(1 - np.abs(DOWN - y), 0, 1)
    return kernel


def softened(kernel, sigma):
    """After the blur of every lens and sensor."""
    weights = np.exp(-(PLACES**2) / (2 * sigma**2))
    weights /= weights.sum()
    kernel = np.apply_along_axis(np.convolve, 0, kernel, weights, "same")
    return np.apply_along_axis(np.convolve, 1, kernel, weights, "same")


def blur(rng):
    kind = rng.random()
    angle = rng.uniform(0, np.pi)
    if kind < 0.1:
        # Sharp photos must stay as they are.
        kernel = bell(0.2, 0.2, 0)
    elif kind < 0.6:
        wide = np.exp(rng.uniform(np.log(0.4), np.log(2.6)))
        kernel = bell(wide, wide * rng.uniform(0.65, 1), angle)
    elif kind < 0.8:
        kernel = softened(disk(rng.uniform(0.8, 4.5)), rng.uniform(0.3, 0.7))
    else:
        kernel = softened(line(rng.uniform(1.5, 9), angle, rng.uniform(-3, 3)), rng.uniform(0.3, 0.8))
    return (kernel / kernel.sum()).astype(np.float32)


def blurred(light, kernels):
    """Every photo (count, 3, side, side) gets a blur of its own."""
    count, colors, height, width = light.shape
    padded = F.pad(light, (REACH,) * 4, mode="reflect").reshape(1, count * colors, height + 2 * REACH, -1)
    weights = torch.from_numpy(np.stack(kernels)).repeat_interleave(colors, 0)[:, None]
    return F.conv2d(padded, weights, groups=count * colors).reshape(light.shape)


def grain(shape, rng):
    """What noise reduction and the interpolation of a sensor leave: spots of different sizes."""
    spread = torch.from_numpy(rng.standard_normal((1, *shape), np.float32))
    size = int(rng.integers(0, 3))
    if size:
        spread = F.avg_pool2d(spread, 2 * size + 1, 1, size) * (2 * size + 1) * 0.8
        spread += torch.from_numpy(rng.standard_normal((1, *shape), np.float32)) * float(rng.uniform(0, 0.5))
    grey = spread.mean(1, keepdim=True) * 3**0.5
    share = float(rng.uniform(0, 1))
    return (grey * share + spread * (1 - share))[0]


def as_jpeg(values, quality):
    data = io.BytesIO()
    pixels = (values.permute(1, 2, 0).numpy().clip(0, 1) * 255).round().astype(np.uint8)
    Image.fromarray(pixels).save(data, "JPEG", quality=quality, subsampling=0 if quality > 88 else 2)
    return torch.from_numpy(np.asarray(Image.open(data), np.float32) / 255).permute(2, 0, 1)


def pairs(sharp, rng):
    """Photos with light, and values that are too soft, and what they should look like.

    Noise is in both, because this network must neither remove it nor make it stronger.
    """
    soft = to_values(blurred(sharp, [blur(rng) for _ in range(len(sharp))]))
    wanted = to_values(sharp)
    for number in range(len(soft)):
        kind = rng.random()
        if kind < 0.65:
            amount = float(np.exp(rng.uniform(np.log(0.002), np.log(0.06))))
            # Noise is weaker in bright places.
            noise = grain(soft.shape[1:], rng) * amount * (1.2 - soft[number].mean(0, keepdim=True).clamp(0, 1))
            soft[number] += noise
            wanted[number] += noise
        elif kind < 0.8 and soft[number].max() <= 1:
            soft[number] = as_jpeg(soft[number], int(rng.integers(80, 98)))
    return soft, wanted


def prepare(data, ready, number):
    rng = np.random.default_rng([number, 13])
    while True:
        parts = []
        for index in rng.integers(0, len(data), BATCH):
            y, x = rng.integers(0, data.shape[1] - SIDE, 2)
            part = np.rot90(data[index, y : y + SIDE, x : x + SIDE], rng.integers(4))
            parts.append(part[::-1] if rng.random() < 0.5 else part)
        values = torch.from_numpy(np.stack(parts).astype(np.float32) / 255).permute(0, 3, 1, 2)
        # RAW photos are darker before their curve, and bright light is cut off for the network.
        stops = torch.from_numpy(rng.uniform(-3, 0.7, BATCH).astype(np.float32)) * float(rng.random() < 0.7)
        sharp = to_light(values) * torch.exp2(stops)[:, None, None, None]
        soft, wanted = pairs(sharp, rng)
        ready.put((soft.contiguous(), wanted.contiguous()))


def sharpened(soft, stops):
    return to_values(to_light(soft) * torch.exp2(stops.clamp(-MOST_STOPS, MOST_STOPS)))


def error(soft, stops, wanted):
    cut = slice(EDGE, -EDGE)
    wrong = (sharpened(soft, stops) - wanted)[:, :, cut, cut]
    loss = torch.sqrt(wrong**2 + 1e-6).mean()
    # Edges count more, which is what sharpness means.
    for axis in (2, 3):
        loss = loss + 0.5 * torch.sqrt(wrong.diff(dim=axis) ** 2 + 1e-6).mean()
    # Nothing is known where all colors are cut off.
    is_cut_off = (soft.amin(1, keepdim=True) >= HIGHEST).float()
    return loss + 0.1 * (stops.abs() * is_cut_off).mean()


def quality(result, wanted):
    """Signal to noise in decibels."""
    cut = slice(EDGE, -EDGE)
    wrong = ((result.clamp(0, 1) - wanted.clamp(0, 1))[:, :, cut, cut] ** 2).mean((1, 2, 3))
    return float((-10 * torch.log10(wrong + 1e-8)).mean())


def stops_of(net, soft):
    with torch.no_grad(), torch.autocast("cpu", torch.bfloat16):
        return torch.cat([net(part.clamp(LOWEST, HIGHEST)).float() for part in soft.split(8)])


def report(net, checked):
    texts = []
    for name, soft, wanted in checked:
        after = quality(sharpened(soft, stops_of(net, soft)), wanted)
        texts.append(f"{name} {quality(soft, wanted):.2f} -> {after:.2f}")
    return ", ".join(texts)


def checks(folder):
    """Photos that are not part of the training, with blurs and noise that are always the same."""
    data = np.load(folder / "validation.npy")[:64, :256, :256]
    light = to_light(torch.from_numpy(data.astype(np.float32) / 255).permute(0, 3, 1, 2))
    kinds = {
        "sharp": (bell(0.2, 0.2, 0), 0),
        "lens": (bell(0.8, 0.8, 0), 0),
        "soft": (bell(1.4, 1.4, 0), 0),
        "focus": (softened(disk(2.5), 0.5), 0),
        "moved": (softened(line(5, 0.6, 0), 0.5), 0),
        "soft, noise": (bell(1.4, 1.4, 0), 0.02),
    }
    rng = np.random.default_rng(3)
    result = []
    for name, (kernel, amount) in kinds.items():
        soft = to_values(blurred(light, [(kernel / kernel.sum()).astype(np.float32)] * len(light)))
        noise = torch.from_numpy(rng.standard_normal(soft.shape, np.float32)) * amount
        result.append((name, soft + noise, to_values(light) + noise))
    return result


def train(folder, minutes):
    torch.manual_seed(1)
    # Reading parts from the disk would take longer than the training.
    data = np.load(folder / "train.npy")
    # Fewer photos than planned leave black ones at the end.
    data = data[: 1 + max(row for row in range(len(data)) if data[row].any())]
    print(f"{len(data)} photos", flush=True)
    checked = checks(folder)
    net = Sharpen().to(memory_format=torch.channels_last)
    print(f"{sum(part.numel() for part in net.parameters())} values", flush=True)
    # The average of the last steps is better than each of them.
    average = copy.deepcopy(net)
    optimizer = torch.optim.AdamW(net.parameters(), 1e-3, betas=(0.9, 0.98), weight_decay=1e-4)
    ready = queue.Queue(8)
    threading.Thread(target=prepare, args=(data, ready, 0), daemon=True).start()
    started, step, total, told = time.time(), 0, 0.0, 0
    while (done := (time.time() - started) / (minutes * 60)) < 1:
        soft, wanted = ready.get()
        rate = 1.2e-3 * min(1, (step + 1) / 200) * (0.5 + 0.5 * np.cos(np.pi * done)) + 1e-6
        for group in optimizer.param_groups:
            group["lr"] = rate
        with torch.autocast("cpu", torch.bfloat16):
            stops = net(soft.clamp(LOWEST, HIGHEST).contiguous(memory_format=torch.channels_last))
        loss = error(soft, stops.float(), wanted)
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
            torch.save(average.state_dict(), folder / "sharpen.pt")
            spent = time.time() - started
            print(f"{spent:.0f} s, {step}: loss {total / step:.4f}, {report(average, checked)}", flush=True)
    print(f"{step} steps, {report(average, checked)}", flush=True)
    torch.save(average.state_dict(), folder / "sharpen.pt")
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
        (size, _), (step, _), (pad, _) = layer.kernel_size, layer.stride, layer.padding
        inputs = [x, weight(layer.weight), weight(layer.bias)]
        return add("Conv", inputs, kernel_shape=[size] * 2, strides=[step] * 2, pads=[pad] * 4)

    def all_blocks(parts, x):
        for block in parts:
            x = add("Add", [x, conv(block.second, add("Relu", [conv(block.first, x)]))])
        return x

    def up(layer, x):
        return add("DepthToSpace", [conv(layer.spread, x)], blocksize=2, mode="CRD")

    a = all_blocks(net.a, conv(net.start, "photo"))
    b = all_blocks(net.b, conv(net.to_b, a))
    c = all_blocks(net.c, conv(net.to_c, b))
    b = all_blocks(net.b_again, add("Add", [b, up(net.from_c, c)]))
    a = all_blocks(net.a_again, add("Add", [a, up(net.from_b, b)]))
    nodes.append(
        # The app expects as many numbers for each pixel as colors.
        helper.make_node("Concat", [up(net.end, a)] * 3, ["stops"], axis=1)
    )
    graph = helper.make_graph(
        nodes,
        "sharpen",
        [helper.make_tensor_value_info("photo", TensorProto.FLOAT, [1, 3, "height", "width"])],
        [helper.make_tensor_value_info("stops", TensorProto.FLOAT, [1, 3, "height", "width"])],
        values,
    )
    model = helper.make_model(graph, opset_imports=[helper.make_opsetid("", 13)])
    model.ir_version = 8
    onnx.checker.check_model(model)
    onnx.save(model, path)


if __name__ == "__main__":
    write(train(Path(sys.argv[1]), float(sys.argv[2])), sys.argv[3])
