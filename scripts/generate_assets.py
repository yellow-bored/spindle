#!/usr/bin/env python3
"""Generate every original texture, icon, UI sound and demo asset in Spindle.

Run from the repository root:

    python scripts/generate_assets.py

Requirements: Pillow and numpy. No downloaded stock art is used. The generated
files are committed so the app can be built without running this script.
"""

from __future__ import annotations

import colorsys
import math
import random
import wave
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
PUBLIC = ROOT / "public"
TEXTURES = PUBLIC / "textures"
SFX = PUBLIC / "sfx"
DEMO = PUBLIC / "demo"
ICONS = ROOT / "src-tauri" / "icons"
for directory in (TEXTURES, SFX, DEMO, ICONS):
    directory.mkdir(parents=True, exist_ok=True)

RNG = np.random.default_rng(1979)
random.seed(1979)


# ---------------------------------------------------------------------------
# Small helpers
# ---------------------------------------------------------------------------

def smoothstep(edge0: float, edge1: float, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - edge0) / (edge1 - edge0), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def save_uint8_rgba(array: np.ndarray, path: Path, mode: str = "RGBA") -> None:
    array = np.clip(array, 0, 255).astype(np.uint8)
    Image.fromarray(array, mode=mode).save(path)


def find_font(*names: str, size: int = 32) -> ImageFont.FreeTypeFont:
    font_dirs = [Path("C:/Windows/Fonts"), Path("/Library/Fonts"), Path("/usr/share/fonts")]
    for name in names:
        for font_dir in font_dirs:
            candidate = font_dir / name
            if candidate.exists():
                try:
                    return ImageFont.truetype(str(candidate), size=size)
                except OSError:
                    pass
    return ImageFont.load_default()


def fit_text(draw: ImageDraw.ImageDraw, text: str, font, max_width: int, max_height: int) -> None:
    # Fonts are loaded at the right size by callers; this just keeps drawing
    # code readable.
    draw.text((0, 0), text, font=font, fill="white")


# ---------------------------------------------------------------------------
# Textures
# ---------------------------------------------------------------------------

def make_grain() -> None:
    size = 512
    values = RNG.normal(0, 1, (size, size))
    values = (values - values.min()) / (values.max() - values.min())
    alpha = (values * 28 + 10).astype(np.uint8)
    rgb = np.where(values[..., None] > 0.5, 255, 0).astype(np.uint8)
    rgba = np.concatenate([rgb, rgb, rgb, alpha[..., None]], axis=2)
    Image.fromarray(rgba, mode="RGBA").save(TEXTURES / "grain.png")


def make_paper() -> None:
    size = 512
    base = np.array([230, 220, 200], dtype=np.float64)
    fine = RNG.normal(0, 1, (size, size))
    broad = np.array(
        Image.fromarray(
            (RNG.normal(0, 1, (64, 64)) * 30 + 128).clip(0, 255).astype(np.uint8)
        ).resize((size, size), Image.Resampling.BICUBIC),
        dtype=np.float64,
    )
    fibers = np.zeros((size, size))
    for _ in range(2200):
        x, y = RNG.integers(0, size, 2)
        length = RNG.integers(6, 32)
        dx = RNG.normal(0, 0.35)
        for step in range(length):
            px = int(x + dx * step) % size
            py = int(y + step * RNG.normal(0.95, 0.1)) % size
            fibers[py, px] += RNG.normal(0, 10)
    glow = (broad - 128) / 128 * 8
    shade = fine * 5 + glow + fibers + np.linspace(-5, 5, size)[:, None]
    image = (base[None, None, :] + shade[..., None]).clip(0, 255).astype(np.uint8)
    Image.fromarray(image, mode="RGB").save(TEXTURES / "paper.png")
    Image.fromarray(image, mode="RGB").save(TEXTURES / "paper-tile.png")


def make_brushed_metal() -> None:
    width, height = 1024, 256
    line = RNG.normal(0, 1, (height, 1))
    fine = RNG.normal(0, 1, (height, width))
    broad = np.array(
        Image.fromarray((RNG.normal(0, 1, (8, 128)) * 40 + 128).clip(0, 255).astype(np.uint8)).resize(
            (width, height), Image.Resampling.BICUBIC
        ),
        dtype=np.float64,
    )
    base = 150 + line * 13 + fine * 4 + (broad - 128) / 128 * 20
    image = np.stack([base * 1.01, base * 1.0, base * 0.98], axis=-1).clip(0, 255)
    Image.fromarray(image.astype(np.uint8), mode="RGB").save(TEXTURES / "brushed.png")


def make_wood(name: str, base: tuple[int, int, int], seed: int) -> None:
    rng = np.random.default_rng(seed)
    width, height = 1024, 512
    y, x = np.mgrid[0:height, 0:width]
    x = x.astype(np.float64)
    y = y.astype(np.float64)
    warp = np.sin(y / 50 + x / 500) * 20 + np.sin(y / 19 + x / 1300) * 6
    grain = np.sin((x + warp) / 16 + np.sin(y / 70) * 1.5)
    grain2 = np.sin((x + warp) / 4.3)
    knots = np.zeros_like(x)
    for _ in range(3):
        cy, cx = rng.uniform(0, height), rng.uniform(0, width)
        dist = np.sqrt(((x - cx) / 1.6) ** 2 + (y - cy) ** 2)
        knots += np.exp(-(dist / 34) ** 2) * np.sin(dist / 5)
    shade = grain * 16 + grain2 * 5 + knots * 18 + rng.normal(0, 2.5, (height, width))
    image = np.zeros((height, width, 3))
    for channel, value in enumerate(base):
        image[..., channel] = value + shade * (1.15 if channel == 0 else 1.0)
    image = np.clip(image, 0, 255).astype(np.uint8)
    Image.fromarray(image, mode="RGB").save(TEXTURES / name)


def make_vinyl_grooves() -> None:
    size = 1024
    y, x = np.mgrid[0:size, 0:size].astype(np.float64)
    cx = cy = (size - 1) / 2
    r = np.sqrt((x - cx) ** 2 + (y - cy) ** 2) / (size / 2)
    angle = np.arctan2(y - cy, x - cx)
    in_grooves = (r > 0.20) & (r < 0.985)
    # Dense quiet groove lines plus wider bands, like a record under a lamp.
    rings = 0.5 + 0.5 * np.sin(r * 960 + np.sin(r * 60) * 2)
    bands = 0.5 + 0.5 * np.sin(r * 30)
    sheen = 0.55 + 0.45 * np.cos(angle * 2 - 0.6)
    alpha = (rings * 0.22 + bands * 0.06) * sheen * in_grooves
    bright = rings > 0.52
    rgb = np.where(bright[..., None], 255, 8).repeat(3, axis=2).astype(np.uint8)
    rgba = np.concatenate([rgb, (alpha * 255)[..., None]], axis=2)
    Image.fromarray(np.clip(rgba, 0, 255).astype(np.uint8), mode="RGBA").save(TEXTURES / "vinyl-grooves.png")


def hsv_to_rgb_array(hue: np.ndarray, saturation: float, value: float) -> np.ndarray:
    """Vectorized HSV -> RGB for 0..1 hue/saturation/value arrays."""
    h = (hue % 1.0) * 6.0
    i = np.floor(h).astype(np.int32)
    f = h - i
    p = np.full_like(h, value * (1 - saturation))
    q = value * (1 - saturation * f)
    t = value * (1 - saturation * (1 - f))
    i = i % 6
    r = np.choose(i, [value, q, p, p, t, value])
    g = np.choose(i, [t, value, value, q, p, p])
    b = np.choose(i, [p, p, t, value, value, q])
    return np.stack([r, g, b], axis=-1)


def make_cd_iridescence() -> None:
    size = 1024
    y, x = np.mgrid[0:size, 0:size].astype(np.float64)
    cx = cy = (size - 1) / 2
    dx = (x - cx) / (size / 2)
    dy = (y - cy) / (size / 2)
    r = np.sqrt(dx * dx + dy * dy)
    angle = np.arctan2(dy, dx)
    inner, outer = 0.29, 0.985
    mask = ((r > inner) & (r < outer)).astype(np.float64)
    rgb = np.zeros((size, size, 3))
    # Quantized rainbow wedges read as a CD's diffraction, not a smooth gradient.
    sector = np.floor((angle + math.pi) / (2 * math.pi) * 28) / 28
    for offset, weight in ((0.0, 0.55), (0.18, 0.32), (0.42, 0.26)):
        part_hue = (sector * 1.2 + r * 0.8 + offset) % 1.0
        rgb += weight * hsv_to_rgb_array(part_hue, 0.55, 1.0)
    rgb = rgb / 1.13
    alpha = mask * (0.42 + 0.20 * np.sin(r * 90) ** 2) * smoothstep(outer, outer - 0.03, r)
    rgba = np.concatenate([rgb * 255, alpha[..., None] * 255], axis=2)
    Image.fromarray(np.clip(rgba, 0, 255).astype(np.uint8), mode="RGBA").save(TEXTURES / "cd-iridescence.png")


def make_hairline_shadow() -> None:
    size = 512
    y, x = np.mgrid[0:size, 0:size].astype(np.float64)
    cx = cy = (size - 1) / 2
    r = np.sqrt((x - cx) ** 2 + (y - cy) ** 2) / (size / 2)
    alpha = np.clip(1 - r, 0, 1) ** 2.4 * 110
    rgba = np.zeros((size, size, 4), dtype=np.uint8)
    rgba[..., 3] = alpha.astype(np.uint8)
    Image.fromarray(rgba, mode="RGBA").filter(ImageFilter.GaussianBlur(18)).save(TEXTURES / "contact-shadow.png")


# ---------------------------------------------------------------------------
# Sample covers used by the browser preview bridge (not the real library)
# ---------------------------------------------------------------------------

def make_demo_cover(name: str, title: str, subtitle: str, palette: tuple[str, str, str]) -> None:
    size = 640
    img = Image.new("RGB", (size, size), palette[0])
    draw = ImageDraw.Draw(img)
    # Textured background.
    noise = RNG.normal(0, 1, (size, size, 1)).repeat(3, axis=2)
    base = np.array(img, dtype=np.float64) + noise * 6
    img = Image.fromarray(np.clip(base, 0, 255).astype(np.uint8), mode="RGB")
    draw = ImageDraw.Draw(img)
    # Big geometric motif.
    draw.ellipse((250, 80, 760, 590), fill=palette[1])
    draw.ellipse((330, 160, 680, 510), fill=palette[0])
    draw.ellipse((455, 285, 555, 385), fill=palette[2])
    draw.rectangle((0, 470, size, 500), fill=palette[2])
    title_font = find_font("georgia.ttf", "DejaVuSerif.ttf", size=64)
    sub_font = find_font("consola.ttf", "DejaVuSansMono.ttf", size=22)
    draw.text((52, 520), title, font=title_font, fill="#F5EBDD")
    draw.text((56, 602), subtitle.upper(), font=sub_font, fill="#F5EBDD")
    draw.text((56, 54), "SPINDLE", font=find_font("consola.ttf", size=18), fill=palette[2])
    img.save(DEMO / name)


# ---------------------------------------------------------------------------
# App icon
# ---------------------------------------------------------------------------

def rounded_mask(size: int, radius: int) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    draw.rounded_rectangle((0, 0, size, size), radius=radius, fill=255)
    return mask


def make_icon() -> None:
    size = 1024
    # Warm charcoal canvas with a subtle vignette.
    y, x = np.mgrid[0:size, 0:size].astype(np.float64)
    cx = cy = (size - 1) / 2
    r = np.sqrt((x - cx) ** 2 + (y - cy) ** 2) / (size / 2)
    background = np.zeros((size, size, 3))
    for channel, value in enumerate((24, 20, 17)):
        background[..., channel] = value + (1 - r) * 10
    background += RNG.normal(0, 1.6, (size, size, 1))
    canvas = Image.fromarray(np.clip(background, 0, 255).astype(np.uint8), mode="RGB").convert("RGBA")
    draw = ImageDraw.Draw(canvas)

    # A cream record, intentionally high-contrast even at tray size.
    center = size // 2
    for radius, color in [
        (390, "#D7C5A4"),
        (378, "#181311"),
        (334, "#241D18"),
        (330, "#D2BF9D"),
        (286, "#1B1512"),
        (282, "#CCB994"),
        (226, "#1D1713"),
        (222, "#C6B28C"),
        (168, "#1C1612"),
    ]:
        draw.ellipse((center - radius, center - radius, center + radius, center + radius), fill=color)

    # Label.
    draw.ellipse((center - 126, center - 126, center + 126, center + 126), fill="#E45732")
    draw.ellipse((center - 100, center - 100, center + 100, center + 100), outline="#F4B28F", width=5)
    draw.ellipse((center - 37, center - 37, center + 37, center + 37), fill="#171310")
    draw.ellipse((center - 22, center - 22, center + 22, center + 22), fill="#D7C5A4")
    # A small "spindle" highlight and a shine across the record.
    draw.arc((center - 376, center - 376, center + 376, center + 376), 200, 255, fill="#F5EBDD", width=13)
    draw.arc((center - 376, center - 376, center + 376, center + 376), 24, 48, fill="#F5EBDD", width=5)
    draw.ellipse((center - 250, center - 290, center - 216, center - 256), fill="#F5EBDD")
    # Small cassette-ish label mark in the orange label: two little spool rings.
    draw.ellipse((center - 71, center - 22, center - 27, center + 22), outline="#F5EBDD", width=7)
    draw.ellipse((center + 27, center - 22, center + 71, center + 22), outline="#F5EBDD", width=7)

    # Fine grain and rounded corners.
    arr = np.array(canvas).astype(np.float64)
    arr[..., :3] += RNG.normal(0, 1.2, (size, size, 1))
    canvas = Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8), mode="RGBA")
    mask = rounded_mask(size, 225)
    canvas.putalpha(mask)
    canvas.save(ICONS / "icon.png")
    for target, path in [
        (512, ICONS / "512x512.png"),
        (256, ICONS / "128x128@2x.png"),
        (128, ICONS / "128x128.png"),
        (32, ICONS / "32x32.png"),
    ]:
        canvas.resize((target, target), Image.Resampling.LANCZOS).save(path)
    ico = canvas.resize((256, 256), Image.Resampling.LANCZOS)
    ico.save(ICONS / "icon.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    # Tray icon and the browser-preview favicon.
    canvas.resize((64, 64), Image.Resampling.LANCZOS).save(ICONS / "tray.png")
    canvas.resize((128, 128), Image.Resampling.LANCZOS).save(PUBLIC / "favicon.png")


# ---------------------------------------------------------------------------
# UI sound effects (synthesised, original)
# ---------------------------------------------------------------------------

SR = 44100


def write_wav(name: str, samples: np.ndarray, sr: int = SR, destination: Path = SFX) -> None:
    samples = np.asarray(samples)
    peak = np.max(np.abs(samples)) or 1.0
    samples = np.clip(samples / peak * 0.82, -1, 1)
    data = (samples * 32767).astype(np.int16)
    with wave.open(str(destination / name), "wb") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(sr)
        handle.writeframes(data.tobytes())


def env(length: int, attack: float, decay: float) -> np.ndarray:
    t = np.linspace(0, 1, length)
    return np.minimum(t / max(attack, 1e-6), (1 - t) / max(decay, 1e-6)).clip(0, 1)


def lowpassed_noise(length: int, cutoff_bias: float = 0.96) -> np.ndarray:
    noise = RNG.normal(0, 1, length)
    out = np.zeros(length)
    acc = 0.0
    for i, value in enumerate(noise):
        acc = acc * cutoff_bias + value * (1 - cutoff_bias)
        out[i] = acc
    return out


def make_sfx() -> None:
    # Short key click.
    length = int(0.045 * SR)
    t = np.arange(length) / SR
    noise = RNG.normal(0, 1, length)
    click = noise * np.exp(-t * 95) + np.sin(2 * math.pi * 1900 * t) * np.exp(-t * 130) * 0.3
    write_wav("click.wav", click * 0.35)

    # Piano-key / mechanical latch clunk.
    length = int(0.16 * SR)
    t = np.arange(length) / SR
    thump = np.sin(2 * math.pi * (98 - 80 * t) * t) * np.exp(-t * 24)
    clack = lowpassed_noise(length, 0.82) * np.exp(-t * 46) * 0.8
    write_wav("clunk.wav", (thump + clack) * 0.65)

    # Cassette insertion: slide, then the door closes.
    length = int(0.6 * SR)
    t = np.arange(length) / SR
    slide = lowpassed_noise(length, 0.90) * np.sin(np.pi * t / 0.44).clip(0, 1) * 0.22
    close = np.zeros(length)
    start = int(0.42 * SR)
    tt = np.arange(length - start) / SR
    close[start:] = np.sin(2 * math.pi * 90 * tt) * np.exp(-tt * 30) * 0.7
    write_wav("insert.wav", slide + close)

    # Eject: a small motor and latch release.
    length = int(0.46 * SR)
    t = np.arange(length) / SR
    servo = np.sin(2 * math.pi * (120 + 90 * t / 0.46) * t) * np.sin(np.pi * t / 0.40).clip(0, 1) * 0.18
    latch = RNG.normal(0, 1, length) * np.exp(-((t - 0.37) ** 2) / 0.0005) * 0.3
    write_wav("eject.wav", servo + latch)

    # Tape motor loop (used only while scanning).
    length = 2 * SR
    t = np.arange(length) / SR
    hum = (
        np.sin(2 * math.pi * 55 * t) * 0.18
        + np.sin(2 * math.pi * 110 * t) * 0.06
        + np.sin(2 * math.pi * 27.5 * t) * 0.08
    )
    flutter = np.sin(2 * math.pi * 3 * t) * 0.04
    hiss = lowpassed_noise(length, 0.90) * 0.20
    motor = (hum + flutter + hiss) * (0.82 + 0.18 * np.sin(2 * math.pi * 3 * t))
    write_wav("motor.wav", motor, sr=SR)

    # Needle drop: low thud, crackle, then a soft tick.
    length = int(0.38 * SR)
    t = np.arange(length) / SR
    thud = np.sin(2 * math.pi * (72 - 50 * t) * t) * np.exp(-t * 30) * 0.7
    crackle = np.zeros(length)
    for _ in range(22):
        index = RNG.integers(0, length)
        crackle[index] = RNG.normal(0, 0.55)
    crackle = np.convolve(crackle, np.array([1.0, 0.4, 0.15]), mode="same")
    write_wav("needle.wav", (thud + crackle) * 0.65)

    # End-of-release soft tick.
    length = int(0.35 * SR)
    t = np.arange(length) / SR
    chime = (
        np.sin(2 * math.pi * 660 * t) * 0.22
        + np.sin(2 * math.pi * 990 * t) * 0.10
    ) * np.exp(-t * 12)
    write_wav("end.wav", chime)

    # Mechanical CD-lid servo.
    length = int(0.55 * SR)
    t = np.arange(length) / SR
    whir = np.sin(2 * math.pi * (150 + 55 * t) * t) * np.sin(np.pi * t / 0.52).clip(0, 1) * 0.12
    tick = RNG.normal(0, 1, length) * np.exp(-((t - 0.46) ** 2) / 0.0004) * 0.35
    write_wav("servo.wav", whir + tick)


# ---------------------------------------------------------------------------
# Browser-preview demo music
# ---------------------------------------------------------------------------

def make_demo_track(name: str, bpm: int, duration: float, root: float, major: bool = True, sr: int = 22050) -> None:
    total = int(duration * sr)
    t = np.arange(total) / sr
    seconds_per_beat = 60.0 / bpm
    output = np.zeros(total)
    chords = [0, 4, 5, 3] if major else [0, 3, 5, 2]
    for bar in range(0, int(duration / (seconds_per_beat * 4)) + 1):
        chord = chords[bar % len(chords)]
        start = bar * seconds_per_beat * 4
        if start > duration:
            break
        end = min(duration, start + seconds_per_beat * 4)
        tt = np.arange(int((end - start) * sr)) / sr
        # Pad.
        for interval in (0, 3 if not major else 4, 7):
            freq = root * 2 ** ((chord + interval) / 12)
            pad = np.sin(2 * math.pi * freq * tt) * 0.05
            pad *= np.minimum(tt / 0.25, 1) * np.minimum((end - start - tt) / 0.4, 1)
            output[int(start * sr): int(start * sr) + len(pad)] += pad[: max(0, total - int(start * sr))]
        # Bass on beat.
        for beat in range(4):
            bstart = start + beat * seconds_per_beat
            if bstart >= duration:
                break
            bt = np.arange(int(seconds_per_beat * 0.8 * sr)) / sr
            freq = root / 2 * 2 ** (chord / 12)
            bass = np.sin(2 * math.pi * freq * bt) * np.exp(-bt * 3) * 0.13
            idx = int(bstart * sr)
            output[idx: idx + len(bass)] += bass[: max(0, total - idx)]
            # Kick.
            kt = np.arange(int(0.18 * sr)) / sr
            kick = np.sin(2 * math.pi * (70 - 45 * kt) * kt) * np.exp(-kt * 30) * 0.02
            output[idx: idx + len(kick)] += kick[: max(0, total - idx)]
        # A simple melody in the last half of the bar.
        notes = [0, 7, 4, 9] if major else [0, 5, 3, 7]
        for n, note in enumerate(notes):
            mstart = start + (2 + n * 0.5) * seconds_per_beat
            if mstart >= duration:
                break
            mt = np.arange(int(seconds_per_beat * 0.42 * sr)) / sr
            freq = root * 2 ** ((note + chord) / 12)
            melody = np.sin(2 * math.pi * freq * mt) * np.exp(-mt * 6) * 0.055
            idx = int(mstart * sr)
            output[idx: idx + len(melody)] += melody[: max(0, total - idx)]
    # Gentle low-pass + a little tape wobble.
    wobble = 1 + 0.0015 * np.sin(2 * math.pi * 0.4 * t)
    output = np.interp(t * wobble, t, output)
    # Fade in/out.
    fade = int(0.6 * sr)
    output[:fade] *= np.linspace(0, 1, fade)
    output[-fade:] *= np.linspace(1, 0, fade)
    write_wav(name, output, sr=sr, destination=DEMO)


# ---------------------------------------------------------------------------

def main() -> None:
    make_grain()
    make_paper()
    make_brushed_metal()
    make_wood("wood.png", (64, 39, 26), 5)
    make_wood("wood-light.png", (118, 77, 45), 9)
    make_vinyl_grooves()
    make_cd_iridescence()
    make_hairline_shadow()

    make_demo_cover("cover-tape.png", "Night Drive", "Spindle session 01", ("#D9552E", "#171310", "#F2E4CF"))
    make_demo_cover("cover-cd.png", "Small Hours", "Spindle session 02", ("#B8C4D4", "#263A52", "#EFE6D7"))
    make_demo_cover("cover-vinyl.png", "Low Tide", "Spindle session 03", ("#D8C9A8", "#4E4338", "#E45A33"))

    make_icon()
    make_sfx()

    make_demo_track("mock-side-a-1.wav", 84, 26, 130.0, True)
    make_demo_track("mock-side-a-2.wav", 84, 22, 146.83, True)
    make_demo_track("mock-side-b-1.wav", 74, 24, 110.0, False)

    print("Spindle assets generated:")
    for directory in (TEXTURES, SFX, DEMO, ICONS):
        files = sorted(p for p in directory.iterdir() if p.is_file())
        print(f"  {directory.relative_to(ROOT)}: {len(files)} files")


if __name__ == "__main__":
    main()
