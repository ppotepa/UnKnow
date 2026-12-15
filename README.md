# UnKnow

A small top-down 2D role-playing game for Windows in which the people of one town feel, remember, talk and decide for themselves, and the player is one more person among them who types what they say. Written in Rust with no outside code or assets.

## Start here

| File | What it is |
|---|---|
| [docs/FOUNDATION.md](docs/FOUNDATION.md) | The project on one page, the parts and their crates, the rules, the decisions and the open questions |
| [docs/masterplan.md](docs/masterplan.md) | The plan: every packet of work in nine stages and three lanes, and which requirement each one carries |
| [docs/overmind.md](docs/overmind.md) | The minds, the town as an intelligence, the leader, MCL and GoLingua: what is wanted and what exists |
| [docs/lingua.md](docs/lingua.md) | The language compiler and its intermediate language: what is wanted, what exists, research and a proposal |
| [docs/gameplay.md](docs/gameplay.md) | World, graphics, interface and controls: what is wanted, the order of work and what exists |
| [docs/chat-english-analysis.md](docs/chat-english-analysis.md) | The typed chat measured, and a graph of fixes |
| [docs/probe.md](docs/probe.md) | Driving and checking the running game as text |
| [LOG.md](LOG.md) | What was done, newest first |
| [AGENTS.md](AGENTS.md) | Rules for agents working here |

## Run it

```
cargo run --release -p app-game                    # the game: free play, typed chat, full screen
cargo run --release -p app-game -- --windowed --seed 7
cargo run --release -p app-game -- --demo week      # the older scripted demo
cargo run --release -p app-headless -- --seed 1 --days 28   # the town with no window
cargo test --workspace --no-fail-fast
```

Keys: W, A, S, D walk; E acts on what the ring marks; T opens the chat, Enter sends, Esc closes; Tab moves between the world and the side's parts; C, I, P, R and J open the book's pages (self, things, people, requests, journal); the arrows move the cursor of what is open; H shows or hides the hints; F11 switches the full screen; Shift runs; F1 switches the palette; F2 shows the developer overlay; F4 runs time 60 times faster. The mouse clicks, right-clicks and walks to what is clicked.

Options: `--seed N`, `--tile N` (16 to 64), `--size WxH` (the frame) or `--size N` (map side in tiles, 40 to 128), `--scale N`, `--people N`, `--palette N`, `--warp N` (game minutes to skip at the start), `--mute 1`, `--windowed`, `--dev`, `--at PLACE`, `--shot file.bmp` with `--keys "..."` (one picture without a window), `--speech old|organic`, `--living on|off`. Research switches, all off by default: `--will rules|net|compare` (who decides), `--affect on` (the feelings model), `--learn bandit`.

The plain run starts in a town of 16 people at noon on seed 1. Every run leaves a chronicle in `logs/`: each event with the events that caused it. Read it with `cargo run --release -p app-trace -- why logs/FILE.log "#142"`.

## Crates

| Crate | What it holds |
|---|---|
| `kernel` | fixed point, game time, ids, counter-based random draws, hashing |
| `world` | the world as data: map, places, people, things |
| `genesis` | generates a world from a seed |
| `sim` | everything that changes: routines, movement, tension, events |
| `know` | each mind's knowledge: what was seen, what was told and by whom, what conflicts |
| `mind` | the small recurrent network each person has |
| `overmind` | the town as a network of minds: relations, standing, mood, feelings, decisions |
| `town` | the town's life: drives, intents, speech, the board, the ledger, projects |
| `lingua` | meaning as frames, and reading and writing English |
| `phrase`, `voice`, `talk` | the older sentence builder, one-line wording, and the older talk rules |
| `chronicle` | the record of a run with causes |
| `art` | every sprite, drawn by code |
| `present` | drawing into a palette frame: canvas, font, palettes |
| `pane` | the interface library: layout, widgets, chat |
| `audio` | the synthesizer and the music |
| `platform`, `platform-win32` | the ports (window, clock, audio, storage) and their Windows adapter |
| `app-game` | the game |
| `app-headless` | the town with no window, for long runs and experiments |
| `app-trace` | reads a chronicle and answers why something happened |
