# Project instructions

@AGENTS.md

The section "How we keep it quick" in AGENTS.md is how work goes here from 2026-12-25: workers write and check narrowly, the coordinator builds, looks and merges each packet at once, shows it to the owner, and keeps looking for what can be done better.

The required tools section in AGENTS.md applies to Claude and all delegated workers. Use CodeGraph through MCP first in indexed checkouts, passing the absolute checkout root as `projectPath` to `codegraph_explore`. Use RTK for shell commands, including `rtk proxy codegraph explore` if MCP is unavailable. Limit direct file reads to missing or unindexed context and report tool failures.

Every git worktree of this repository, the coordinator's and each worker's, is an indexed checkout from its first minute: right after `git worktree add` run `codegraph init -y --local-only <worktree>` (the index stays out of git), give each delegated worker its worktree path as `projectPath`, and run `codegraph sync <worktree>` after many edits (owner's instruction of 2026-12-21).
