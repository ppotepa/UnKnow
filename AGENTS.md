# Agent instructions

These add to the workspace's instructions.

## Tools, for the coordinator and every worker

- In an indexed checkout (`.codegraph/` exists) use CodeGraph before searching, reading or editing code: the MCP tool `codegraph_explore` with the absolute checkout root as `projectPath`, else `rtk proxy codegraph explore`. Use `status`, `query`, `callers`, `callees`, `impact`, `affected` and `node` as they fit. Sync only a stale index; initialization is the owner's.
- Run shell commands through RTK, including git, searches, builds and tests; `rtk proxy` where exact output or exit codes matter. Keep full validation logs outside the checkout.
- Use targeted searches and reads only for what the index lacks. Report any fallback and its reason. Pass these rules to delegated workers.

## Project rules

1. **Read [docs/FOUNDATION.md](docs/FOUNDATION.md) first**, then the brief the task touches: [lingua](docs/lingua.md), [overmind](docs/overmind.md) or [gameplay](docs/gameplay.md). Work comes from [docs/plan.md](docs/plan.md), tools are in [docs/tools.md](docs/tools.md). The foundation wins over every other document.
2. **Documents first, few and current.** Describe a mechanism in its brief before coding it. Edit documents in place and keep only the current state; no document for a packet or a wave; stay within the size limits. A decision goes into the foundation with its date, a finished piece of work into [LOG.md](LOG.md) as one line. `python -I scripts/docs-check.py` must be clean (decision 300).
3. **Keep it small.** The package targets about 500 KB and every build reports its size. No external crate in the game binary without a written reason and a measured size.
4. **Keep the simulation deterministic.** In the core crates: no floating point, no iteration over hash maps, no wall clock, no threads, no files, no network. Random draws are pure functions of the seed.
5. **Respect the dependency direction.** Core crates define ports, adapters implement them. `unsafe` only in the platform adapter.
6. **The model never decides.** A language model words a plan or reads a typed line; outcomes, facts and memory belong to the engine.
7. **Report measurements honestly.** Say what was run, on what, how many times, and what was not checked. First attempts of a model study, failures included, are kept in git.
8. **English** in documents, code and game text.
9. **Originality.** The look follows a genre's conventions only; copy no names, characters, art, music or layouts.
10. **Do not name non-public repositories** in files here.
11. **Build output stays outside the checkout**; the gate refuses a target inside it ([docs/tools.md](docs/tools.md)).

## How the work is organised

- **The coordinator** owns the task: writes the interfaces and the packets (skill `packet`), reviews what comes back, runs the full checks, updates the documents and commits. It pushes only on the owner's word.
- **A worker** gets one crate or module with its public interface given up front and edits only its own files. By default it works in its own git worktree on its own branch, building into its own folder outside the repository, and commits there when done; the owner may set another mode (decision 282). It never pushes, never touches another packet's files, never stashes, resets or rebases. An interface that must change is named in the report, not changed.
- **Checks.** A worker runs `scripts/gate.ps1 -Fast`, the coordinator `-Full` before a merge. Goldens are re-recorded only by the coordinator, once per merge, with `UPDATE_GOLDEN=1`; a worker whose change moves them says so.
- A worker who finds an obvious error in its packet does the right thing and names the deviation.
- **A report** is at most 150 words: branch and commit, files, deviations, tests run with totals, what is left. No questions back.
- Use the cheapest model that can do the packet: small models for tables, fixtures and documents, stronger ones for unsafe code, numerics and integration.
- The coordinator's turns cost the most: few turns, large packets, joining code prepared while workers run. Cost figures are set aside (decision 34).
