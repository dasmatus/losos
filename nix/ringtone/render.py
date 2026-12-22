"""LosOS Chat's ringtone: 16 bars of phonk at 128 BPM, 30 seconds that loop
without a seam, played from code by the build.

    python3 render.py out.wav

score.py has the notes, drums.py and voices.py the instruments, mix.py the
buses and the master.
"""

import sys
import wave

import numpy as np

from mix import master
from score import play
from voices import SR


def write(path, x):
    pcm = np.clip(np.round(x * 32767), -32768, 32767).astype("<i2")
    with wave.open(path, "wb") as out:
        out.setnchannels(2)
        out.setsampwidth(2)
        out.setframerate(SR)
        out.writeframes(pcm.tobytes())


if __name__ == "__main__":
    write(sys.argv[1], master(play()))
