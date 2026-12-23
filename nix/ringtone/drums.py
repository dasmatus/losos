"""The drums: a distorted kick, a clap, two hats and a crash."""

import numpy as np

from voices import SR, band, fade, high, seconds


def kick():
    t = seconds(0.34)
    pitch = 49 + 210 * np.exp(-t * 45) + 60 * np.exp(-t * 14)
    body = np.sin(2 * np.pi * np.cumsum(pitch) / SR) * np.exp(-t * 7.5)
    click = high(np.random.default_rng(1).normal(size=len(t)), 2500) * np.exp(-t * 260)
    return fade(np.tanh(body * 3.2) + 0.35 * click, 0.0005, 0.05)


def clap():
    t = seconds(0.32)
    hands = np.exp(-t * 17)
    for late in (0.0, 0.011, 0.023):
        hands += (t > late) * np.exp(-np.maximum(t - late, 0) * 190) * 1.1
    noise = band(np.random.default_rng(2).normal(size=len(t)), 850, 5200) * hands
    drop = np.cumsum(190 + 120 * np.exp(-t * 60)) / SR
    body = np.sin(2 * np.pi * drop) * np.exp(-t * 28)
    return fade(np.tanh(noise * 1.3 + body * 0.5), 0.0005, 0.05)


def hat(length, decay):
    t = seconds(length)
    metal = sum(np.sign(np.sin(2 * np.pi * f * t + f)) for f in (3180, 4460, 5390, 6790, 8110, 9270))
    noise = np.random.default_rng(3).normal(size=len(t)) * 0.5
    return fade(high(metal * 0.12 + noise, 7200, 4) * np.exp(-t * decay), 0.0005, 0.01)


def crash():
    t = seconds(2.6)
    noise = np.random.default_rng(4).normal(size=(len(t), 2))
    return fade(high(noise, 3800) * np.exp(-t * 2.1)[:, None], 0.001, 0.3)
