"""Brightness and busyness of rendered music (needs numpy): the spectral centroid, the share of energy
above 2 kHz and 4 kHz (the band that tires the ear), note onsets a second, the share of quiet
(below -45 dBFS) 46 ms windows, and the crest factor.

    python -I .claude/skills/music-listen/spectrum.py D:/Build/music-wav-NEW "game-*.wav"

Targets for background music (owner, 2026-12-16): above 2 kHz at most 5 % of the energy in a calm
theme; a lead at most 2.5 onsets a second.
"""
import sys, glob, os, wave
import numpy as np
d, pat = sys.argv[1], sys.argv[2]
print(f"{'file':24} {'cent Hz':>7} {'>2k %':>6} {'>4k %':>6} {'ons/s':>6} {'quiet%':>6} {'crest':>6} {'flat':>5}")
for f in sorted(glob.glob(os.path.join(d, pat))):
    w = wave.open(f); r = w.getframerate(); x = np.frombuffer(w.readframes(w.getnframes()), dtype=np.int16).astype(np.float64) / 32768.0
    n = 1024; hop = 512
    win = np.hanning(n)
    frames = np.lib.stride_tricks.sliding_window_view(x, n)[::hop] * win
    S = np.abs(np.fft.rfft(frames, axis=1)) ** 2
    fr = np.fft.rfftfreq(n, 1 / r)
    tot = S.sum()
    cent = (S.sum(0) * fr).sum() / tot
    hi2 = S[:, fr >= 2000].sum() / tot * 100
    hi4 = S[:, fr >= 4000].sum() / tot * 100
    # onsets: positive spectral flux peaks
    mag = np.sqrt(S); flux = np.maximum(mag[1:] - mag[:-1], 0).sum(1)
    thr = np.median(flux) + 1.5 * flux.std()
    pk = (flux[1:-1] > thr) & (flux[1:-1] >= flux[:-2]) & (flux[1:-1] > flux[2:])
    ons = pk.sum() / (len(x) / r)
    e = frames.var(1); db = 10 * np.log10(e + 1e-12)
    quiet = (db < -45).mean() * 100
    crest = 20 * np.log10(np.abs(x).max() / np.sqrt((x ** 2).mean()))
    # spectral flatness (noise-likeness), mean over frames with energy
    Sm = S[e > 1e-6] + 1e-12
    flat = (np.exp(np.log(Sm).mean(1)) / Sm.mean(1)).mean()
    print(f"{os.path.basename(f):24} {cent:7.0f} {hi2:6.1f} {hi4:6.1f} {ons:6.1f} {quiet:6.1f} {crest:6.1f} {flat:5.2f}")
