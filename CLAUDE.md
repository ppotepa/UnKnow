# Project instructions

@AGENTS.md

The required tools section in AGENTS.md applies to Claude and all delegated workers. Use CodeGraph through MCP first in indexed checkouts, passing the absolute checkout root as `projectPath` to `codegraph_explore`. Use RTK for shell commands, including `rtk proxy codegraph explore` if MCP is unavailable. Limit direct file reads to missing or unindexed context and report tool failures.
