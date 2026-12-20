# Tools

Run from the root: `pwsh -NoProfile -File scripts/X.ps1`, `python -I scripts/X.py` (standard library only). A build target lies outside the checkout, off C:, with 3 GB free. Exit 0 ok, 1 failure, 2 bad use. Builds wait for the owner's order ([docs/plan.md](plan.md)).

## Checks

| Tool | What it does and how it is called |
|---|---|
| `gate.ps1` | The check. `-Fast [-Base REF]`: tests and clippy of the crates changed against REF (default `main`), and `lingua-bench --check` if `crates/lingua` changed. `-Full [-Sequential]`: the whole workspace, doc tests, clippy, `lingua-bench --check`. `-Measure [-Days 30] [-Save FILE] [-Compare FILE]`: release headless run, seeds 1 to 5, one Markdown table. Also `-Target`, `-Log`, `-Evidence`. |
| `finish.ps1 -Target DIR` | The closing check as a resumable list, ending with release builds and sizes. Options: see the header of the script. |
| `validate-refactor.ps1 -Target DIR -Logs DIR` | One window under a mutex, 70 percent of the processors, 2 Cargo jobs: `gate -Full -Sequential`, `compare-gate.py`, probe build check, `talk-tui` tests, release builds, both dialogue suites, reference-step replay, native mouse test. Evidence in `<Logs>`. |
| `compare-gate.py BASELINE RESULTS` | Classes a gate outcome TSV against `fixtures/gate-baseline.txt`: still failing, passing, unobserved, new. |
| `golden-diff.py [paths]` | After `UPDATE_GOLDEN=1`: each changed golden line must equal its old line once hashes, versions and token forms are masked (default `golden golden/ui`). |
| `same_run.ps1 -Old X -New Y` | Shows two builds (`uknown-headless.exe` or repositories) do the same: per seed (`-Seeds`, `-Days 30`) compares events, said lines, chronicle and output, hashes cut; `-ExactState` adds the world and final hashes. |
| `docs-check.py` | Checks the document set, the size limits and every reference to a document or anchor (decision 300). |
| `size.sh` | Builds both release binaries, prints sizes, warns when the game exceeds 500,000 bytes. |
| `hooks/pre-commit` | Refuses staged conflict markers (`core.hooksPath scripts/hooks`). |

## Dialogue tools

The engine is `uknown-headless chat --serve`: commands in, tab-separated rows ending in `done` out. Fixtures: `fixtures/dialogs/`.

| Tool | What it does and how it is called |
|---|---|
| `check-talk.py --engine EXE --out NEW_DIR` | Replays fixed conversations: the fifty by default, `--complex` the fifty complex inputs, `--suite exchange` the exchange controls; `--cases ID...`; writes `replies.txt`, a TSV and `summary.txt`. `--lint-attrs` lists directives without polarity or tense. |
| `dialogue-campaign.py` | `freeze --manifest PATH` builds the 1,000-session manifest from `fixtures/dialogs/campaign.json`. `run --manifest PATH --engine EXE --out NEW_DIR [--state-digests] [--replay-from RUN] [--focus-first] [--budget-seconds N]` plays it (exit 2: partial). |
| `analyze-dialogue-campaign.py` | `--manifest PATH --run RUN --out REPORT [--compare OTHER] [--blind-count N --blind-key FILE]`: indexes a run, pairs two. |
| `gen-matrix.py` | A 384-line matrix (act, family, tense, person): `--out FILE` writes it, `--score TRANSCRIPT` classes replies (blind, unknown, answer), `--compare OLD NEW` lists cells that got worse. |
| `generate-cases.py` | `generate --seed N --count M --out FILE` writes cases with an oracle; `check CASES TRACE` lists broken assertions. |
| `turn-trace.py` | `--engine EXE [--setup CMD]... (--say TEXT... \| --file PATH)`: one dialogue, one JSON record per turn. |
| `trace-compare.py OLD NEW [--json OUT]` | Compares two traces by meaning; worst class per turn: MISSING, EFFECT, ROLE, MEANING, RECEIPT, FIELD, WORDING, SAME; exit 0 only if all are SAME or WORDING. |
| `check-owner.py DIALOGUE EXPECT` | Checks a lab dialogue against expectation rows. |
| `chat-corpus.py --corpus baseline\|dev --out FILE` | Plays corpus lines through the probe, classes the answers. |
| `uknown-headless dialogs` | `--suite FILE [--profile P[,P2]] [--out DIR] [--only NAME] [--verify]` plays a scenario file; `--compare A B` (two transcripts, or two profiles with `--suite`); `--sample N [--seed S] [--from FILES] [--key FILE]` writes blind exchanges; `--generate --intents FILE [--n N] [--seed S] [--profile P] [--sample N] [--verify]` runs the organic lab. |
| `test_*.py` | Tests of the dialogue tools (`python -I`). |
| `mcl-check.py LEGEND EXAMPLES [--write]` | Checks `languages/mcl-examples.txt` against the legend; `--write` rewrites it canonically. |
| `talk.ps1 [-Scene FILE] [-Fake]` | Builds the engine and `tools/talk-tui` (terminal chat; `talk.conf` and saved talks go to the current directory), runs it; `-Fake`: no engine. |
| `tools/peel-probe` | Writes each line's class, its core once the words of talk are peeled, and the class after (`measure.py --exe PATH`, `measure-all.ps1`, `fill.py DIR`). |

## Game tools

| Tool | What it does and how it is called |
|---|---|
| `probe.ps1` | Client of the probe below. `-Start` builds with the `probe` feature and starts the game; `-NoWindow`; `-GameArgs "..."`; `-Command c1 c2` or `-File PATH` (a command per line, `#` comments); `-TimeoutSec`; `-Stop`. `-Target` and `-Port` default per checkout: main `D:\Temp\lw-probe-client`, 47110; a worktree its own. |
| `acceptance.ps1` | The twelve clauses of "Done when" in `docs/gameplay.md`, each through the probe: PASS, FAIL or OWNER (no probe can see it); exit 1 on a FAIL. |
| `launch.ps1`, `launch.cmd` | A console window that sets the start (profile, seed, scenario, speech, minds, features), then builds (B) or launches (L); settings in `%LOCALAPPDATA%\uknown\launcher.json`; `-Print`, `-Run`, `-Set`. |
| `train-weights.ps1 -Out DIR [-Target DIR]` | Weights for seeds 1 to 5 (trained on logs of seeds 1 to 100) in `<Out>\weights-s1.txt` to `s5.txt`; use with `--will net --weights FILE`. |

## Worktrees and bookkeeping

| Tool | What it does and how it is called |
|---|---|
| `slot.ps1 TARGET [--keep-affinity] PROGRAM ARGS...` | One heavy command at a time (a mutex); sets `CARGO_TARGET_DIR`, 12 jobs and test threads, at most 80 percent of the processors. Refuses with `UPDATE_GOLDEN` set. |
| `merge-worker.ps1 -Branch B -Message M [-Test CRATE,...\|full] [-Target DIR]` | Merges a branch with `--no-ff` after the identity check of `~\.codex\scripts\repo-check.ps1` (required); tests the named crates (`lingua` adds `town`) or runs `gate.ps1 -Full`. Stops on a conflict, keeping branch and worktree. `-CleanOnly -WorkerPath PATH` removes that clean worktree (`worker-checkout.ps1`, test `test-worker-checkout.ps1`). Exit 1 conflict, 2 tests failed, 3 branch not merged. |
| `ready.py [--check] [--waves] [--graph FILE]` | Reads `docs/packets.tsv`: percent, ready set, critical path; `--check` fails on a cycle or missing need; `--graph FILE` writes a Mermaid graph. |
| `concat.py` | Writes `concat.txt` and `concat.zip`, a text export of the repository, at the root (ignored by git). |
| `session-cost.py` | Reports the token cost of a build; unused while cost figures are set aside (decision 34). |

## Profiles

A profile is a bundle of options that gives defaults only: an option given by hand wins. The game starts as `full` (decision 51), except under `--demo` (`dev`); `uknown-headless` starts as `dev` (`crates/town/src/profile.rs`).

| Profile | Adds | For |
|---|---|---|
| `full` | `--living on --speech organic --affect on --will net --learn bandit --memory on --nested on --leader neurotic --organic all`; game: `--attention on` | the game |
| `dev` | nothing | pins, goldens |
| `dev-talk` `dev-economy` `dev-leader` `dev-mind` | the living world plus: organic speech with `--speech-metrics`; `--speech old --leader off`; `--leader neurotic --state`; `--will net --learn bandit --state --person-reward` | speech, ledger and food, chain and tasks, minds |
| `dev-fast` | `full` without `--will net`, `--learn`, `--memory` and `--organic`; attention on in both binaries | quick iteration |

Off in `full`: `--lingua-choose`, `--weights`, `--council`, acts, groups, the measurement options. To add one: a `Profile` in `PROFILES`, a row here, its name in the tests of `profile.rs` and `crates/app-headless/tests/profile.rs` (`full` is pinned in `golden/profile-full.txt`).

## Probe

The probe drives the game as text over TCP on `127.0.0.1`, built only with the `probe` feature. With `--no-window` time moves only inside commands: one seed, options and commands give one answer. `--probe-log PATH` records accepted commands for replay.

A request is one UTF-8 line; a response ends in one `end` line; an error is `err <reason>`. State lines are `key k=v`, values with spaces quoted. A talk menu shows as `focus part=world`: `close` it.

| Command | Does |
|---|---|
| `state` `look` `inventory` `journal` `requests` `examine` | read the game, what is in sight, holdings, journal, requests and leader tasks, what lies on nearby tables |
| `walk n\|s\|e\|w [tiles=N]` `goto PLACE\|KIND\|board\|X,Y` `face DIR` | move |
| `act [NAME]` `grant axe` `close` | act on what is in reach (`look fell pick open close sleep sit drink warm put take`); an axe (probe aid); Escape until the world has the keys |
| `key NAME [frames=N]` `type TEXT` `say TEXT` `call TEXT` `whisper NAME TEXT` | keys (`T` opens the chat box, `Z` sends); chat (a leading `/` goes through the typed parser: `/to NAME`, `/w`, `/c`, `/s`) |
| `wait minutes=N\|frames=N\|reply secs=N` `step frames=N` | advance time; `wait reply` stops at the first line to the player |
| `hover` `click` `rclick` (`tile=X,Y` or `at=PX,PY`) `choose N` `drag item=NAME to=figure\|world` | the mouse |
| `speech [n=N]` `research id=N` `shot PATH` | perceived speech; a research item (`--research`); a picture, last resort |

`state` prints one line per fact: `time` (the calendar starts at day 61), `player`, `focus` (`world`, `book`, `chat`, `line`), `hover`, `menu`, `object` and `action`, `board` and `paper`, `terrain`, `project`, `task`, `audible`, `person`, `thing`, `line` (`src=heard|overheard`), `toast`, `card`, `input`; with organic speech `speech` and `bubble`; with `--research` also `emit` and `delivery`. The player view never prints a line the player did not perceive, nor an internal person id.
