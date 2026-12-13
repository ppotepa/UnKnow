# Agent instructions

These add to the workspace's instructions.

1. **Read [docs/FOUNDATION.md](docs/FOUNDATION.md) first.** Section 0 for the whole, then only the sections your task touches. It wins over any other document here.
2. **Documents first.** Describe a mechanism in the foundation or a linked document before coding it. Record every decision in section 19 with its date. Record what you did in [LOG.md](LOG.md).
3. **The size limit is hard.** The shipped package is at most 500,000 bytes. No external crates in the game binary without a written reason and a measured size.
4. **Keep the simulation deterministic.** In the core crates: no floating point, no iteration over hash maps, no wall clock, no threads, no files, no network. Random draws are pure functions of the seed.
5. **Respect the dependency direction.** Core crates define ports. Adapters implement them. `unsafe` only in the platform adapter.
6. **The model never decides.** A language model words a plan or reads a typed line. Outcomes, facts and memory belong to the engine.
7. **Report measurements honestly.** Say what was run, on what, how many times, and what was not checked. Archive first attempts of any model study, failures included.
8. **English** in documents, code and game text.
9. **Originality.** The look follows a genre's conventions only. Do not copy names, characters, art, music or layouts from any existing game.
10. **Do not name non-public repositories** in files here. Describe them generically.
