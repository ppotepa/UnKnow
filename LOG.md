# Log

What was done in this project, newest first.

## 2026-12-13: the founding document

- The owner gave the brief in conversation: a minimal 2D role-playing game as a testbed for a general social model and for a Model Context Language benchmark, at most 500 KB with the binary.
- Three sibling projects were read on disk: a social RPG prototype, the Model Context Language research and a language engine prototype. What is taken from each is in [docs/research.md](docs/research.md#2-what-is-taken-from-the-sibling-projects).
- **Language decision by measurement.** A window with a framebuffer in Go is 1,300 KB stripped. A Rust program with the window, palette framebuffer, audio, thread, child process and TCP client is 94 KB with a size-tuned nightly build and 263 KB on stable. The program and the six measured variants are in [spikes/size-probe](spikes/size-probe/README.md). Every variant was run and exited 0.
- A literature pass by web search covered social simulation in games, language models as agents, models of mood, opinion and norms, and the engineering questions. Summaries were read, not full papers. [docs/research.md](docs/research.md) marks how each item is known.
- [docs/FOUNDATION.md](docs/FOUNDATION.md) was written: the brief expanded sentence by sentence, the design, the architecture, budgets, tests, a roadmap from M0 to M6, risks, fifteen owner decisions recorded and twelve proposals awaiting confirmation.
- Side effect on the machine: the `rust-src` component was added to the nightly Rust toolchain, which the size-tuned build needs.
- Not done: no game code, no model call, no remote repository. The repository is local only until the owner names it.
