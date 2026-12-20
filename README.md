# UnKnow

A small top-down 2D role-playing game for Windows. The people of one town feel, remember, talk and decide for themselves; the player is one more person among them and types what they say. Rust, no outside code or assets.

Start with [docs/FOUNDATION.md](docs/FOUNDATION.md): the project, the rules, the decisions and the list of documents. Agents read [AGENTS.md](AGENTS.md). What was done is in [LOG.md](LOG.md).

## Run it

Build output goes outside the checkout: set `CARGO_TARGET_DIR` first (the gate refuses a target inside it).

```
cargo run --release -p app-game                              # the game, full screen, --profile full
cargo run --release -p app-game -- --windowed --seed 7
cargo run --release -p app-headless -- --seed 1 --days 28    # the town without a window, --profile dev
pwsh -NoProfile -File scripts/gate.ps1 -Fast -Target DIR     # tests and clippy of the crates changed against main
python -I scripts/docs-check.py                              # the documents
sh scripts/size.sh                                           # release sizes of both binaries
```

The binaries are `uknown.exe` (the game, the package whose size is reported) and `uknown-headless.exe`. `--help` lists every option of each; profiles, switches and the other tools are in [docs/tools.md](docs/tools.md). The game leaves a chronicle in `logs/` (`--no-log` stops it; headless: `--log FILE`); `cargo run --release -p app-trace -- why logs/FILE.log "#142"` says why an event happened.

Keys: W, A, S, D walk, Shift runs; E acts on what the ring marks; T opens the chat, Enter sends, Esc closes; Tab moves between the world and the side; C, I, P, R, J, G and M open the book (self, things, people, requests, journal, gear, map); arrows move the cursor; H hints; F11 full screen; F1 palette; F2 developer overlay; F4 time 60 times faster. The mouse clicks, right-clicks and walks to what is clicked.

## Crates

| Crate | Holds |
|---|---|
| `kernel` | fixed point, game time, ids, counter-based random draws, hashing |
| `world` | the world as data: map, places, people, things |
| `worldgraph` | the concepts of the world, compiled from `world/` |
| `genesis` | a world generated from a seed |
| `sim` | what changes: routines, movement, tension, events |
| `know` | each mind's knowledge: seen, told and by whom, in conflict |
| `mind` | the small recurrent network of each person |
| `overmind` | the town as a network of minds: relations, standing, mood, feelings, decisions |
| `town` | the town's life: drives, intents, speech, answers, board, ledger, projects |
| `lingua` | MCL, and reading and writing English |
| `grammar` | the language-independent chart engine for languages described as data |
| `phrase`, `voice`, `talk` | the older sentence builder, one-line wording, the older talk rules |
| `chronicle` | the record of a run with causes |
| `art` | every sprite, drawn by code |
| `present` | drawing into a palette frame: canvas, font, palettes |
| `pane` | the interface library: layout, widgets, chat |
| `audio` | the synthesizer and the music |
| `platform`, `platform-win32` | the ports (window, clock, audio, storage) and their Windows adapter |
| `app-game` | the game |
| `app-headless` | the town without a window, for long runs and experiments |
| `app-trace` | reads a chronicle and answers why something happened |
| `golden` | recorded values as text files, for tests only |
| `lingua-bench` | the language corpus reports in `golden/bench/`; `--check` compares them |

Outside the workspace: `tools/talk-tui` (a terminal for talking with villagers), `tools/peel-probe` (measures the peel layer), `spikes/ui-pane` (the historical interface prototype, used by the `ui-shot` skill).
