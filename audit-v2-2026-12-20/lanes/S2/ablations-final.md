# S2 ablations, final table (ref binary sha 0a05dc6cece6..., profile full, seed 1, 95 cases = 89 fixture cases + 6 Wina states)

Baseline: `runs/ref/decisive-full-dev/full-s1`. Each row compares one ablation with the baseline on the same 95 cases. 'Applies' = cases with a procedural reader (turn or composition) in the baseline (16 of 95), except where the switch is global.

| switch (ablation) | what it does, source | applies (of 95) | reader changed | reply changed | MCL graph changed | examples (case ids) |
|---|---|---|---|---|---|---|
| A0-families-legacy | command chatlab/command.rs:286 (/families); mode read answers modes.rs:80 (Mode::Legacy) | 16 (procedural) / 95 (global) | 0 (none) | 10 (B11, B12, B13, T01a, T01b, T01c, MP01a, MP01b) | 0 | reply: B11, B12, B13, T01a, T01b, T01c, MP01a, MP01b; reader: none |
| A1-turns-off | no read of organic.turns found (set only at app-headless save.rs:1248, 1279); not wired | 0 (not wired) | 0 (none) | 0 (none) | 0 | reply: none; reader: none |
| A2-grammar-off | town speech/interpret.rs:668, 677 (organic.grammar); speech.rs:2571 | 16 | 10 (B11, B12, B13, W02, T01a) | 7 (B09, B12, T05, T09a, T09b, MP02a, MP02b) | 2 | reply: B09, B12, T05, T09a, T09b, MP02a, MP02b; reader: B11, B12, B13, W02, T01a |
| A3-intent-off | town speech/interpret.rs:668 (organic.intent); speech.rs:2571; answers/own.rs:326 | 16 | 10 (B11, B12, B13, W02, T01a) | 16 (B09, B11, B12, B13, T01a, T01b, T01c, T05) | 2 | reply: B09, B11, B12, B13, T01a, T01b, T01c, T05; reader: B11, B12, B13, W02, T01a |
| A4-worldgraph-off | town speech.rs:2168, 2174, 2304; lingua worldread.rs:50 | 16 | 1 (W12) | 16 (S07, S09, S12, C06, W12, T15a, T15b, MP10a) | 0 | reply: S07, S09, S12, C06, W12, T15a, T15b, MP10a; reader: W12 |
| A5-peel-off | town features.rs:60 only; no read of organic.peel found (reply.rs:206 is a comment); not wired | 0 (not wired) | 0 (none) | 0 (none) | 0 | reply: none; reader: none |
| A6-native-vocab-off | town speech.rs:1359 (organic.native_vocab) | 16 | 0 (none) | 5 (B01, B02, B03, MP07a, MP07b) | 0 | reply: B01, B02, B03, MP07a, MP07b; reader: none |
| A7-ladder-off | town answers/place.rs:463, 494, 505 (ladder argument; caller not traced) | 16 | 0 (none) | 7 (B10, X12, T02a, T02b, MP01a, MP01b, MP15) | 0 | reply: B10, X12, T02a, T02b, MP01a, MP01b, MP15; reader: none |
| A8-repair-off | town speech/interpret.rs:664-670 (repair argument of select_turn) | 16 | 0 (none) | 17 (S01, S02, S03, S06, S08, C05, C07, C11) | 0 | reply: S01, S02, S03, S06, S08, C05, C07, C11; reader: none |
| A9-frame-only-env | lingua speech.rs:29 (UKNOWN_FRAME_ONLY, not a switch) | 16 (procedural) / 95 (global) | 2 (T01a, MP14a) | 7 (B09, T05, T09b, WINA-1, WINA-2, WINA-3, WINA-5) | 0 | reply: B09, T05, T09b, WINA-1, WINA-2, WINA-3, WINA-5; reader: T01a, MP14a |

## Why zero or unexpected
- `turns` (A1): the switch is set and saved but no reader reads it; 0 of 95 changed. Not wired, so the legacy share cannot depend on it.
- `peel` (A5): `Organic.peel` is set (features.rs:60) but not read on the reading path; 0 of 95 changed. Not wired.
- `families` (the lead's name): not an organic switch (the Organic NAMES list has no `families` or `composition`). The closest control is `/families all=legacy` (A0): reader labels unchanged (0), replies changed in 10 cases, so the answer modes, not the reader, carry it.
- `composition`: no switch exists; not ablated.
- A9 (frame-only env) is an environment variable, not a switch; it changes 2 readers and 7 replies.

Summary files: `lanes/S2/a4/ablations/<A>/summary.txt` (counts, changed case lists). Raw transcripts: `lanes/S2/a4/ablations/<A>/out/ref/<A>/full-s1/`.
