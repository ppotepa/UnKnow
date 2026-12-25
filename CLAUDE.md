# Project instructions

@AGENTS.md

The section "How we keep it quick" in AGENTS.md is how work goes here from 2026-12-25: workers write and check narrowly, the coordinator builds, looks and merges each packet at once, shows it to the owner, and keeps looking for what can be done better.

**One epic, one worktree** (the owner, 2026-12-25, decision 502; the section of that name in AGENTS.md has the rules in full). A hard limit, for Claude and for all delegated workers:

- An epic has at most one git worktree beside the main checkout: folder `unknow-e<number>`, branch `epic/<number>`. `git worktree list` comes before `git worktree add`; when the epic has one, the work goes on in it.
- Never start an agent with `isolation: "worktree"` and never use `EnterWorktree` for a packet. Workers share the epic's worktree, each with its own files, and commit by path.
- No worktree for a merge, a review, a measurement or an experiment.
- The worktree goes, with its branch and its build folder, in the turn in which the branch is in `main` and nothing of the epic is under way.

**CodeGraph and RTK are required in every task** (the owner, 2026-12-25; the section "Required tools" in AGENTS.md has the rules in full). They hold for Claude and for all delegated workers:

- `codegraph_explore` with `projectPath` = the absolute root of the checkout comes before any Grep, Read, `rg` or `sed` on code, also when the file is known; what it returns counts as read. Without MCP: `rtk proxy codegraph explore`.
- `codegraph callers` or `impact` before a shared symbol is changed; `codegraph sync` and `codegraph affected` after it, to choose the tests.
- Shell commands go through RTK; the hook covers plain ones, `rtk` or `rtk proxy` is written by hand where it does not.
- The worktree of an epic is indexed from its first minute: `codegraph init -y --local-only <worktree>` right after `git worktree add`.
- A report names every fallback and its reason.
