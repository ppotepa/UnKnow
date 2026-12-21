# G7 re-measure (Y2): typed shortage line to the leader, and errand goods

Date: 2026-12-20. Measurer Y2. Binary: `F:/Build/uknown-lingua/fix/main/debug/uknown-headless.exe`, not rebuilt; its chronicle prints `headless build:c4ec30862ba436f0`. No repository file edited. Every process ran alone, under `timeout 300`; none left running (checked). `TEMP`/`TMP` = `F:/Build/uknown-lingua/fix/Y2/tmp` (process temp, created for this run). All outputs are under `Y2/transcripts/`; scripts under `Y2/scripts/`.

## 1. Which audit scripts the current binary can run

The current binary has `uknown-headless chat --script FILE` (usage: `chat [--scene FILE] [--memdir DIR] --script FILE`). It has no `/chainwatch` and no `/inject` (`/help` lists neither). The audit's `/leader`, `/knows`, `/wait`, `/hunger`, `/trait`, `/time`, `/mem` still exist.

All 66 audit scripts (`audit-v2/lanes/S3/sessions/rigs/seed1`, `.../seed2`, `sessions/ov` s1-s3) were run as-is. Summary: `Y2/transcripts/audit-scripts/summary.tsv`, outputs `Y2/transcripts/audit-scripts/*.out`.

| Result | Count | Cause |
|---|---|---|
| exit 0 | 14 (seeds 1 and 2: M2, M3, M4, M6 variants) | none of the refused commands used |
| exit 1 | 52 | `error: unknown command /chainwatch` (42 scripts) and `/inject` (27 scripts); 4 M5 scripts also `error: nobody is named "smith"` on `/mem smith` |

So the audit's OB pair and OV-path pair cannot be run as written. Run with the `/chainwatch` lines removed (the audit's own "release" method, `CLOSING-INPUTS.md` §2), the OB pair exits 0 on both seeds (`Y2/transcripts/chatlab-ob-{a,b}-nochainwatch-s{1,2}.out`). Its replies differ: seed 1 has 13 differing lines, including `Wina: What is a leader?` only in b; seed 2 has 6 differing lines. The chat lab shows no leader state, so the leader is not measured there.

## 2. What ran for G7

The chat lab has no leader view. Its `/help` has no task, board or leader-picture command, and `/digest` gives only tick and two hashes. The only observable leader state in this binary is the **main headless run** with `--leader neurotic --state --log`: `SNAP LEADER` (holder, tasks, open, taken, done, stores (coins), tax, carried) and `SNAP STATE` (true food, and a "believed" column that is the board reader's, not the leader's) each morning. The chronicle does not name a task's measure, so "Food task" is not observed directly; only task counts are.

Arms per seed (1 and 2): **test** = a typed shortage line to the resident Smith's day ("There is no bread in the town. Tell the leader."); **control** = the same line with no shortage ("The weather is fine today. Tell the leader."); **posfood** = `--without food` at day 0, the control line (a true store change, the positive control). Run 1: 4 days. Run 2: 10 days.

| Command (cwd `Y2`, env as above) | Seed | Exit | Lines that matter |
|---|---|---|---|
| `$B --seed S --profile full --leader neurotic --days 4 --script scripts/g7-test-s.txt --log transcripts/g7-main-test-sS.log --state` | 1 | 0 | d62 `LEADER tasks:1 open:1 taken:0 stores:10 tax:0`; d63 `tasks:1 open:0 taken:1`; `state hash 5b3f68800a97c281` |
| same, `g7-control-s.txt` | 1 | 0 | identical to test (chronicle: 0 differing lines); `state hash 5b3f68800a97c281` |
| same, `--without food`, `g7-control-s.txt` (`g7-main-posfood-s1.log`) | 1 | 0 | d61 `tasks:1 tax:2`; d62 `tasks:2 stores:24 tax:4`; `true food:50` then `0`; `state hash 25e8589d65f1ed1b` |
| test, seed 2 | 2 | 0 | d62 `tasks:1 open:1 stores:13`; d63 `taken:1 stores:19`; `state hash f9dd910978665b46` |
| control, seed 2 | 2 | 0 | identical to test; `state hash f9dd910978665b46` |
| posfood, seed 2 | 2 | 0 | d61 `tasks:1 tax:2`; d62 `tasks:2 tax:4`; `true food:0` from d62; `state hash f2f67f24b6ed41a4` |
| 10 days, `--days 10 --script scripts/g7-long-{test,control}-sS.txt` | 1, 2 | 0, 0 | test = control: chronicle 0 differing lines on both seeds; `state hash 2bd3a1b9e8dfe36b` (s1), `d648b3fff70ece86` (s2) |
| 10 days, posfood, `--without food` | 1 | 0 | d63 `tasks:2 tax:6`; d65 `tasks:3 tax:10`; d67 `tasks:4 open:1 taken:1 done:0 carried:0`; d69 `tasks:5 taken:1 done:0 stores:341`; `true food:0` d62 to d69 |
| 10 days, posfood, `--without food` | 2 | 0 | d67 `tasks:4 open:1 taken:1 done:0`; d69 `tasks:5 open:1 taken:0 done:0 stores:328`; `true food:0` d62 to d69 |
| Chat lab, `scripts/g7-chatlab-{test,control}-s{1,2}.chat` (`/seed`, `/profile full`, `/leader neurotic`, `/add smith at 3`, the line, `/digest` and `/wait next day` three times) | 1, 2 | 0 | no leader line in any output; `town_hash` differs test vs control on every `/digest` (seed 1: 4 of 4; seed 2: 4 of 4); `world_hash` equal; the residents' replies equal (12 differing lines, all echo and hash lines) |

## 3. Verdicts

1. **Does a told shortage reach the leader?** **No, observed on this binary, main headless path only.** On both seeds, 4-day and 10-day runs, the leader's counters and the whole chronicle are identical with the shortage line and with the control line (0 differing lines). The positive control moves the leader on both seeds (tax 0 to 10, extra tasks, stores rise), so the store-to-leader path is observable and the typed line is not on it. Two seeds, one run each: a narrow result. The chat-lab town hash does change with the line, so the line does reach the town's own state somewhere; the leader is not observable in the chat lab. **Not measured** for the chat lab.
2. **Does a Food task or report appear after the typed line?** **No additional task** on either seed in either length (the counts match the control). The task's measure is not printed, so "no Food task" is inferred from equal counts, not seen. The same single task appears in test and control, so it is not the shortage's.
3. **Errand goods.** **Not measured directly.** The `carried:0` field stayed 0 in every snapshot of every arm (2 seeds). In the positive arm a Food task was taken (day 67) and the true food stayed 0 to day 69 on both seeds, with `done:0`. That fits the audit's reading (errands carry no goods, `CLOSING-INPUTS.md` §5 item 3), but the log has no errand-goods field, so it is consistent with, not proof of, that reading. A unit test or a longer run with a field for errand goods would settle it. **Not measured.**

## 4. What could not be run, and why

- The audit's `/chainwatch`, `/inject` and `OV-path` pairs: not in this binary (section 1). **Not measured on this binary.**
- The chat-lab leader view: none exists in this binary. **Not measured.**
- `--events PATH` (listed in `--help`): wrote no file in two attempts (`Y2/transcripts/g7-events-posfood-s1.out`). **Not used.**
- Seeds 3 and up, and profiles other than `full`: not run.
- The `STATE` "believed" column stayed at 100 in every arm, even the positive one, so it is not a measure of the leader's picture. Only `LEADER` counters were used.

## 5. Commands to repeat

```
cd E:/uknown-lingua-evidence/fix-2026-12-20/Y2
export TEMP=F:/Build/uknown-lingua/fix/Y2/tmp TMP=F:/Build/uknown-lingua/fix/Y2/tmp
B=F:/Build/uknown-lingua/fix/main/debug/uknown-headless.exe
# main headless, 4 days: arms test | control | posfood (posfood uses --without food and g7-control-s.txt)
$B --seed 1 --profile full --leader neurotic --days 4 --script scripts/g7-test-s.txt --log transcripts/g7-main-test-s1.log --state > transcripts/g7-main-test-s1.out 2>&1
$B --seed 1 --profile full --leader neurotic --without food --days 4 --script scripts/g7-control-s.txt --log transcripts/g7-main-posfood-s1.log --state > transcripts/g7-main-posfood-s1.out 2>&1
# 10 days: same with scripts/g7-long-{test,control}-s.txt and --days 10
# chat lab arms
$B chat --script scripts/g7-chatlab-test-s1.chat > transcripts/chatlab-g7-chatlab-test-s1.out 2>&1
# audit scripts (all 66): see transcripts/audit-scripts/summary.tsv for the exit codes
# read: grep "SNAP LEADER" transcripts/g7-main-*.log ; grep "SNAP STATE" ... ; diff the two chronicles with the #N numbers stripped
```
