"""The tuned instruments (cowbell, 808, saw chords) and what they share."""

import numpy as np
from scipy import signal

SR = 44100


def seconds(length):
    return np.arange(int(length * SR)) / SR


def hertz(note):
    return 440 * 2 ** ((note - 69) / 12)


def filtered(x, kind, freq, order=2):
    return signal.sosfilt(signal.butter(order, freq, kind, fs=SR, output="sos"), x, axis=0)


def high(x, freq, order=2):
    return filtered(x, "high", freq, order)


def low(x, freq, order=2):
    return filtered(x, "low", freq, order)


def band(x, bottom, top, order=2):
    return filtered(x, "bandpass", [bottom, top], order)


def fade(x, attack, release):
    a, r = int(attack * SR), int(release * SR)
    shape = np.ones(len(x))
    shape[:a] = np.linspace(0, 1, a)
    shape[len(x) - r :] *= np.linspace(1, 0, r)
    return x * (shape if x.ndim == 1 else shape[:, None])


def cowbell(note):
    """The TR-808's pair of square waves, tuned a fifth apart."""
    t = seconds(0.34)

    def square(freq):
        odd = np.arange(1, int(15000 / freq) + 1, 2)
        return sum(np.sin(2 * np.pi * freq * n * t) / n for n in odd)

    f = hertz(note)
    x = (square(f) + 0.5 * square(f * 1.5)) * (0.62 * np.exp(-t * 48) + 0.55 * np.exp(-t * 8.5))
    return fade(np.tanh(band(x, max(300, f * 0.8), 9000, 1) * 2.1) * 0.7, 0.0008, 0.04)


def bass(note, length, before, drive=7.0):
    """An 808 that slides in from the note before it, clean under 90 Hz."""
    t = seconds(length)
    start, end = hertz(before), hertz(note)
    pitch = end + (start - end) * np.exp(-t * 38) + end * 0.5 * np.exp(-t * 70)
    phase = 2 * np.pi * np.cumsum(pitch) / SR
    body = np.sin(phase) * (0.35 * np.exp(-t * 9) + 0.75 * np.exp(-t * 1.3))
    dirt = low(high(np.tanh(body * drive + 0.25) - np.tanh(0.25), 90), 2600)
    return fade(np.sin(phase) * np.exp(-t * 1.3) * 0.62 + dirt * 0.62, 0.003, 0.012)


def chord(notes, length, seed):
    """A trance stab: seven detuned saws a note, spread left to right."""
    t = seconds(length)
    rng = np.random.default_rng(seed)
    x = np.zeros((len(t), 2))
    for note in notes:
        for voice in range(-3, 4):
            freq = hertz(note + voice * 0.055)
            turn = (freq * t + rng.uniform()) % 1
            step = freq / SR
            saw = 2 * turn - 1
            start, stop = turn < step, turn > 1 - step
            saw[start] -= 2 * turn[start] / step - (turn[start] / step) ** 2 - 1
            saw[stop] -= ((turn[stop] - 1) / step) ** 2 + 2 * (turn[stop] - 1) / step + 1
            side = 0.5 + voice / 7
            x += saw[:, None] * [np.sqrt(1 - side), np.sqrt(side)]
    x += high(x, 2500, 1) * 1.8
    return fade(low(x, 14000) / (3.2 * len(notes)), 0.002, 0.03)
