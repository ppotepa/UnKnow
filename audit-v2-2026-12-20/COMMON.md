# COMMON rules for every audit packet (S1-S4)

Read this file first, then your own packet. Source of the audit: `UnKnow_AUDIT_MASTER_v2_PL.md` in this folder (Polish; cited as §1-§12). The kit is in `kit/` (byte-exact, `kit.sha256`). The plan and graph are in `PLAN.md`. Your own lane context is `lanes/<lane>/CONTEXT.md`; the other lanes' contexts are there too, read-only for you.

## 0. What this audit is

A measurement of the version as it stands. It answers seven questions (§ "Misja i granice") with evidence. It does not repair anything. A result that looks bad is a result. Do not tune a case, an expectation or a threshold so that a lane scores better.

## 1. Frozen references

- `SHA_ref` is written to `manifest/manifest.json` by the lead at node A0. Until that file exists, nothing counts as a measurement.
- Two builds exist after A0, made by the lead (never by you): `F:\Build\uknown-lingua\audit-v2\ref\` holds the release binaries `uknown-headless.exe` and `uknown.exe` of `SHA_ref`, and `...\ref-e9795c0\` those of the historical reference `e9795c0`. Their sha256 are in the manifest. Measure with these files. A result produced by another binary must say which.
- Profiles are those of `town/profile.rs` (`full`, `dev`, `dev-talk`, `dev-economy`, `dev-leader`, `dev-mind`) plus `limited-vocab` where a lane defines it. A result names its profile and seed. Default seeds are 1, 2, 3.

## 2. The repository is read-only for you

- Never edit, commit, stash, reset, rebase, checkout or merge in `E:\Git\uknown-lingua`. Never push. Never run `cargo fmt`.
- **No git worktrees (owner's order, repeated 2026-12-20).** In Phase 1 there are no copies at all. If Phase 2 needs a copy for instrumentation, ablations or data extensions, the lead makes it as a plain directory copy (robocopy without `.git` and `target`) at `F:\ukaudit\<lane>`, after the owner's green light, and removes it at the end. Every change in a copy is saved as a patch (`diff -ru` against the pristine copy) in `lanes/<lane>/copies/<name>.patch` with a one-line purpose in `lanes/<lane>/copies/INDEX.md`. A result obtained in a copy says so and names the patch.
- Counters you add to the copy must not enter any hash or digest (`hash_into`, state digests). A copy whose digest differs from `ref` on an unmodified scenario is itself a finding; stop and report it.
- Goldens (`golden/`, `crates/*/tests/golden`) are not re-recorded. A pin that fails on `SHA_ref` is a measured fact: record it, do not repair it.

## 3. Builds and resources

- All build output on F:. For every build or test invocation set, in that process: `CARGO_TARGET_DIR=F:\Build\uknown-lingua\audit-v2\<lane>\target`, `TEMP` and `TMP` = `F:\Build\uknown-lingua\audit-v2\tmp\<lane>` (create it), `CARGO_BUILD_JOBS=3`. Check free space on F: before a build (at least 20 GB).
- **No compiling, no tests, no engine runs, no kit checkers (`check.py`, `probe8.py`, `inventory.py`, `evidence.py`) and no repository test scripts until the lead's message "BUILD OK"** (the owner's green light, given by the owner only). Before it you read, and you write documents and scripts under `lanes/<lane>/`. A script you write may be run before then only if it merely reads repository data files or documents and writes under `lanes/<lane>/`; say so in the report.
- The release profile is slow (`opt-level z`, fat LTO). For quick loops you may use `cargo test -p <crate>` (test profile). Any number you report as a measurement of the shipped game comes from a release build of the same profile as `ref`, or from `ref` itself.
- Never leave a command running in the background. Give every command a timeout. Never start a program that waits for typed input.
- Report the exact path on F: of every binary and log you produce.

## 4. Tools

- CodeGraph first for code: `codegraph_explore` with `projectPath` = `E:\Git\uknown-lingua` (load it with ToolSearch if it is deferred). If it returns noise or truncates, say so and fall back to Read/Grep; a fallback is reported, not hidden. In a copy, query with `projectPath` of the copy only if it has its own index; otherwise use the main checkout for reading and the copy for running.
- Shell through `rtk`; use `rtk proxy <cmd>` whenever exact output or an exit code matters (all measurements).
- Python: always `python -I`. Scripts you write go in `lanes/<lane>/scripts/`. Never run a bare `python -`.

## 5. Evidence

Root: `E:\uknown-lingua-evidence\audit-v2-2026-12-20\`. Your lane writes only under `lanes/<lane>/` (and, for S4, `manifest/criteria.json` and `lanes/S4/…`). The lead writes `manifest/`, `runs/` and `report/`.

- Every command that produces a result: save command line, working directory, environment that matters, stdout, stderr, exit status and wall time, in `lanes/<lane>/logs/<node>-<n>.log`. Keep first attempts and failures. Never overwrite a log; add a new number.
- Every number carries its denominator and its provenance: `reproduced` (run by this audit, log named), `historical` (read from a file or LOG.md, cited) or `inferred` (read from code, cited file:line). Do not mix them in one figure.
- Missing is `UNVERIFIED` or `NA` with a reason. Never fill an observation with the expected value. Silence needs its reason and the before and after state.
- Observations for the kit's checker: one flat JSON object per case, in `lanes/<lane>/observations/<case-set>.json`, keys exactly as in `kit/cases.json` `expect`, plus `id` and `trace` (a relative path to a file that holds the raw evidence). The adapter that produces them is S4's (`lanes/S4/adapter/`); lanes S1-S3 deliver raw traces and say, per case, how the raw trace maps to each field, and S4 builds one projection per structure type with no switch on a case id.
- Case results use this record (JSON lines in `lanes/<lane>/results/<node>.jsonl`): `id`, `profile`, `seed`, `binary` (sha256), `status` (PASS FAIL PARTIAL UNVERIFIED), `cause` (see §6), `reason` (one sentence, required), `trace` (path), `sha256` of the trace, `provenance`.

## 6. Cause of a non-PASS (decided and frozen by S4 at C0; used by all lanes)

Reading the lane contexts showed that part of the kit does not fit the current repository. A failed or unverified case must say which of these it is, because they mean different things for the seven questions:

| cause | meaning |
|---|---|
| `engine` | the engine had what it needs and produced a wrong or unsupported result |
| `data-gap` | the concept, word or frame the case needs is not in the data (for example no legend concept for Try, Walk, Rob, Accidental, Loan, Exchange, Deliver; no word "sword", "war", "accident") |
| `kit-stale` | the kit case describes a scene or contract that the repository does not express (for example kit W18a/W18b deep sleep vs. the repository's closing-hour w18a/w18b; M01 expects an oven; B06 expects a creditor role that `frame owe` does not have; the kit matrix still lists `give` for pay/lend/borrow/owe) |
| `no-observable` | the engine shows no output from which the expected field can be read (for example headless never settles queued deeds; no `Unresolved` verdict exists, only `Disputed`; `DeedTrace.why` is not printed) |
| `harness` | the audit's own driver or adapter failed |

A case with cause `data-gap`, `kit-stale` or `no-observable` is never counted as PASS and never silently dropped. Gates report both denominators: all cases, and cases the engine could be judged on.

## 7. Stage protocol

- Phase 1 and Phase 2 of a packet are separated. After Phase 1 you stop and send your report. The lead resumes you with "GO phase 2" (SendMessage). Do not start Phase 2 on your own.
- Dependencies are in `PLAN.md`. If something you need is not there yet (a manifest, a binary, S4's criteria hash), report it and continue with independent work; do not invent it.
- S4's criteria (`manifest/criteria.json`, hashed in the manifest) are fixed before any result exists. No lane changes them. A lane that thinks a criterion is wrong writes the objection to `lanes/<lane>/objections.md` and measures against the criterion as it stands.

## 8. Rules from the project (AGENTS.md)

English in documents, code and data. No floating point in the core crates of any copy you build for a scenario that is meant to be deterministic; no hash-map iteration, no clock, no threads, no files, no network there. No external crates. Do not name non-public repositories. No cost figures. The model never decides outcomes: do not "fix" an engine answer by wording.

## 9. What you must not do

Publish, push, send messages or recruit anyone; run a human study or simulate participants; read `manifest/criteria.json` before the lead's "GO phase 2" (S1-S3; it exists only after C0 and its hash is in the manifest, so every lane measures against the same frozen text); look at another lane's results before your own for the same case are saved; change a case so it passes. The T01-T24 case texts and the full wording of each chapter are in `UnKnow_AUDIT_MASTER_v2_PL.md` §12.3 and the chapters; read the sections your packet names, not the whole file at once (it is 237 KB).

## 10. Report (at most 150 words, as the last message of each phase)

Files written (paths), counts with denominators and provenance, anything not checked and why, objections, the next node your result unblocks. No questions back; if blocked, say what you need and continue with what is independent.
