---
name: packet
description: Use when building work is handed to a worker agent in the uknown repository, to write the work packet the worker follows.
---

# Writing a work packet

## When to use it

Whenever building work is handed to a worker agent. The worker builds from the packet and nothing else. A small change (up to about 50 lines in one crate, no shared interface) gets no packet: the coordinator makes it (AGENTS.md, "How we keep it quick", 8).

## Before writing

1. The mechanism must already be described in `docs/FOUNDATION.md`, `docs/overmind.md`, `docs/lingua.md` or `docs/gameplay.md` (AGENTS.md rule 2). If it is not, write it there first; do not add a document for the packet. Record every decision in section 4 of the foundation with its date.
2. The coordinator writes the public interface the worker must implement, up front, as Rust signatures, after reading the types it names (an interface that names a field the type lacks costs a round of repairs). The worker does not design it.
3. A packet is one crate or one module. Workers share the one worktree of their epic (AGENTS.md, "One epic, one worktree"): never start one with `isolation: "worktree"`. Packets that run at once have no file in common; those that need the same file go one after the other.
4. Prefer fewer, larger packets. Do not spend a turn only to report status.
5. Write example sentences, numbers and English forms as they must come out, and check them yourself ("cannot", not "can not"; "who", not "whom", in villagers' speech).

## Lanes

Pick the template part for the lane:

- **Lane L** (`lingua`, a core library, no game): tests in the crate and the corpus bench (`cargo run --release -p lingua-bench -- --check`); no hashes move. Two or three at once. A small model does it well when the interface is exact.
- **Lane S** (`town`, `overmind`, `sim`): behaviour shows in measurements, not only tests: `scripts/gate.ps1 -Measure` before and after. Recorded hashes will move; the worker reports it and does not re-record them.
- **Lane G** (`app-game`, `art`, `genesis`, `world`, `pane`): pictures with the ui-shot skill checked with ui-review; the probe for behaviour (it has `hover`, `click`, `rclick`, `choose`).

## Template

Fill in every part, write it to a file in the scratchpad, and send the worker the file's path.

```
You are a worker in the Rust repository uknown, in the worktree of epic #<number>: <absolute path>, branch `epic/<number>`. Other workers may work in it on other files. Make no worktree and no branch.

Goal: <one or two sentences on what the crate or module must do>

Read first, in full: AGENTS.md; docs/FOUNDATION.md section 1; <exact sections of the briefs>; <exact files, with the types the interface uses>.

You own and may edit only: <exact paths>. Nothing else is touched.

Interface (implement exactly these; add only what the tests need):
<Rust signatures>

Tests must show (named): <numbered list of behaviours, each one checkable>

<What the coordinator will look at: lane S the measurement, lane G the place and the probe commands.>

Check inside that worktree, through the slot, in the epic's target folder on the build drive (`build-env.ps1 -Toolchain cargo -Job e<number>` names it). An error of the compiler in a file that is not yours: wait and try once more, then name it in the report:
  pwsh -NoProfile -File scripts/slot.ps1 <target> cargo check -p <crate> --tests
  pwsh -NoProfile -File scripts/slot.ps1 <target> cargo test -p <crate> <your own new tests>
One minute a run at the most. Do not build the game, take pictures of it, measure it or run wide filters (AGENTS.md, "How we keep it quick"): the coordinator does. Commit your own files by path (`git add <new files>`, `git commit -- <paths>`, never `-a`): an English title, a body, and the line Co-Authored-By: <your model> <noreply@anthropic.com>.

Standing rules (AGENTS.md):
- Never push, never touch main, never switch branches, merge, stash, reset, rebase or check files out: others work in the same folder.
- Never edit another packet's files. If an interface must change, say so in your report and do not change it.
- If this packet is wrong somewhere obvious (an English form, a field a type lacks, a test against its own rule), do the right thing and name the deviation.
- Recorded hashes and digests (golden/, docs/ui-baseline/digests*.csv): do not re-record; report which moved.
- Core crates: no floating point, no HashMap or HashSet iteration, no wall clock, no threads, no files, no network. Chance only through kernel::draw and its relatives.
- No external crates. English in documents, code and game text. Originality. Do not name non-public repositories. No cost figures.
- Never run `cargo fmt` or rustfmt: the repository is not formatted by it, and a whole-crate reformat buries the change.
- Build only outside the repository on a drive with at least 5 GB free. Never start a program that waits for typed input.
- Never wait with `sleep` and never poll a log: run the command in the foreground with a timeout of 600000 ms. Heavy cargo goes through the slot. A hook refuses both; do what its message says.

Report back in at most 150 words: commit, files, deviations, tests with totals, hashes that moved, anything left undone. No questions back.
```

## Choosing the model

Use the cheapest model that can do the packet. Small models suit tables, fixtures, documents, a crate with an exact interface, and read-only reviews. Stronger models suit integration across crates, unsafe code and numerics. Unsafe code belongs only in the platform adapter.

## After the worker reports

1. A reviewer (a small model, read-only) reads the packet's commit by the checklist in `.claude/skills/review-branch/SKILL.md`, before the merge.
2. Read the diff and the review yourself; send real defects back to the worker (SendMessage) or repair small ones.
3. Merge the epic's branch into `main` (`git merge --no-ff epic/<number>`), run `scripts/gate.ps1 -Merge` (`-Full` at a milestone, when the town's hash moved, and when the owner asks: decision 496), re-record moved hashes once with `UPDATE_GOLDEN=1`, and read the difference of the golden files: every change must be one the packet meant.
4. If the packet draws something, look at the pictures.
5. Update the documents: decisions in section 4 of `docs/FOUNDATION.md` with dates, the state in the brief. Comment on the issue: commit, what was run with its result, what was not checked; close it when its "Done when" is met. No cost figures.
6. Commit, push (`gh auth switch -u ppotepa`, push, `gh auth switch -u clickbytes`), and, when nothing of the epic is under way, remove its worktree, branch and build folder (AGENTS.md, "One epic, one worktree").

## Handback (light rules, from 2026-12-16)

The owner switched off the long pipelines. A worker hands back a commit on the epic's branch that is ready to go to `main`:

1. `main` is merged into the epic's branch by the coordinator alone, never by a worker.
2. Run `cargo test -p <crate>` for every crate you changed and `gate.ps1 -Fast`. No `-Full`, no `-Measure`, no run over 10 days (one 100-day release run only where the packet says so).
3. Do not re-record goldens. List each failing pin with the changed lines, old and new, judged better / same / worse. Worse means fix it before handback.
4. Put into the report what exists now, where, how it is tested and what is left; the coordinator writes it into the issue. Add no document.
5. Never run `cargo fmt` or rustfmt; never run a bare `python -`; build only in the epic's target folder outside the repository.
6. Report in at most 150 words: files, tests, failing pins, what is left.

A reviewer (a separate Sonnet agent, skill `review-branch`) reads the diff, runs the branch's tests and answers MERGE or FIX with a list. The coordinator takes only what got MERGE, and comments on their issues.
