# Agent instructions

These add to the workspace's instructions.

## Required tools for the coordinator and every worker

CodeGraph and RTK are a requirement, not a preference (the owner, 2026-12-25). They hold for every task, small and quick ones too, and also when the names of the files are known already.

**CodeGraph before any search, read or edit of code**

1. The first step of a task on code is `codegraph_explore` (MCP) with the symbols or the question and `projectPath` = the absolute root of the checkout. Without MCP: `rtk proxy codegraph explore "<symbols or question>" --path <checkout>`.
2. What it returns counts as read. `rg`, `sed`, `cat`, Grep and Read come after it, and only for what it did not give: a missing detail, a file it does not index (JSON, Markdown, scripts), a text that is no symbol.
3. Before a shared symbol is changed: `codegraph callers <symbol>` or `codegraph impact <symbol>`. After the change: `codegraph sync <checkout>`, then `codegraph affected -q -d 2 <changed files>` names the tests to run.
4. The worktree of an epic ("One epic, one worktree", below) gets its own index right after `git worktree add`: `codegraph init -y --local-only <worktree>` (kept out of git; through `scripts/slot.ps1` while heavy builds run). In any other checkout without `.codegraph/` the owner decides about an index.

**RTK for every shell command**

5. Git, searches, builds and tests go through `rtk <command>`; where a hook rewrites plain commands, a plain command counts. The hook does not rewrite `dotnet test`, `sed -n`, or anything after the first command of a line or a pipe: write `rtk` there yourself.
6. `rtk proxy <command>` when the exact output or the exit code matters; `rtk err <command>` for errors only, `rtk test <command>` for failures only. Full logs of validation are kept outside the checkout.

**Handing on and reporting**

7. The brief of every delegated worker carries these rules and the path of the epic's worktree.
8. A report says in one line whether CodeGraph and RTK were used, and names each fallback with its reason. "I knew the file" is not a reason.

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
3. **Comments keep the context.** The coordinator comments when work begins, when something is decided or turns out otherwise, and when it ends: commit, what was run with its result, what was not checked. A worker reports to the coordinator and writes no comments.
4. **Closed means in `main` and its "Done when" met.** What is left goes into an issue of its own, named in the closing comment.
5. **What waits for the owner** has the label `owner-decision`; the answer is written there, and a decision about the program also in section 4 of the foundation.
6. **New work gets its issue before its code**; a small change needs none ("How we keep it quick", 8). No new plans, states, handoffs or logs in Markdown; the repository keeps what is true of the program.
7. The repository is public: no local paths, no private data, no names of repositories that are not public. The issues before #87 are closed under the label `archive`.

## One epic, one worktree

The owner's rule of 2026-12-25 (decision 502). It is a hard limit, for every session, coordinator and worker: **an epic has at most one git worktree beside the main checkout.** Thirty worktrees are never needed; the number of worktrees is at most the number of epics under way.

1. **Name.** The worktree of epic #87 is the folder `unknow-e87` beside the main checkout, on the branch `epic/87`. All issues of the epic are worked there, one after another or side by side.
2. **Before `git worktree add`** comes `git worktree list`. When the epic has a worktree, the work goes on in it, whoever made it; when another session is at work in it, the two agree on the files first. Work that belongs to no epic gets its epic before its worktree.
3. **Workers share the worktree of their epic.** No worker is started with worktree isolation, and none makes a worktree or a branch. Packets that run side by side have no file in common; packets that need the same file go one after the other.
4. **In a shared worktree** a worker commits its own files by path (`git add <new files>`, then `git commit -- <paths>`), never with `-a` or `add -A`. It does not switch branches, merge, stash, reset, rebase or check files out. An error of the compiler in somebody else's file is waited out or named in the report, not mended.
5. **Nothing else gets a worktree**: no merge, review, measurement, experiment or comparison. `main` is merged into the epic's branch in the epic's worktree. An older state to compare with is a plain copy outside the repository (`git archive`), deleted when the comparison is done.
6. **It ends with the epic, or when nobody works on it.** Once its branch is in `main` and no issue of the epic is under way, the coordinator removes the worktree, the branch and its build folder in the same turn. It is made again when work begins again.
7. **Checked at the start and at the end of every session**: `git worktree list` against the open epics. What is one too many and one's own is merged or removed; what is another session's is named to the owner and not touched.
8. **An exception** is the owner's word, written in a comment on the epic, with its end.

## How we keep it quick

The owner's rule of 2026-12-25 (decision 479): nobody waits for what does not need waiting, and the owner sees each result when it is there, not at the end.

1. **A worker writes code.** Its check is `cargo check -p <crate> --tests` and its own new tests by name, one minute a run at the most. It does not queue for the slot to test the game: when a check would wait, it commits, says what was not run, and the coordinator runs it with everybody's. It does not build the game, take pictures of it, measure it or run wide test filters; it names in its report what it did not check, the tests its change may touch, and where in the game the change can be seen.
2. **The coordinator builds the game once for everybody**, in one target folder, and looks at the pictures. Before workers begin on a commit with shared interfaces it runs the tests of every crate that commit touches: a fault there is in every packet.
3. **Each packet is taken as soon as it is done**, alone, after its commit is read, and goes to `main` with the epic's branch; its picture before and after is shown to the owner at once. No packet waits for another without a named reason.
4. **At most three workers when their checks need heavy builds** (two run at a time, `scripts/slot.ps1`); up to five when they only write.
5. **All tests run once, at the end of a wave** (`gate.ps1 -Full`), in the background, against the list of what was red before it. `-Fast` and `-Merge` leave out what took a second or more: a module `slow`, a name `slow_*`, and `scripts/slow-tests.tsv`, which `scripts/slow-tests.ps1` writes from a run with `-Times` (decision 505).
6. **A test or a build that takes over a minute is a fault to mend**, not something to wait for: find what is slow in it and note it. One that holds the slot longer is stopped and mended first.
7. **The coordinator watches the process itself.** While something runs, it does other work: reads a finished diff, prepares the next packet, looks for what is slow. After every wave it writes in a comment on the epic the longest waits with their minutes, their cause and what is changed, and corrects this section when a rule proves wrong. A long run is announced with its minutes before it begins.
8. **A small change goes the short way** (decision 503): up to about 50 lines in one crate, with no change of an interface other crates use. The coordinator makes it in the epic's worktree, runs `cargo check` and the tests it touches by name, and commits it under the epic, with the epic's number. No issue of its own, no packet, no worker, no reviewer. What grows past that gets its issue.
9. **Nobody polls.** No `sleep 30; cat log`, no loop that waits for a build. A command runs in the foreground (it may take ten minutes), or in the background, and its end is reported by itself; meanwhile other work is done.
10. **Heavy cargo runs only through the slot**: `test`, `build`, `run`, `clippy`, `bench` and the gate, of every session; who comes first is served first. `cargo check` needs none. A hook (`scripts/hooks/deny_slow_shell.py`, in `.claude/settings.json`) refuses 9 and 10 in Claude Code; other tools keep them by this rule.
11. **One build folder for a worktree**, on an NTFS drive (`build-env.ps1` names it), kept warm: a cold one costs three to five minutes, a warm one ten to twenty seconds.

## How the work is organised

The owner's rule of 2026-12-13: one coordinator owns the task and hands the building to smaller, cheaper agents, so that tokens are not wasted.

- **The coordinator** writes the interfaces and the work packets, reviews what comes back, runs the full checks, updates the documents and commits.
- **A worker agent** gets one crate or one module, with its public interface given up front. It edits only its own folder.
- **A worker works in the worktree of its epic**, on the epic's branch ("One epic, one worktree", above), and builds into a target folder outside the repository. It commits there when its packet is done, its own files by path; it never pushes, never touches `main` and never edits another packet's files. The coordinator has a reviewer read the commit before the branch goes to `main`. If an interface must change, the worker says so in its report and does not change it.
- A worker checks with `cargo check` and its own tests, as said below; the coordinator tests, looks and measures. Recorded hashes and digests are re-recorded only by the coordinator, once per merge, with `UPDATE_GOLDEN=1`; a worker whose change moves them says so and leaves them. The gate has three levels (decision 496): `scripts/gate.ps1 -Fast` for the crates changed, `-Merge` for the whole workspace without its slow tests, `-Full` at a milestone, when the town's hash moved, and when the owner asks. Every level runs `scripts/check_decisions.py`, and the coordinator runs it after a merge that brings decisions: a merge keeps two rows of one number without a conflict.
- A packet may be wrong. A worker who finds an obvious error in it (a wrong English form, a field the interface lacks, a test that contradicts the rule) does the right thing and names the deviation in its report.
- A worker's report is at most 150 words: commit, files, deviations from the packet, tests run with totals, anything left undone. No questions back.
- Use the cheapest model that can do the packet: small models for tables, fixtures and documents, stronger ones for unsafe code, numerics and integration.
- The coordinator's own turns are the largest cost, because each one re-reads its whole context. Prefer few turns and larger packets, prepare the joining code while workers run, and do not take a turn only to report status.
- **Cost target**, measured with `scripts/session-cost.py` and recorded in the log at the end of each milestone: at most 8 coordinator turns per wave, at most $2.50 at list prices per 1,000 lines of Rust added over a milestone, and at most $2 for a tuning wave. M0 came to $17.44 in total, $2.06 per 1,000 lines, about half of what the same tokens would cost on the coordinating model alone.
- **Set aside since 2026-12-14** by the owner (decision 34 in `docs/FOUNDATION.md`): the cost target is not measured for now, and reports and log entries carry no cost figures.
