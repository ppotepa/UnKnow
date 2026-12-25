# Agent instructions

These add to the workspace's instructions.

## Required tools for the coordinator and every worker

- Check for an existing `.codegraph/` index. In indexed checkouts, use CodeGraph before searching, reading or editing code. Prefer the MCP tool `codegraph_explore` with the absolute checkout root as `projectPath`. If MCP is unavailable, use `rtk proxy codegraph explore`. Use `status`, `query`, `callers`, `callees`, `impact`, `affected` and `node` as appropriate. Sync only a stale index. Leave initialization to the owner.
- Run shell commands through RTK, including Git, searches, builds and tests. Use `rtk proxy` for unsupported commands and whenever exact output or exit codes matter. Keep output focused and preserve full validation logs outside the checkout.
- Use targeted searches and file reads for missing details, unindexed files or unavailable tools. Report any tooling fallback and its reason. Pass these rules to delegated workers.
- Every git worktree of this repository, the coordinator's and each worker's, gets its own CodeGraph index right after `git worktree add`: `codegraph init -y --local-only <worktree>` (kept out of git; seconds; through `scripts/slot.ps1` while heavy builds run). Workers use it before Grep and Read (`codegraph explore "..." --path <worktree>`, or `codegraph_explore` with `projectPath` = the worktree) and run `codegraph sync <worktree>` after many edits. Owner's instruction of 2026-12-21.

## Project rules

1. **Read [docs/FOUNDATION.md](docs/FOUNDATION.md) first.** Section 1 for the whole, then the brief your task touches: [docs/overmind.md](docs/overmind.md) for minds and the town, [docs/lingua.md](docs/lingua.md) for language and the notation of meaning, [docs/gameplay.md](docs/gameplay.md) for the world, graphics and interface. A packet of work comes from an issue ("Work is tracked in issues", below). The foundation wins over any other document here.
2. **Documents first, and few.** Describe a mechanism in one of those documents before coding it; do not add a document for a packet or a wave. Record every decision in section 4 of the foundation with its date. When work changes what exists, update the state in the brief it belongs to. What was done, measured and left open goes into the comments of its issue.
3. **Keep it plain.** The package has no size limit (decision 403); a build may report its size. No external crates in the game binary without a written reason.
4. **Keep the simulation deterministic.** In the core crates: no floating point, no iteration over hash maps, no wall clock, no threads, no files, no network. Random draws are pure functions of the seed.
5. **Respect the dependency direction.** Core crates define ports. Adapters implement them. `unsafe` only in the platform adapter.
6. **The model never decides.** A language model words a plan or reads a typed line. Outcomes, facts and memory belong to the engine.
7. **Report measurements honestly.** Say what was run, on what, how many times, and what was not checked. Archive first attempts of any model study, failures included.
8. **English** in documents, code and game text.
9. **Originality.** The look follows a genre's conventions only. Do not copy names, characters, art, music or layouts from any existing game.
10. **Do not name non-public repositories** in files here. Describe them generically.

## Work is tracked in issues

The owner's rule of 2026-12-25: the issues of `ppotepa/UnKnow` hold what is planned, under way and left. `gh issue list -R ppotepa/UnKnow` is the first thing a session reads about the work, then the epic it is to go on with.

1. **An epic** (label `epic`) says what the owner wants and why, in what order, and what is assumed until they say otherwise. Its parts are its sub-issues.
2. **An issue** says what is wrong or wished, what to do, **Done when** in terms that can be checked, **Where** in the code, and **After** which issue. It is one packet for one worker. It is ready for work when a small model could carry it out without a question: every path and symbol by name, lines with the commit they were read at, the steps with signatures or the code itself, who calls what is changed, tests by name with what they assert, the commands of the check, the traps, and what is not to be touched. What nobody has tried is proven first in a copy outside the repository; the issue then holds the proven code, the measurements and what was not checked (owner's rule of 2026-12-25).
3. **Comments keep the context.** The coordinator comments when work begins (branch), when something is decided or turns out otherwise, and when it ends: commit, what was run with its result, what was not checked. A worker reports to the coordinator and writes no comments.
4. **Closed means in `main` and its "Done when" met.** What is left goes into an issue of its own, named in the closing comment.
5. **What waits for the owner** has the label `owner-decision`; the answer is written there, and a decision about the program also in section 4 of the foundation.
6. **New work gets its issue before its code.** No new plans, states, handoffs or logs in Markdown; the repository keeps what is true of the program.
7. The repository is public: no local paths, no private data, no names of repositories that are not public. The issues before #87 are closed under the label `archive`.

## How we keep it quick

The owner's rule of 2026-12-25 (decision 479): nobody waits for what does not need waiting, and the owner sees each result when it is there, not at the end.

1. **A worker writes code.** Its check is `cargo check -p <crate> --tests` and its own new tests by name, one minute a run at the most. It does not queue for the slot to test the game: when a check would wait, it commits, says what was not run, and the coordinator runs it with everybody's. It does not build the game, take pictures of it, measure it or run wide test filters; it names in its report what it did not check, the tests its change may touch, and where in the game the change can be seen.
2. **The coordinator builds the game once for everybody**, in one target folder, and looks at the pictures. Before workers branch off a commit with shared interfaces it runs the tests of every crate that commit touches: a fault there is copied into every packet.
3. **Each packet is merged as soon as it is done**, alone, after its diff is read; its picture before and after is shown to the owner at once. No packet waits for another without a named reason.
4. **At most three workers when their checks need heavy builds** (two run at a time, `scripts/slot.ps1`); up to five when they only write.
5. **All tests run once, at the end of a wave**, in the background, against the list of what was red before it.
6. **A test or a build that takes over a minute is a fault to mend**, not something to wait for: find what is slow in it and note it. One that holds the slot longer is stopped and mended first.
7. **The coordinator watches the process itself.** While something runs, it does other work: reads a finished diff, prepares the next merge, looks for what is slow. After every wave it writes in a comment on the epic the longest waits with their minutes, their cause and what is changed, and corrects this section when a rule proves wrong. A long run is announced with its minutes before it begins.

## How the work is organised

The owner's rule of 2026-12-13: one coordinator owns the task and hands the building to smaller, cheaper agents, so that tokens are not wasted.

- **The coordinator** writes the interfaces and the work packets, reviews what comes back, runs the full checks, updates the documents and commits.
- **A worker agent** gets one crate or one module, with its public interface given up front. It edits only its own folder.
- **Since 2026-12-15 a worker works in its own git worktree** on its own branch, started with the agent's worktree isolation, and builds into its own target folder outside the repository. It commits there, on its branch only, when its packet is done; it never pushes, never touches `main`, never stashes, resets or rebases, and never edits another packet's files. The coordinator has a reviewer read the branch, then merges it. If an interface must change, the worker says so in its report and does not change it.
- A worker checks with `cargo check` and its own tests, as said below; the coordinator tests, looks and measures. Recorded hashes and digests are re-recorded only by the coordinator, once per merge, with `UPDATE_GOLDEN=1`; a worker whose change moves them says so and leaves them.
- A packet may be wrong. A worker who finds an obvious error in it (a wrong English form, a field the interface lacks, a test that contradicts the rule) does the right thing and names the deviation in its report.
- A worker's report is at most 150 words: branch and commit, files, deviations from the packet, tests run with totals, anything left undone. No questions back.
- Use the cheapest model that can do the packet: small models for tables, fixtures and documents, stronger ones for unsafe code, numerics and integration.
- The coordinator's own turns are the largest cost, because each one re-reads its whole context. Prefer few turns and larger packets, prepare the joining code while workers run, and do not take a turn only to report status.
- **Cost target**, measured with `scripts/session-cost.py` and recorded in the log at the end of each milestone: at most 8 coordinator turns per wave, at most $2.50 at list prices per 1,000 lines of Rust added over a milestone, and at most $2 for a tuning wave. M0 came to $17.44 in total, $2.06 per 1,000 lines, about half of what the same tokens would cost on the coordinating model alone.
- **Set aside since 2026-12-14** by the owner (decision 34 in `docs/FOUNDATION.md`): the cost target is not measured for now, and reports and log entries carry no cost figures.
