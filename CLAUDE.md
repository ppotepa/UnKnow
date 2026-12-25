# Project instructions

@AGENTS.md

The section "How we keep it quick" in AGENTS.md is how work goes here from 2026-12-25: workers write and check narrowly, the coordinator builds, looks and merges each packet at once, shows it to the owner, and keeps looking for what can be done better.

**CodeGraph and RTK are required in every task** (the owner, 2026-12-25; the section "Required tools" in AGENTS.md has the rules in full). They hold for Claude and for all delegated workers:

- `codegraph_explore` with `projectPath` = the absolute root of the checkout comes before any Grep, Read, `rg` or `sed` on code, also when the file is known; what it returns counts as read. Without MCP: `rtk proxy codegraph explore`.
- `codegraph callers` or `impact` before a shared symbol is changed; `codegraph sync` and `codegraph affected` after it, to choose the tests.
- Shell commands go through RTK; the hook covers plain ones, `rtk` or `rtk proxy` is written by hand where it does not.
- Every worktree is indexed from its first minute: `codegraph init -y --local-only <worktree>` right after `git worktree add`.
- A report names every fallback and its reason.
