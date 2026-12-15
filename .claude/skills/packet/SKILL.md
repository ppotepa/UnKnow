---
name: packet
description: Use when building work is handed to a worker agent in the uknown repository, to write the work packet the worker follows.
---

# Writing a work packet

## When to use it

Whenever building work is handed to a worker agent. The worker builds from the packet and nothing else.

## Before writing

1. The mechanism must already be described in `docs/FOUNDATION.md`, `docs/overmind.md`, `docs/lingua.md` or `docs/gameplay.md` (AGENTS.md rule 2). If it is not, write it there first; do not add a document for the packet. Record every decision in section 4 of the foundation with its date.
2. The coordinator writes the public interface the worker must implement, up front, as Rust signatures. The worker does not design it.
3. A packet is one crate or one module. Packets that run at the same time own different files.
4. Prefer fewer, larger packets. Do not spend a turn only to report status.

## Template

Fill in every part and send the text to the worker as it is.

```
Goal: <one or two sentences on what the crate or module must do>

Read first, in full: AGENTS.md; docs/FOUNDATION.md section 1; <exact sections of docs/overmind.md or docs/gameplay.md>; <any other exact files and sections>.

You own and may edit only: <exact crate or folder paths>. Nothing else is touched.

Interface (implement exactly these; add only what the tests need):
<Rust signatures>

Tests must show: <numbered list of behaviours, each one checkable>

Build and test from the repository root, in your own target folder, for your crate only:
  $env:CARGO_TARGET_DIR = "D:\Temp\<name>"
  cargo test -p <crate>
  cargo clippy -p <crate>
Finish with tests and clippy clean. If a crate that is not yours fails to compile, wait a minute and try again.

Standing rules (AGENTS.md):
- Never commit, push, stash or reset.
- Never edit another packet's files. If an interface must change, say so in your report and do not change it.
- Core crates: no floating point, no HashMap or HashSet iteration, no wall clock, no threads, no files, no network. Chance only through kernel::draw and its relatives; random draws are pure functions of the seed.
- No external crates.
- English in documents, code and game text.
- Originality: do not copy names, characters, art, music or layouts from any existing game.
- Do not name non-public repositories in files.
- No cost figures in reports.
- Build only into a target folder outside the repository, on a drive with at least 5 GB free (check C: and D: first; several sessions build at once and either can fill up), and delete it at the end. Never start a program that waits for typed input (a bare `python`, any prompt) and never leave a command running in the background whose output has no end: the output of a background command is written to C:, and on 2026-12-14 one such command filled the drive.

Report back in at most 150 words: files changed, deviations from this packet, tests run with totals, anything left undone. No questions back.
```

## Choosing the model

Use the cheapest model that can do the packet. Small models suit tables, fixtures and documents. Stronger models suit unsafe code, numerics and integration. Unsafe code belongs only in the platform adapter.

## After the worker reports

1. Read the whole diff yourself.
2. Run the full checks yourself: `cargo test --workspace` and clippy.
3. If the packet draws something, look at the pictures.
4. Update the documents: decisions in section 4 of `docs/FOUNDATION.md` with dates, the state of what changed in `docs/overmind.md` or `docs/gameplay.md`, and what was done in LOG.md. Log entries carry no cost figures (decision 34).
5. Only then commit.
