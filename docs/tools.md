# Tools

Run from the repository root: `pwsh -NoProfile -File scripts/X.ps1`, `python -I scripts/X.py` (standard library only). A build target lies outside the checkout, off C:, with 3 GB free. Exit codes: 0 ok, 1 failure, 2 bad use. Builds wait for the owner's order ([docs/plan.md](plan.md)).

## Checks

| Tool | What it does and how it is called |
|---|---|
| `gate.ps1` | The check. `-Fast [-Base REF]`: tests and clippy of the crates changed against REF (default `main`), plus `lingua-bench --check` when `crates/lingua` changed. `-Full [-Sequential]`: the whole workspace, doc tests, clippy, `lingua-bench --check`. `-Measure [-Days 30] [-Save FILE] [-Compare FILE]`: release headless run, seeds 1 to 5, one Markdown table. Also `-Target DIR`, `-Log FILE` (default `<target>\gate-last.log`), `-Evidence FILE` (outcome TSV). |
| `finish.ps1 -Target DIR` | The closing check as a resumable list: check, clippy, tests, doc tests, `lingua-bench`, release builds and sizes. `-From`, `-Only STEP`, `-List`, `-Evidence DIR`. The post-run steps (`check-talk`, `cases-*`, `probe-native`, `campaign-*`) run only with `-Only`. |
| `validate-refactor.ps1 -Target DIR -Logs DIR` | One window under a mutex, 70 percent of the processors, 2 Cargo jobs: `gate -Full -Sequential`, `compare-gate.py`, probe and `talk-tui` tests, release builds, both dialogue suites, reference-step replay, native mouse test. Evidence in `<Logs>`. |
| `compare-gate.py BASELINE RESULTS` | Classes a gate outcome TSV against the historical failures in `fixtures/gate-baseline.txt`: still failing, passing, unobserved, new. |
| `golden-diff.py [paths]` | After `UPDATE_GOLDEN=1`: each changed golden line must equal its old line once hashes, version numbers and token forms are masked (default `golden golden/ui`). |
| `same_run.ps1 -Old X -New Y` | Shows two builds do the same things; X, Y are built `uknown-headless.exe` or repositories. Per seed (`-Seeds`, `-Days 30`) compares events, said lines, chronicle and output, 16-digit hashes cut; `-ExactState` adds the world and final hashes. |
| `size.sh` | Builds both release binaries, prints sizes, warns above 500,000 bytes for the game. |
| `hooks/pre-commit` | Refuses staged conflict markers (`git config core.hooksPath scripts/hooks`). |

## Dialogue tools

The engine is `uknown-headless chat --serve`: commands in, frames of tab-separated rows ending in `done` out. Fixtures: `fixtures/dialogs/`.

| Tool | What it does and how it is called |
|---|---|
| `check-talk.py --engine EXE --out NEW_DIR` | Replays fixed conversations: the fifty by default, `--complex` the fifty complex inputs, `--suite exchange` the exchange controls; `--cases ID...`. Writes `replies.txt`, a TSV and `summary.txt`. `--lint-attrs` lists mcl directives without polarity or tense. |
| `dialogue-campaign.py` | `freeze --manifest PATH` builds the 1,000-session manifest from `fixtures/dialogs/campaign.json`. `run --manifest PATH --engine EXE --out NEW_DIR [--state-digests] [--replay-from RUN] [--focus-first] [--budget-seconds N]` plays it (exit 2: partial). |
| `analyze-dialogue-campaign.py` | `--manifest PATH --run RUN --out REPORT [--compare OTHER] [--blind-count N --blind-key FILE]`: indexes a run, pairs two, queues review. |
| `gen-matrix.py` | A 384-line matrix (act, family, tense, person): `--out FILE` writes it, `--score TRANSCRIPT` classes replies blind, unknown or answer, `--compare OLD NEW` lists cells that got worse. |
| `generate-cases.py` | `generate --seed N --count M --out FILE` writes cases with an oracle built from how the line was made; `check CASES TRACE` lists broken assertions. |
| `turn-trace.py` | `--engine EXE [--setup CMD]... (--say TEXT... \| --file PATH)`: one dialogue, one JSON record per turn. |
| `trace-compare.py OLD NEW [--json OUT]` | Compares two traces by meaning; worst class per turn: MISSING, EFFECT, ROLE, MEANING, RECEIPT, FIELD, WORDING, SAME. Exit 0 only if all are SAME or WORDING. |
| `check-owner.py DIALOGUE EXPECT` | Checks a lab dialogue file against expectation rows. |
| `chat-corpus.py --corpus baseline\|dev --out FILE` | Plays corpus lines through the probe, classes who answered. |
| `mcl-check.py LEGEND EXAMPLES [--write]` | Checks `languages/mcl-examples.txt` against `languages/mcl-legend.tsv`; `--write` rewrites it canonically. |
| `talk.ps1 [-Scene FILE] [-Fake]` | Builds the engine and `tools/talk-tui` (terminal chat; `talk.conf` and saved talks go to the current directory) and runs it; `-Fake`: no engine. |
| `tools/peel-probe` | Reads lines, writes each one's class, its core once the words of talk are peeled, and the class after. `measure.py --exe PATH`, `measure-all.ps1`, `fill.py DIR` measure it. |

## Game tools

| Tool | What it does and how it is called |
|---|---|
| `probe.ps1` | Client of the probe below. `-Start` builds with the `probe` feature into `-Target` and starts the game; `-NoWindow`; `-GameArgs "..."`; `-Command c1 c2` or `-File PATH` (a command per line, `#` comments); `-Port` (47110); `-TimeoutSec`; `-Stop`. |
| `acceptance.ps1` | The twelve clauses of the "when it is done" list of `docs/gameplay.md`, each through the probe. PASS, FAIL or OWNER (no probe can see it); exit 1 on a FAIL. |
| `launch.ps1`, `launch.cmd` | A console window that sets the start (profile, seed, scenario, speech, minds, features), then builds (B) or launches (L); settings in `%LOCALAPPDATA%\uknown\launcher.json`. `-Print`, `-Run`, `-Set "Seed=3;Profile=dev"`. |
| `train-weights.ps1 -Out DIR [-Target DIR]` | Deterministic weights for seeds 1 to 5 (trained on logs of seeds 1 to 100) in `<Out>\weights-s1.txt` to `s5.txt`; use with `uknown-headless --will net --weights FILE`. |

## Worktrees and bookkeeping

| Tool | What it does and how it is called |
|---|---|
| `slot.ps1 TARGET [--keep-affinity] PROGRAM ARGS...` | One heavy command at a time (a mutex). Sets `CARGO_TARGET_DIR`, 12 jobs and test threads, at most 80 percent of the processors. Refuses with `UPDATE_GOLDEN` set. |
| `merge-worker.ps1 -Branch B -Message M [-Test crates\|full]` | Merges a branch with `--no-ff`; stops on a conflict with branch and worktree kept; `-CleanOnly -WorkerPath PATH` removes exactly that clean, unlocked worktree (checks in `worker-checkout.ps1`, test `test-worker-checkout.ps1`). Exit 1 conflict, 2 tests failed. |
| `ready.py [--check] [--waves] [--graph FILE]` | Reads `docs/packets.tsv`: percent, ready set, critical path; `--check` fails on a cycle or missing need; `--graph FILE` writes the Mermaid graph. |
| `session-cost.py TRANSCRIPT COMMITS` | Token cost of a session between commits, at list prices. `concat.py` rebuilds `concat.txt` with `codecat`. |

## Profiles

A profile is a bundle of options that gives defaults only: an option given by hand wins. It is expanded before either binary reads its arguments (`crates/town/src/profile.rs`). The game starts as `full` (decision 51), except under `--demo` (`dev`); `uknown-headless`, on which every pin and golden stands, starts as `dev`. 

| Profile | Adds | For |
|---|---|---|
| `full` | `--living on --speech organic --affect on --will net --learn bandit --memory on --nested on --leader neurotic --organic all`; game: `--attention on` | the game |
| `dev` | nothing | pins, goldens |
| `dev-talk` `dev-economy` `dev-leader` `dev-mind` | the living world plus the one thing: organic speech with `--speech-metrics`; `--speech old --leader off`; `--leader neurotic --state`; `--will net --learn bandit --state --person-reward` | testing speech, ledger and food, chain and tasks, minds |
| `dev-fast` | `full` without net and memory | quick iteration |

Off in `full`: `--lingua-choose`, `--weights`, acts, groups, the measurement options. Headless `full` leaves attention off (it follows the player). To add one: a `Profile` in `PROFILES`, a row here, the name in the tests of `profile.rs` and `crates/app-headless/tests/profile.rs` (`dev` against a plain run on seeds 1 to 3; `full` pinned in `golden/profile-full.txt`).

## Probe

The probe drives the game as text over TCP on `127.0.0.1`, built only with the `probe` feature. Pictures are for layout only. With `--no-window` time moves only inside commands, so one seed, options and commands give one answer: diff two runs. `--probe-log PATH` records accepted commands as a replayable session.

A request is one UTF-8 line; a response is lines ending in one `end`; an error is `err <reason>`. State lines are `key k=v`, values with spaces quoted. A talk menu shows as `focus part=world`: `close` it.

| Command | Does |
|---|---|
| `help` `ping` `quit` | list; `pong`; end |
| `state` `look` `inventory` `journal` `requests` `examine` | read the game, what is in sight, holdings, journal, requests and leader tasks, what lies on nearby tables |
| `walk n\|s\|e\|w [tiles=N]` `goto PLACE\|KIND\|board\|X,Y` `face DIR` | move |
| `act [NAME]` `grant axe` `close` | act on what is in reach (`look fell pick open close sleep sit drink warm put take`); an axe (probe aid); Escape until the world has the keys |
| `key NAME [frames=N]` `type TEXT` `say TEXT` `call TEXT` `whisper NAME TEXT` | keys (`T` opens the chat box, `Z` sends); chat (a leading `/` goes through the typed parser: `/to NAME`, `/w`, `/c`, `/s`) |
| `wait minutes=N\|frames=N\|reply secs=N` `step frames=N` | advance time; `wait reply` stops at the first line to the player |
| `hover` `click` `rclick` (`tile=X,Y` or `at=PX,PY`) `choose N` `drag item=NAME to=figure\|world` | the mouse |
| `speech [n=N]` `research id=N` `shot PATH` | perceived speech; a research item (`--research`); a picture, last resort |

`state` prints one line per fact: `time` (the calendar starts at day 61), `player`, `focus` (`world`, `book`, `chat`, `line`), `hover`, `menu`, `object` and `action`, `board`, `terrain`, `project`, `person`, `thing`, `line` (`src=heard|overheard`), `toast`, `card`, `input`; with organic speech `speech` and `bubble`; with `--research` also `emit` and `delivery`. The player view never prints a line the player did not perceive, nor an internal person id. Game options pass through `-GameArgs`.
