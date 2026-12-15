# Organic speech: replay gate

Packet R2 (throughout the waves) of [organic-speech-implementation.md](organic-speech-implementation.md). `scripts/os-replay.ps1` records each configuration at seeds 201 and 202 for two days with `--record-run`, verifies it with `--verify-run`, and checks that three broken copies are refused: truncated (last line removed), reordered (two input or digest lines swapped; in a `TOWN-RUN-2` record, which has none, two choice rows), and foreign seed (the seed field of the header changed). It builds only under `D:\Temp\os-r2`. The table is written by the script; this prose is by hand.

## Result

- **Six of ten rows pass.** The three generated-town configurations (old, organic, organic with `--will net --learn bandit`) pass at both seeds: each record verifies, and each broken copy is refused with a reason (missing trailer, expected digest of a day, world hash mismatch). No configuration accepts a broken record.
- **Finding: `--record-run` ignores `--fixture`.** Both fixture configurations record the generated 30-person town, not the Missing Flour fixture (six people). The header carries the generated world hash, and the record is byte-identical to the generated organic control at the same seed (the script compares them). `--verify-run` accepts these records, because it replays the same wrong world, so "verify ok" on a fixture record shows only that the record is consistent with itself. The cause is in `crates/app-headless/src/main.rs`: `record_options_run` is taken for any `--speech organic` run before the fixture branch, and it calls `verify::drive` → `Session::new_without`, which never receives the fixture; `--fixture` is not among the option lines either. The fix is in app-headless (Rust), which this packet does not edit. Until then the fixture rows fail the gate, and the script exits non-zero.
- The broken copies are refused for the reasons that matter: a missing trailer for truncation, a digest or choice row out of place for reordering, and a world-hash mismatch for the foreign seed.

## Not checked

- Seeds other than 201 and 202, and runs longer than two days.
- Records with visitor inputs (`--script`), which carry `in` lines; the reordered copy here swaps digest lines only.
- `--resume` and save files; `--verify-record` on legacy decision records.
- Whether the fixture defect also affects `--speech old` with a fixture (not run).

<!-- os-replay:begin -->

Run 2026-12-14 23:00 UTC at commit e60abf4 with 135 changed paths in the tree; build ok after 0 retries. Two days, seeds 201 and 202, release build of `app-headless` only. Gate per row: recorded, verified, all three broken copies refused, and (fixture rows) the record differs from the generated control. **6 of 10 rows pass.**

| Configuration | Seed | World (header) | Final state | Verify ok | Truncated refused | Reordered refused | Foreign seed refused | Fixture taken | Gate |
|---|---|---|---|---|---|---|---|---|---|
| old (no organic options; the default speech path) | 201 | `e61b3280dc462d5e` | `a433e6e51bc16a9e` | yes | yes | yes | yes | n/a | pass |
| old (no organic options; the default speech path) | 202 | `ee7e084e6a9f5136` | `e743be4023e74cbf` | yes | yes | yes | yes | n/a | pass |
| organic | 201 | `e61b3280dc462d5e` | `6091753cb150bc62` | yes | yes | yes | yes | n/a | pass |
| organic | 202 | `ee7e084e6a9f5136` | `8904117cd5111f5f` | yes | yes | yes | yes | n/a | pass |
| organic + will net + learn bandit | 201 | `e61b3280dc462d5e` | `bc8c20bbe10e8061` | yes | yes | yes | yes | n/a | pass |
| organic + will net + learn bandit | 202 | `ee7e084e6a9f5136` | `cc56ff3db1e4c599` | yes | yes | yes | yes | n/a | pass |
| organic, fixture flour-no-player | 201 | `e61b3280dc462d5e` | `3a3e6f6b9a3b62b4` | yes | yes | yes | yes | NO (identical to the generated control) | **FAIL** |
| organic, fixture flour-no-player | 202 | `ee7e084e6a9f5136` | `9849eb8b88b857ec` | yes | yes | yes | yes | NO (identical to the generated control) | **FAIL** |
| organic, fixture flour-far-no-player | 201 | `e61b3280dc462d5e` | `3a3e6f6b9a3b62b4` | yes | yes | yes | yes | NO (identical to the generated control) | **FAIL** |
| organic, fixture flour-far-no-player | 202 | `ee7e084e6a9f5136` | `9849eb8b88b857ec` | yes | yes | yes | yes | NO (identical to the generated control) | **FAIL** |

Verifier messages (the first line of the refusal, or of the verified record):

| Configuration | Seed | Verify | Truncated | Reordered | Foreign seed |
|---|---|---|---|---|---|
| old | 201 | `verified run seed:201 size:96 people:30 days:2 world:e61b3280dc462d5e state:a433e6e51bc16a9e choices:188 digest:a3996ff9aff210a8 policy:town-rules-1` | `Error: Custom { kind: InvalidData, error: "line 190: missing run trailer" }` | `Error: Custom { kind: InvalidData, error: "line 2: choice row missing, reordered or substituted" }` | `Error: Custom { kind: InvalidData, error: "line 1: world hash does not match parameters" }` |
| old | 202 | `verified run seed:202 size:96 people:30 days:2 world:ee7e084e6a9f5136 state:e743be4023e74cbf choices:107 digest:1b5890743476d8fb policy:town-rules-1` | `Error: Custom { kind: InvalidData, error: "line 109: missing run trailer" }` | `Error: Custom { kind: InvalidData, error: "line 2: choice row missing, reordered or substituted" }` | `Error: Custom { kind: InvalidData, error: "line 1: world hash does not match parameters" }` |
| organic | 201 | `verified run seed:201 size:96 people:30 days:2 world:e61b3280dc462d5e state:6091753cb150bc62 choices:88 digest:390fdf607775702d policy:town-rules-1 options:on` | `Error: Custom { kind: InvalidData, error: "line 100: missing run trailer" }` | `Error: Custom { kind: InvalidData, error: "line 67: expected the digest of day 1, found day 2" }` | `Error: Custom { kind: InvalidData, error: "line 1: world hash does not match parameters" }` |
| organic | 202 | `verified run seed:202 size:96 people:30 days:2 world:ee7e084e6a9f5136 state:8904117cd5111f5f choices:33 digest:f4c9ce22c9702b80 policy:town-rules-1 options:on` | `Error: Custom { kind: InvalidData, error: "line 45: missing run trailer" }` | `Error: Custom { kind: InvalidData, error: "line 43: expected the digest of day 1, found day 2" }` | `Error: Custom { kind: InvalidData, error: "line 1: world hash does not match parameters" }` |
| organic-net-bandit | 201 | `verified run seed:201 size:96 people:30 days:2 world:e61b3280dc462d5e state:bc8c20bbe10e8061 choices:88 digest:f1755fed422673f4 policy:town-net-1/P64/bandit/max20/hash5f0d4652 options:on` | `Error: Custom { kind: InvalidData, error: "line 100: missing run trailer" }` | `Error: Custom { kind: InvalidData, error: "line 67: expected the digest of day 1, found day 2" }` | `Error: Custom { kind: InvalidData, error: "line 1: world hash does not match parameters" }` |
| organic-net-bandit | 202 | `verified run seed:202 size:96 people:30 days:2 world:ee7e084e6a9f5136 state:cc56ff3db1e4c599 choices:33 digest:aa209583f1c25d33 policy:town-net-1/P64/bandit/max20/hash5f0d4652 options:on` | `Error: Custom { kind: InvalidData, error: "line 45: missing run trailer" }` | `Error: Custom { kind: InvalidData, error: "line 43: expected the digest of day 1, found day 2" }` | `Error: Custom { kind: InvalidData, error: "line 1: world hash does not match parameters" }` |
| organic-flour-no-player | 201 | `verified run seed:201 size:96 people:30 days:2 world:e61b3280dc462d5e state:3a3e6f6b9a3b62b4 choices:88 digest:9527cddb04290f7f policy:town-rules-1 options:on` | `Error: Custom { kind: InvalidData, error: "line 100: missing run trailer" }` | `Error: Custom { kind: InvalidData, error: "line 67: expected the digest of day 1, found day 2" }` | `Error: Custom { kind: InvalidData, error: "line 1: world hash does not match parameters" }` |
| organic-flour-no-player | 202 | `verified run seed:202 size:96 people:30 days:2 world:ee7e084e6a9f5136 state:9849eb8b88b857ec choices:33 digest:e1832250ebaf59a1 policy:town-rules-1 options:on` | `Error: Custom { kind: InvalidData, error: "line 45: missing run trailer" }` | `Error: Custom { kind: InvalidData, error: "line 43: expected the digest of day 1, found day 2" }` | `Error: Custom { kind: InvalidData, error: "line 1: world hash does not match parameters" }` |
| organic-flour-far-no-player | 201 | `verified run seed:201 size:96 people:30 days:2 world:e61b3280dc462d5e state:3a3e6f6b9a3b62b4 choices:88 digest:9527cddb04290f7f policy:town-rules-1 options:on` | `Error: Custom { kind: InvalidData, error: "line 100: missing run trailer" }` | `Error: Custom { kind: InvalidData, error: "line 67: expected the digest of day 1, found day 2" }` | `Error: Custom { kind: InvalidData, error: "line 1: world hash does not match parameters" }` |
| organic-flour-far-no-player | 202 | `verified run seed:202 size:96 people:30 days:2 world:ee7e084e6a9f5136 state:9849eb8b88b857ec choices:33 digest:e1832250ebaf59a1 policy:town-rules-1 options:on` | `Error: Custom { kind: InvalidData, error: "line 45: missing run trailer" }` | `Error: Custom { kind: InvalidData, error: "line 43: expected the digest of day 1, found day 2" }` | `Error: Custom { kind: InvalidData, error: "line 1: world hash does not match parameters" }` |

Commands (record, then verify; the broken copies are verified with `--verify-run` on the copy):

```powershell
old seed 201
D:\Temp\os-r2\release\uknown-headless.exe --seed 201 --days 2 --record-run D:\Temp\os-r2\records\old-201.rec
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\old-201.rec
old seed 202
D:\Temp\os-r2\release\uknown-headless.exe --seed 202 --days 2 --record-run D:\Temp\os-r2\records\old-202.rec
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\old-202.rec
organic seed 201
D:\Temp\os-r2\release\uknown-headless.exe --seed 201 --days 2 --speech organic --living on --record-run D:\Temp\os-r2\records\organic-201.rec
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-201.rec
organic seed 202
D:\Temp\os-r2\release\uknown-headless.exe --seed 202 --days 2 --speech organic --living on --record-run D:\Temp\os-r2\records\organic-202.rec
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-202.rec
organic-net-bandit seed 201
D:\Temp\os-r2\release\uknown-headless.exe --seed 201 --days 2 --speech organic --living on --will net --learn bandit --record-run D:\Temp\os-r2\records\organic-net-bandit-201.rec
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-net-bandit-201.rec
organic-net-bandit seed 202
D:\Temp\os-r2\release\uknown-headless.exe --seed 202 --days 2 --speech organic --living on --will net --learn bandit --record-run D:\Temp\os-r2\records\organic-net-bandit-202.rec
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-net-bandit-202.rec
organic-flour-no-player seed 201
D:\Temp\os-r2\release\uknown-headless.exe --seed 201 --days 2 --speech organic --fixture flour-no-player --record-run D:\Temp\os-r2\records\organic-flour-no-player-201.rec
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-no-player-201.rec
organic-flour-no-player seed 202
D:\Temp\os-r2\release\uknown-headless.exe --seed 202 --days 2 --speech organic --fixture flour-no-player --record-run D:\Temp\os-r2\records\organic-flour-no-player-202.rec
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-no-player-202.rec
organic-flour-far-no-player seed 201
D:\Temp\os-r2\release\uknown-headless.exe --seed 201 --days 2 --speech organic --fixture flour-far-no-player --record-run D:\Temp\os-r2\records\organic-flour-far-no-player-201.rec
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-far-no-player-201.rec
organic-flour-far-no-player seed 202
D:\Temp\os-r2\release\uknown-headless.exe --seed 202 --days 2 --speech organic --fixture flour-far-no-player --record-run D:\Temp\os-r2\records\organic-flour-far-no-player-202.rec
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-far-no-player-202.rec

# old seed 201 truncated: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\old-201-truncated.rec
# old seed 201 reordered: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\old-201-reordered.rec
# old seed 201 foreign seed: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\old-201-foreign-seed.rec
# old seed 202 truncated: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\old-202-truncated.rec
# old seed 202 reordered: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\old-202-reordered.rec
# old seed 202 foreign seed: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\old-202-foreign-seed.rec
# organic seed 201 truncated: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-201-truncated.rec
# organic seed 201 reordered: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-201-reordered.rec
# organic seed 201 foreign seed: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-201-foreign-seed.rec
# organic seed 202 truncated: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-202-truncated.rec
# organic seed 202 reordered: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-202-reordered.rec
# organic seed 202 foreign seed: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-202-foreign-seed.rec
# organic-net-bandit seed 201 truncated: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-net-bandit-201-truncated.rec
# organic-net-bandit seed 201 reordered: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-net-bandit-201-reordered.rec
# organic-net-bandit seed 201 foreign seed: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-net-bandit-201-foreign-seed.rec
# organic-net-bandit seed 202 truncated: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-net-bandit-202-truncated.rec
# organic-net-bandit seed 202 reordered: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-net-bandit-202-reordered.rec
# organic-net-bandit seed 202 foreign seed: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-net-bandit-202-foreign-seed.rec
# organic-flour-no-player seed 201 truncated: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-no-player-201-truncated.rec
# organic-flour-no-player seed 201 reordered: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-no-player-201-reordered.rec
# organic-flour-no-player seed 201 foreign seed: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-no-player-201-foreign-seed.rec
# organic-flour-no-player seed 202 truncated: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-no-player-202-truncated.rec
# organic-flour-no-player seed 202 reordered: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-no-player-202-reordered.rec
# organic-flour-no-player seed 202 foreign seed: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-no-player-202-foreign-seed.rec
# organic-flour-far-no-player seed 201 truncated: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-far-no-player-201-truncated.rec
# organic-flour-far-no-player seed 201 reordered: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-far-no-player-201-reordered.rec
# organic-flour-far-no-player seed 201 foreign seed: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-far-no-player-201-foreign-seed.rec
# organic-flour-far-no-player seed 202 truncated: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-far-no-player-202-truncated.rec
# organic-flour-far-no-player seed 202 reordered: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-far-no-player-202-reordered.rec
# organic-flour-far-no-player seed 202 foreign seed: exit 1
D:\Temp\os-r2\release\uknown-headless.exe --verify-run D:\Temp\os-r2\records\organic-flour-far-no-player-202-foreign-seed.rec
```

<!-- os-replay:end -->
