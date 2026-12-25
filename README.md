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
| [docs/packets.tsv](docs/packets.tsv) | Every packet: its stage, lane, status (done, partial, open) and the files it owns |
| [docs/graph.md](docs/graph.md) | The packets that are still open, and what each one waits for |
| [docs/measures/](docs/measures/) | The figures reported for each packet, such as the release size in [8G4](docs/measures/8G4.md) |
| [LOG.md](LOG.md) | What was done, newest first |
| [AGENTS.md](AGENTS.md) | Rules for agents working here |

## Run it

```
git submodule update --init                          # once after cloning: the character engine
cargo run --release -p app-game                    # the game: free play, typed chat, full screen
cargo run --release -p app-game -- --windowed --seed 7
cargo run --release -p app-game -- --demo week      # the older scripted demo
cargo run --release -p app-headless -- --seed 1 --days 28   # the town with no window
cargo test --workspace --no-fail-fast
pwsh -NoProfile -File scripts/gate.ps1 -Fast                # tests and clippy of the crates changed against main
sh scripts/size.sh                                          # release build of both binaries and their sizes
```

Release binaries are `target/release/uknown.exe` (the game) and `target/release/uknown-headless.exe` (the town with no window). The game is the package: its size is reported against the 500,000-byte target of decision 38, which is advisory and may be exceeded for now. The latest measured sizes are in [docs/measures/8G4.md](docs/measures/8G4.md).

Keys: W, A, S, D walk; E acts on what the ring marks; T opens the chat, Enter sends, Esc closes; Tab moves between the world and the side's parts; C, I, P, R and J open the book's pages (self, things, people, requests, journal); the arrows move the cursor of what is open; H shows or hides the hints; F11 switches the full screen; Shift runs; L changes the portraits from solid (3D, the default) to flat (2D); F1 switches the palette; F2 shows the developer overlay; F4 runs time 60 times faster. The mouse clicks, right-clicks and walks to what is clicked.

Game options: `--seed N`, `--size WxH` (the frame) or `--size N` (map side in tiles, 40 to 128), `--scale N` (1 to 8), `--zoom N` (1 to 3, the world only; `+` and `-` in play), `--people N`, `--lived N` (days the town lives before the player comes), `--palette N`, `--portraits 2d|3d`, `--warp N` (game minutes to skip at the start), `--time-scale N` (game seconds to one second of yours, 1 to 3600; 60 by default, so a day lasts 24 minutes; people walk the same at any value), `--mute 1` (no sound device at all), `--music 0|1` and `--effects 0|1` (start with the music or the sound effects off; the two buttons in the top-left corner of the picture flip them; both on by default), `--volume N` (the music's level in percent, 100 by default), `--windowed`, `--dev`, `--at PLACE`, `--shot file.bmp` with `--keys "..."` (one picture without a window), `--fine 1|2` (colours each way to a frame pixel in such a picture; 2), `--layout split|full|overlay|FILE`, `--speech old|organic` (organic by default), `--living on|off` (on by default with organic speech), `--scenario town|road|towns` (town by default; towns is two towns with a road between).

Launcher: `scripts\launch.cmd` (or `pwsh -File scripts/launch.ps1`) opens a text window in the console where each option of the start is set row by row (profile, seed, scenario, talk, minds, window); `L` starts the game, `B` builds it into `D:\Build\play`, `S` keeps the settings. `-Print` writes the command the saved settings make.

Profiles: `--profile NAME` picks a bundle of options; an option given by hand always beats it. The game starts as `--profile full`, the complete game: the living world, organic speech, the feelings model, `--will net` with `--learn bandit`, `--memory on`, `--nested on` (belief about belief), `--leader neurotic` and `--attention on` (far residents think less often). `--profile dev` is the game as it was before profiles. The others ease the testing of one thing: `dev-talk`, `dev-economy`, `dev-leader`, `dev-mind`, `dev-fast`. Each is written out in [docs/profiles.md](docs/profiles.md). A scripted `--demo` keeps `dev`.

Game switches, each on in `full` and settable by hand: `--will rules|net|compare` (who chooses intents), `--learn off|bandit` (whether the minds learn from outcomes), `--leader off|calm|neurotic` (an office holder who posts tasks), `--memory on|off`, `--nested on|off`, `--attention on|off`, `--affect on|off`. Off in every profile unless asked: `--research` (the research panel of the side), `--group-conversations` (opt-in group talk).

Headless options: `cargo run --release -p app-headless -- --help` lists them all. The main ones are `--seed N`, `--size N` (32 to 128), `--people N`, `--days N`, `--log PATH` (the chronicle), `--record PATH`, `--record-run PATH`, `--events PATH`, `--verify-run PATH` and `--verify-record PATH`. The headless tool defaults to `--profile dev`, the behaviour of the pins: `--speech old`, `--living off`, the feelings model (`--affect`) on. `--profile full` (and every other profile) works there too, apart from `--attention`, which needs a player (headless `--attention on` centres it on the middle of the map).

Experimental headless switches, all off by default:

| Switch | What it does | Packet |
|---|---|---|
| `--will net` or `compare` | the small network chooses intents (with `--train-log`) | 7S4 |
| `--learn bandit` | the minds learn from outcomes | |
| `--culture on` | learned social expectations of each person | |
| `--profile NAME` | a bundle of options (full, dev, dev-talk, dev-economy, dev-leader, dev-mind, dev-fast); options given by hand win | profiles |
| `--nested on` | belief about belief: chains noted from tellings, used in asking whom | 5S9 |
| `--organic LIST` | the features of organic talk: `all`, `none`, or names joined by commas (overhear, episodes, turns, native-vocab, idiolect, ladder, repair, deceit, presume, infer); each is built behind its switch | docs/dialogs/organic.md |
| `--attention on` | levels of cognitive detail around the middle of the map (the game follows the player) | 7S1 |
| `--memory on` | recall counts, emotional weight, and heavy beliefs kept as rumours after their source | 5S8 |
| `--leader calm` or `neurotic`, `--leader-change DAY` | a leader who posts tasks, hires and pays wages (the change needs `--leader`) | 6S11 |
| `--lingua-choose` | a small integer model chooses among the composer's gated variants of a line; off changes nothing | 8L1 |
| `--pairs PATH` | the training pairs of each day, read-only | |
| `--train-log PATH` | each weighing's inputs and its day's reward, with `--will net` or `compare`; read-only | 7S4 |
| `--predict-log PATH` | every resolved prediction, read-only | |
| `--group-conversations` | opt-in group conversations | |

Diagnostics, read-only and off unless asked: `--state`, `--speech-metrics`, `--person-reward`, `--timing`, `--speech-log PATH`.

The plain game starts in a town of 16 people at noon on seed 1. Every run leaves a chronicle in `logs/`: each event with the events that caused it. Read it with `cargo run --release -p app-trace -- why logs/FILE.log "#142"`.

Status: 182 of 215 packets in [docs/packets.tsv](docs/packets.tsv) are done, 12 are partial and 21 are open (as of 8G4). The plan is [docs/masterplan.md](docs/masterplan.md).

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
| `faces` | portraits: the character engine (`vendor/procedural-characters-frontend`) in the game's palette |
| `phrase`, `voice`, `talk` | the older sentence builder, one-line wording, and the older talk rules |
| `chronicle` | the record of a run with causes |
| `art` | the flat pictures drawn by code that remain: beasts, the board's paper, the description of a person |
| `present` | drawing into a palette frame: canvas, font, palettes |
| `solid`, `scenery`, `setting` | the world's picture: the renderer of solids, what things look like, the game's world as solids |
| `pane` | the interface library: layout, widgets, chat |
| `audio` | the synthesizer and the music |
| `platform`, `platform-win32` | the ports (window, clock, audio, storage) and their Windows adapter |
| `app-game` | the game |
| `app-headless` | the town with no window, for long runs and experiments |
| `app-trace` | reads a chronicle and answers why something happened |
| `golden` | recorded values as text files, for tests only (a dev-dependency) |
| `lingua-bench` | writes the language corpus reports to `docs/bench/`; `--check` compares them |
