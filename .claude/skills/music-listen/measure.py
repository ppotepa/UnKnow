"""Measures rendered music WAV files (mono 16-bit, 22050 Hz): level, loudness range, accent contrast, clipping.

Usage: python -I measure.py DIR [GLOB]   (default GLOB: game-*.wav)
"""
import glob
import math
import os
import struct
import sys
import wave


def load(path):
    with wave.open(path) as w:
        n = w.getnframes()
        return struct.unpack("<%dh" % n, w.readframes(n))


def energies(d, win):
    return sorted(sum(x * x for x in d[i:i + win]) / win for i in range(0, len(d) - win, win))


def q(e, f):
    return e[int(f * (len(e) - 1))] if e else 0


def main():
    folder = sys.argv[1]
    pattern = sys.argv[2] if len(sys.argv) > 2 else "game-*.wav"
    print(f"{'file':24} {'secs':>6} {'RMS dBFS':>9} {'peak':>6} {'clip%':>6} {'range dB':>9} {'accent':>7}")
    for p in sorted(glob.glob(os.path.join(folder, pattern))):
        d = load(p)
        if not d:
            continue
        rms = math.sqrt(sum(x * x for x in d) / len(d)) or 1
        e = energies(d, 2205)      # 100 ms windows
        e2 = energies(d, 220)      # 10 ms windows
        rng = 10 * math.log10(max(q(e, .9), 1) / max(q(e, .1), 1))
        acc = q(e2, .95) / max(q(e2, .5), 1)
        clip = 100 * sum(1 for x in d if abs(x) >= 32000) / len(d)
        print(f"{os.path.basename(p):24} {len(d) / 22050:6.1f} {20 * math.log10(rms / 32768):9.1f} "
              f"{max(map(abs, d)):6} {clip:6.2f} {rng:9.1f} {acc:7.1f}")


main()
