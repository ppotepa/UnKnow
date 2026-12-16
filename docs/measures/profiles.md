# Profiles measured: `full` against `dev` with the same living world and speech

Date 2026-12-16. Release headless build (`D:\Temp\w-profile`), 30 days, 30 people, seeds 1 to 5, one run at a time. Arm FULL is `--profile full --speech-metrics`. Arm DEV is `--profile dev --living on --speech organic --speech-metrics`, that is `full` without the net, the bandit, memory, nested and the leader. Outputs in `D:\Temp\w-profile\runs`, not committed.

## Per seed

| Seed | Arm | Talks | Quarrels | Lines said | Requests (share of lines, per mille) | Hungry median (of 30) | Wall time (s) |
|---|---|---|---|---|---|---|---|
| 1 | full | 1668 | 209 | 2387 | 5 | 0 | 25.4 |
| 1 | dev | 1606 | 210 | 2644 | 44 | 0 | 25.4 |
| 2 | full | 1317 | 192 | 2373 | 3 | 0 | 23.8 |
| 2 | dev | 1210 | 189 | 2873 | 84 | 0 | 26.6 |
| 3 | full | 1713 | 120 | 2452 | 5 | 0 | 25.0 |
| 3 | dev | 1675 | 120 | 2771 | 83 | 0 | 26.9 |
| 4 | full | 1295 | 409 | 2090 | 4 | 0 | 20.9 |
| 4 | dev | 1257 | 408 | 2538 | 45 | 0 | 21.7 |
| 5 | full | 1139 | 187 | 2305 | 5 | 0 | 20.6 |
| 5 | dev | 1098 | 168 | 2587 | 59 | 0 | 21.7 |

Every run ends `living: reconcile ok`. No one is hungry on any day of any run (hungry maximum 0 as well as the median), in both arms.

## What it says

- Health holds: the hungry median is 0 of 30 on all five seeds, as in the dev arm. `full` does not break hunger.
- Talks and quarrels are within a few percent of the dev arm (talks 1.5 to 8.5 percent higher in full, quarrels equal but seed 5, 187 against 168).
- Lines said fall by 7 to 18 percent (2090 to 2452 against 2538 to 2873), and requests nearly vanish: 3 to 5 per mille of the lines against 44 to 84 (about 8 to 12 requests a run against 114 to 241).
- Wall time is the same or a little lower (20.6 to 25.4 s against 21.7 to 26.9 s): fewer lines to compose make up for what the net costs in the headless run.

## Which feature does it (bisect by flags)

Seeds 1 and 2, 30 days, dev arm plus one option at a time (lines, request share per mille):

| Option added to the dev arm | Seed 1 | Seed 2 |
|---|---|---|
| none (the dev arm) | 2644, 44 | 2873, 84 |
| `--will net --learn bandit` | 2376, 5 | 2357, 3 |
| `--will net` alone | 2454, 5 | 2442, 3 |
| `--learn bandit` alone | 2644, 44 | 2873, 84 |
| `--memory on` | 2639, 44 | 2862, 84 |
| `--nested on` | 2644, 44 | 2873, 84 |
| `--leader neurotic` | 2636, 44 | 2848, 83 |

The drop in lines and in requests is the net (`--will net`): with the net choosing, the residents ask for things far less often. The bandit adds a further 3 to 8 percent fewer lines when the net is on, and alone changes nothing (it needs the net). Memory, nested and the leader change the hash and the lines by under 1 percent. `--nested on` moves the state hash (it notes chains) but not a count here. This is a finding about the net, which 7S4 and 7S8 reported as no reward change beyond noise; it was not looked at here, and the owner may want to judge whether so few requests is the game he wants.

## Game timings (release, one machine)

- Draw bench (`cargo test -p app-game --release draw_bench -- --ignored --nocapture`): 288 to 368 microseconds a frame (three rounds: 368, 299, 289). Drawing does not depend on the profile.
- Step bench (`step_bench`, 20,000 game steps after 3,000 of warm-up, the town of 16 on seed 1, two rounds each, dev first): mean 32.5 and 37.1 microseconds with dev, 30.4 and 30.0 with full; median 4 in both; p99 206 and 213 with dev, 234 and 227 with full; worst 23 to 29 ms with dev, 24 to 26 ms with full. Nearly every step does nothing; the worst step is the once-a-minute tick of the town. In the game the net adds a slice to the tick in the p99 (about 10 percent) but not to the mean: attention skips about 30 percent of the far residents' turns, which pays for it. The net's 1.6 times on a tick shows in the tail of the steps, not in a frame: the worst step stays about 25 ms, far under the 1,000 ms a minute of game time takes at the normal pace.
