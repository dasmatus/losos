"""The notes: G minor, 16 steps to a bar. The hook states the chords of the
bar on steps 0, 3 and 6, then answers them."""

import numpy as np

import drums
from voices import SR, bass, chord, cowbell

STEP = 60 / 128 / 4
BARS = 16
LENGTH = int(round(BARS * 16 * STEP * SR))

HOOK = [
    {0: 72, 3: 74, 6: 75, 8: 75, 10: 74, 11: 72, 14: 70},
    {0: 72, 2: 72, 3: 74, 6: 75, 8: 79, 10: 77, 12: 75, 14: 74},
    {0: 75, 3: 77, 6: 79, 8: 79, 10: 77, 11: 75, 14: 74},
    {0: 75, 2: 75, 3: 77, 6: 79, 8: 82, 10: 81, 12: 79, 13: 77, 14: 74},
]
ANSWER = [
    {0: 72, 2: 72, 3: 74, 5: 74, 6: 75, 8: 79, 9: 79, 11: 75, 13: 74, 14: 72},
    {0: 72, 2: 72, 3: 74, 5: 74, 6: 75, 8: 82, 10: 79, 12: 77, 14: 75, 15: 74},
    {0: 75, 2: 75, 3: 77, 5: 77, 6: 79, 8: 82, 9: 82, 11: 79, 13: 77, 14: 75},
    {0: 75, 2: 75, 3: 77, 5: 77, 6: 79, 8: 86, 10: 84, 11: 82, 13: 81, 14: 79, 15: 77},
]
# (step, steps held, note)
BASS = [
    [(0, 3, 36), (3, 3, 38), (6, 4, 39), (10, 2, 39), (12, 2, 39), (14, 2, 38)],
    [(0, 3, 36), (3, 3, 38), (6, 5, 39), (11, 3, 39), (14, 2, 38)],
    [(0, 3, 39), (3, 3, 41), (6, 4, 43), (10, 2, 43), (12, 2, 43), (14, 2, 41)],
    [(0, 3, 39), (3, 3, 41), (6, 5, 43), (11, 2, 43), (13, 3, 38)],
]
# Cm Dm Eb, held for two bars, then Eb F Gm: (step, steps held, notes)
CHORDS = [
    [(0, 2.6, (48, 55, 60, 63, 67, 72)), (3, 2.6, (50, 57, 62, 65, 69, 74)), (6, 11.4, (51, 58, 63, 67, 70, 75))],
    [(0, 2.6, (51, 58, 63, 67, 70, 75)), (3, 2.6, (53, 60, 65, 69, 72, 77)), (6, 11.4, (55, 62, 67, 70, 74, 79))],
]


class Bus:
    """One stereo track; what rings past the end wraps round to the start."""

    def __init__(self):
        self.x = np.zeros((LENGTH, 2))

    def put(self, bar, step, sound, gain, pan=0.0):
        if sound.ndim == 1:
            angle = (pan + 1) * np.pi / 4
            sound = sound[:, None] * [np.cos(angle), np.sin(angle)] * np.sqrt(2)
        at = int(round((bar * 16 + step) * STEP * SR))
        np.add.at(self.x, np.arange(at, at + len(sound)) % LENGTH, sound * gain)


def play_drums(track, bar, kicks, claps, kit):
    for step in kicks:
        track.put(bar, step, kit["kick"], 0.95)
    for step in claps:
        track.put(bar, step, kit["clap"], 0.62)
    for step in range(16):
        track.put(bar, step + (step % 2) * 0.1, kit["closed"], 0.46 if step % 4 == 0 else 0.29, -0.25)
    for step in (2, 6, 10, 14):
        track.put(bar, step, kit["open"], 0.36, 0.2)


def play():
    """Every track, and the times of the kicks the others duck under."""
    tracks = {name: Bus() for name in ("drums", "bass", "bells", "chords", "crash")}
    kit = {"kick": drums.kick(), "clap": drums.clap(), "closed": drums.hat(0.06, 75), "open": drums.hat(0.24, 15)}
    bells = {note: cowbell(note) for note in range(70, 99)}
    kicked = []
    for bar in range(BARS):
        turn, fill, last = bar % 4, bar % 8 == 7, bar >= 12
        kicks = (0, 3, 6, 8, 11, 14) if bar < 8 else (0, 4, 8, 12) if bar % 2 == 0 else (0, 4, 8, 12, 14)
        kicks = [step for step in kicks if not (fill and step >= 8)]
        kicked += [(bar * 16 + step) * STEP for step in kicks]
        play_drums(tracks["drums"], bar, kicks, (4, 10, 12, 13, 14, 15) if fill else (4, 12), kit)
        for step, note in (HOOK if 8 <= bar < 12 else ANSWER)[turn].items():
            gain = 1.0 if step in (0, 3, 6) else 0.82
            tracks["bells"].put(bar, step, bells[note], gain)
            if last:
                tracks["bells"].put(bar, step, bells[note + 12], gain * 0.33)
        before = BASS[turn - 1][-1][2]
        for step, held, note in BASS[turn]:
            tracks["bass"].put(bar, step, bass(note, held * STEP * 0.97, before), 1.0)
            before = note
        if bar % 2 == 0:
            for step, held, notes in CHORDS[turn // 2]:
                tracks["chords"].put(bar, step, chord(notes, held * STEP, bar + step), 1.0)
        if bar % 8 == 0:
            tracks["crash"].put(bar, 0, drums.crash(), 0.42)
    return {name: track.x for name, track in tracks.items()}, kicked
