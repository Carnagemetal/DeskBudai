#!/usr/bin/env python3
"""Makes the three celebration sounds in src/sounds from nothing but sums: no recordings, so they're DeskBudai's own.

    python3 tools/make-sounds.py [folder]      needs numpy, and ffmpeg with libmp3lame

The same numbers come out every time (the seeds are fixed)."""
import subprocess
import sys
from pathlib import Path

import numpy as np

RATE = 44100


def shaped(x, gain):
    """x with every frequency turned up or down by gain(Hz)."""
    f = np.fft.rfftfreq(len(x), 1 / RATE)
    return np.fft.irfft(np.fft.rfft(x) * gain(f), len(x))


def hump(f, mid, wide):
    """1 at `mid` Hz, falling away either side; `wide` in octaves."""
    return np.exp(-0.5 * (np.log2(np.maximum(f, 1) / mid) / wide) ** 2)


def add(out, at, sound, pan):
    """`sound` into a stereo picture at `at` seconds; pan from 0 (left) to 1 (right)."""
    i = int(at * RATE)
    n = min(len(sound), out.shape[1] - i)
    if i < 0 or n <= 0:
        return
    out[0, i:i + n] += sound[:n] * np.cos(pan * np.pi / 2)
    out[1, i:i + n] += sound[:n] * np.sin(pan * np.pi / 2)


def room(out, rng, secs, much):
    """The hall round it: a tail of noise that dies away, darker as it goes."""
    n = int(secs * RATE)
    size = out.shape[1] + n
    wet = np.zeros_like(out)
    for ch in range(2):
        tail = rng.standard_normal(n) * np.exp(-np.arange(n) / RATE * 6.9 / secs)
        tail = shaped(tail, lambda f: 1 / (1 + (f / 3500) ** 2) * (f > 150))
        tail /= np.sqrt(np.sum(tail ** 2))
        wet[ch] = np.fft.irfft(np.fft.rfft(out[ch], size) * np.fft.rfft(tail, size), size)[:out.shape[1]]
    return out + wet * much


def clap(rng):
    """One pair of hands: two or three quick slaps of noise, at a pitch of their own."""
    n = int(0.06 * RATE)
    t = np.arange(n) / RATE
    x = np.zeros(n)
    for late in np.cumsum(np.r_[0, rng.uniform(0.002, 0.006, rng.integers(1, 3))]):
        x += np.where(t >= late, np.exp(-(t - late).clip(0) / rng.uniform(0.004, 0.010)), 0)
    mid, wide = rng.uniform(900, 2300), rng.uniform(0.45, 0.8)
    x = shaped(x * rng.standard_normal(n), lambda f: hump(f, mid, wide) + 0.15 * hump(f, 5000, 0.8))
    return x / np.max(np.abs(x))


def clapping(out, rng, people, begin, stop):
    """People who each clap at a speed of their own, start when they feel like it and stop one by one."""
    for _ in range(people):
        pan, loud = rng.uniform(0.05, 0.95), rng.uniform(0.25, 1.0) ** 1.5
        mine = [clap(rng) for _ in range(4)]
        gap = rng.uniform(0.17, 0.29)
        at, end = begin + rng.exponential(0.18), stop - rng.exponential(0.6)
        while at < end:
            add(out, at, mine[rng.integers(4)] * loud * rng.uniform(0.7, 1), pan)
            at += gap * rng.normal(1, 0.06)


def voice(rng, secs, low, high, vowels):
    """One person shouting: a buzz that slides up and down again, through the shape of a mouth."""
    n = int(secs * RATE)
    u = np.arange(n) / n
    slide = low + (high - low) * np.sin(np.pi * u ** 0.6) ** 0.8
    wobble = 1 + 0.012 * np.sin(2 * np.pi * rng.uniform(4.5, 6.5) * u * secs + rng.uniform(0, 6))
    drift = np.interp(u, np.linspace(0, 1, 12), rng.normal(1, 0.015, 12))
    phase = np.cumsum(slide * wobble * drift) / RATE
    buzz = sum(np.sin(2 * np.pi * k * phase) / k for k in range(1, 26))
    buzz += 0.5 * rng.standard_normal(n)
    parts = [shaped(buzz, lambda f, v=v: sum(a * hump(f, m, 0.16) for m, a in zip(v, (1, 0.7, 0.3)))) for v in vowels]
    turn = np.clip((u - 0.25) / 0.35, 0, 1)
    x = parts[0] * (1 - turn) + parts[1] * turn
    x *= np.minimum(1, u / 0.08) * np.minimum(1, (1 - u) / 0.35) ** 1.3
    return x / np.max(np.abs(x))


# where the mouth rings, in Hz: "ee" to "eh" (yeah), "oo" to "oo" (woo), "eh" to "ay" (hey)
YEAH = ((350, 2100, 2900), (680, 1750, 2600))
WOO = ((330, 850, 2300), (400, 950, 2400))
HEY = ((600, 1800, 2600), (420, 2150, 2900))


def applause():
    rng = np.random.default_rng(20261)
    out = np.zeros((2, int(3.4 * RATE)))
    clapping(out, rng, 46, 0.0, 3.0)
    return room(out, rng, 0.9, 0.5), 0.55, -18


def crowd_cheer():
    rng = np.random.default_rng(20262)
    out = np.zeros((2, int(3.9 * RATE)))
    for _ in range(64):
        size = rng.choice([1.0, 1.7])  # deeper voices and higher ones
        low = rng.uniform(120, 190) * size
        words = (YEAH, WOO, HEY)[rng.choice(3, p=(0.5, 0.3, 0.2))]
        ring = tuple(tuple(m * (1 + 0.14 * (size > 1)) * rng.normal(1, 0.04) for m in v) for v in words)
        x = voice(rng, rng.uniform(1.1, 2.4), low, low * rng.uniform(1.4, 1.9), ring)
        add(out, rng.exponential(0.32), x * rng.uniform(0.2, 1) ** 2, rng.uniform(0.05, 0.95))
    hands = np.zeros_like(out)
    clapping(hands, rng, 26, 0.1, 3.6)
    out = out / np.sqrt(np.mean(out ** 2)) + 0.55 * hands / np.sqrt(np.mean(hands ** 2))
    return room(out, rng, 1.1, 0.6), 0.7, -18


def success_chime():
    rng = np.random.default_rng(20263)
    out = np.zeros((2, int(2.4 * RATE)))
    # two bright notes a fourth apart, the first one again, and then an open chord that rings: struck bars, each with its overtones
    for at, note, loud in ((0, 783.99, 0.7), (0.13, 1046.5, 0.7), (0.26, 783.99, 0.5), (0.42, 523.25, 0.5), (0.42, 1318.51, 0.9), (0.45, 1567.98, 0.6)):
        t = np.arange(int(2.0 * RATE)) / RATE
        x = sum(a * np.sin(2 * np.pi * note * m * t) * np.exp(-t / d) for m, a, d in ((1, 1, 0.55), (2.0, 0.25, 0.32), (3.93, 0.18, 0.12), (9.2, 0.05, 0.03)))
        x *= np.minimum(1, t / 0.002)
        add(out, at, x * loud, 0.5 + 0.12 * np.sin(note))
    return room(out, rng, 1.2, 0.25), 0.5, -23


def finish(out, fade, level):
    """Fades the end, sets how loud it is on average (dB), and rounds off any peak that would be too much."""
    n = int(fade * RATE)
    out[:, -n:] *= np.cos(np.linspace(0, np.pi / 2, n)) ** 2
    out *= 10 ** (level / 20) / np.sqrt(np.mean(out ** 2))
    top = 0.85
    return top * np.tanh(out / top)


def main():
    to = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent.parent / "src" / "sounds"
    for make in (applause, crowd_cheer, success_chime):
        pcm = (finish(*make()).T * 32767).round().astype("<i2").tobytes()
        file = to / f"{make.__name__}.mp3"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(RATE), "-ac", "2", "-i", "-", "-c:a", "libmp3lame",
                        "-b:a", "160k", "-map_metadata", "-1", str(file)], input=pcm, check=True)
        print(file, file.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    main()
