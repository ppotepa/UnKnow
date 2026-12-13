# Log

What was done in this project, newest first.

## 2026-12-13: M0, wave 1: a window and a walker

- The coordinator wrote the workspace, the ports in `crates/platform` and the work packets in [docs/m0-wave1.md](docs/m0-wave1.md). Three smaller agents built one crate each in parallel: `kernel` (fixed point, game time, ids, counter-based random draws, hashing), `platform-win32` (window, input, clock, audio, file storage) and `present` (canvas, an 8×8 font of our own, three palettes).
- The coordinator wrote `app-game`: endless terrain that is a pure function of the seed, a walker drawn as rows of rectangles, collision, a status strip, palette switching on F1, and the options `--seed`, `--tile`, `--scale`, `--palette`, `--frames` and `--shot`.
- **Checked:** `cargo test --workspace` passes 49 tests (kernel 27, present 13, app-game 5, platform-win32 4). `cargo clippy --workspace` gives no warnings. The game ran windowed for 90 frames in the debug build and 60 in the release build and exited 0. Two frames written with `--shot` were looked at: tile 32 with the daylight palette and tile 16 with the dusk palette, and the terrain, the walker and the text were readable in both.
- **Size:** the release build on the stable toolchain is 136,192 bytes (`sh scripts/size.sh`). It links the C runtime dynamically.
- **Not checked:** nobody has played it by hand yet, so key handling in a real session, resizing and sound are untested beyond the adapter's own smoke run. The font's digits and punctuation were seen only in the status strip.
- Known gaps: the window does not release held keys when it loses focus; the game stops while the window is being dragged.

## 2026-12-13 (later): the owner's answers

- The repository stays local. The size target is about 500 KB and approximate for now, so builds report the size and warn, and do not fail. How the release is built is deferred.
- The skill structure follows classic talk-heavy RPGs. The foundation now has seven attributes and skills built on them ([section 3.4](docs/FOUNDATION.md#34-attributes-and-skills)).
- Reputation is not tied to charisma. A reaction has three sources that stand side by side: what the character can do, what the world knows, and who the other person is ([section 3.5](docs/FOUNDATION.md#35-three-things-decide-a-reaction)).
- Knowledge of a deed starts with witnesses and becomes a record only through an institution. A record has a level from 0 to 5 that sets its reach, and some minds stay outside it ([section 7.4](docs/FOUNDATION.md#74-deeds-witnesses-and-records)). Institutions are group minds with a ledger and channels.
- This Overmind is version 2 of the earlier prototype's model. The differences are in [section 10.5](docs/FOUNDATION.md#105-what-makes-this-version-2).
- The tile size is an input of generation, 16 pixels at the least. The earlier proposal to draw the world at double size is dropped ([section 13.1](docs/FOUNDATION.md#131-screen)).
- Working rule: one coordinator, smaller agents for the building ([AGENTS.md](AGENTS.md#how-the-work-is-organised)).

## 2026-12-13: the founding document

- The owner gave the brief in conversation: a minimal 2D role-playing game as a testbed for a general social model and for a Model Context Language benchmark, at most 500 KB with the binary.
- Three sibling projects were read on disk: a social RPG prototype, the Model Context Language research and a language engine prototype. What is taken from each is in [docs/research.md](docs/research.md#2-what-is-taken-from-the-sibling-projects).
- **Language decision by measurement.** A window with a framebuffer in Go is 1,300 KB stripped. A Rust program with the window, palette framebuffer, audio, thread, child process and TCP client is 94 KB with a size-tuned nightly build and 263 KB on stable. The program and the six measured variants are in [spikes/size-probe](spikes/size-probe/README.md). Every variant was run and exited 0.
- A literature pass by web search covered social simulation in games, language models as agents, models of mood, opinion and norms, and the engineering questions. Summaries were read, not full papers. [docs/research.md](docs/research.md) marks how each item is known.
- [docs/FOUNDATION.md](docs/FOUNDATION.md) was written: the brief expanded sentence by sentence, the design, the architecture, budgets, tests, a roadmap from M0 to M6, risks, fifteen owner decisions recorded and twelve proposals awaiting confirmation.
- Side effect on the machine: the `rust-src` component was added to the nightly Rust toolchain, which the size-tuned build needs.
- Not done: no game code, no model call, no remote repository. The repository is local only until the owner names it.
