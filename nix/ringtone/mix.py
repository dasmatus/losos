"""The buses and the master. Filters and echoes run over the loop twice and
keep the second pass, so the end rings into the start."""

import numpy as np
from scipy import ndimage, signal

from score import LENGTH, STEP
from voices import SR, high, low

DRIVE = 1.05
CEILING = 0.5


def looped(effect, x):
    return effect(np.concatenate([x, x]))[LENGTH:]


def ducking(kicked):
    """A gain that drops to 0 on every kick and is back in 240 ms."""
    gain = np.ones(LENGTH)
    back = np.linspace(0, 1, int(0.24 * SR)) ** 1.6
    for at in kicked:
        where = (int(round(at * SR)) + np.arange(len(back))) % LENGTH
        gain[where] = np.minimum(gain[where], back)
    return gain


def room(length, seed):
    """A room's echo: noise that fades out, different on each side."""
    t = np.arange(int(length * SR)) / SR
    tail = high(np.random.default_rng(seed).normal(size=(len(t), 2)), 400) * np.exp(-t * 6.9 / length)[:, None]
    return tail / np.sqrt((tail**2).sum(axis=0))


def echo(x, length, seed):
    return looped(lambda y: signal.fftconvolve(y, room(length, seed), axes=0)[: len(y)], x)


def repeats(x, steps, gain):
    return sum(np.roll(x, int(steps * n * STEP * SR), axis=0) * gain**n for n in (1, 2, 3))


def limited(x):
    """Turns down ahead of a peak, over 3 ms, and lets go over 70 ms."""
    need = np.minimum(1, CEILING / np.maximum(np.abs(x).max(axis=1), 1e-9))
    ahead, after = int(0.003 * SR), int(0.07 * SR) | 1
    held = ndimage.minimum_filter1d(need, 2 * ahead + 1, mode="wrap")
    slow = ndimage.minimum_filter1d(held, after, mode="wrap")
    gain = ndimage.uniform_filter1d(0.65 * held + 0.35 * slow, ahead, mode="wrap")
    return x * np.minimum(gain, 1)[:, None]


def master(played):
    tracks, kicked = played
    duck = ducking(kicked)

    def under(depth):
        return (1 - depth * (1 - duck))[:, None]

    chords = looped(lambda x: high(x, 230, 4), tracks["chords"])
    chords = (chords + 0.3 * echo(chords, 1.1, 5)) * under(0.7)
    bells = tracks["bells"]
    tail = echo(looped(lambda x: low(high(x, 500), 5000), repeats(bells, 3, 0.45)), 0.8, 6)
    x = (
        np.tanh(tracks["drums"] * 1.25) * 0.61
        + looped(lambda y: high(y, 28), tracks["bass"]) * under(0.88) * 0.64
        + (bells + 0.25 * tail * under(0.6)) * 0.5
        + chords * 0.85
        + tracks["crash"] * 0.62
    )
    x = x + looped(lambda y: high(y, 6000, 1), x) * 0.5
    return limited(np.tanh(x * DRIVE))
