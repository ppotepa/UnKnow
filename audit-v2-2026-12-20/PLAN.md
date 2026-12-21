# AUDIT MASTER v2 - coordinated flow graph

Source: the owner's "UnKnow AUDIT MASTER v2 (Lingua, Mind i Overmind)", pasted 2026-12-20. Its sections are cited as §1-§12.
Team (owner's order 2026-12-20): the lead (coordinator, audit role L1, checks all work) and five agents at medium effort: 2 Sonnet (S3 mind and Overmind, S4 validator) and 3 Haiku (S1 world and metadata; S2a Lingua route map and counts; S2b known set and held-out design). No git worktrees. No compiling and no tests until the owner's green light; Phase 1 is documents only.
State when written: `main` = `origin/main` = `39e1cff`, not compiled since the audit waves and the g5 merge.
Status: context gathered, packets written (COMMON.md, S1-S4.md). Nothing runs before gate G0.

## Lanes

| Agent | Audit role | Owns (writes only here) | Scope |
|---|---|---|---|
| Lead | L1 integration | `manifest/`, `runs/<sha>/` layout, `report/` | G0-P0-A0 freeze and builds, joins J1/J2, the 7 answers, the final report |
| S1 | L2 world + effects | `lanes/S1/`, copy `F:\ukaudit\S1` | §3 world rows, §5 metadata and 6 extensions, §8 effects, T08 T17 T18 T20 T21 T22 T23, M01-M10 |
| S2 | L3 grammar | `lanes/S2/`, copy `F:\ukaudit\S2` | §3 Lingua rows, §4 procedurality, mandatory pairs, T01 T02 T05 T06 T07 T09 T13-T16, S*, B*, C*, W01 W02 W10a W12 X12 X15 |
| S3 | L4 Mind + Overmind + dialogue | `lanes/S3/`, copy `F:\ukaudit\S3` | §3 NPC/society/return rows, §6 A/B, §7 A-H, T03 T04 T10 T11 T12 T19, W10b-d W12b W17 W18a/b, client vs headless, §12.4-12.5 campaign and long sessions |
| S4 | L5 independent validator | `lanes/S4/`, `manifest/criteria.json` | C0 criteria frozen first, §2 exam honesty, the observations adapter, check.py and evidence.py, blind grading, T24, §10 note, §12.7 human-study package, review of S1-S3 |

The L1 cases of §12.3 are split by competence: T01 T06 T07 T09 go to S2 (reading), T08 T20 T21 go to S1 (effects). The lead keeps integration only, to keep its turns few.

## Graph

```mermaid
flowchart TD
  G0(["G0 owner: 'sprawdź',\ngreen main first (yes/no), copies on F: allowed (yes/no)"])
  G0 --> P0
  P0["P0 lead (+ S1 town/app-*, S2 lingua/worldgraph if errors are many):\nmake main green: compile, fix merge errors, gate -Full,\nUPDATE_GOLDEN=1 once by the lead, commit SHA_ref (push only on the owner's word)"]
  P0 --> A0
  A0["A0 lead: freeze\nextract kit (extract.py, sha256), manifest: SHA, dirty diff, rustc -Vv, cargo metadata,\nflags and profiles read from code, input hashes, seeds 1 2 3,\nrelease builds REF=e9795c0 and HEAD=SHA_ref, binary hashes"]
  A0 --> C0
  C0["C0 S4: criteria frozen BEFORE any result\n§9 thresholds, §12.6 counting, allowed alternatives,\nexpected graphs for 60 cases + T01-T24 from cases.json/anchors.tsv,\nmutation list; criteria.json sha256 into the manifest"]
  C0 --> A1 & M1 & M2 & M3
  A1["A1 S4: is the exam honest (§2)\ncheck.py self-test, probe8.py, git apply --check checker8.diff,\ninventory --out/--compare, test_check_talk*.py,\nindependent MCL reader, one-field mutations both ways, W10 split"]
  M1["A2 S1: route map, world rows (§3)\nworldgraph source, ledger, handle, reply\n+ metadata inventory vs compiler export (§5)"]
  M2["A2 S2: route map, Lingua rows (§3)\nport, turns, frame, questions, plan/turn\nreader and fallback counters: legacy count with denominator"]
  M3["A2 S3: route map, NPC + society + return rows (§3)\nmind, minds, motive, hear, overmind, chain, leader, council\nChain::new reachability, OBSERVER_ONLY marks"]
  A1 & M1 & M2 & M3 --> J1
  J1{"J1 lead: oracle trust + merged route map\nfirst broken edges become the A4/A5 targets"}
  J1 --> R1 & R2 & R3
  R1["A3 S1: T08 T17 T18 T20 T21 T22 T23, M01-M10\nexchange / fixed / complex suites, effect fields"]
  R2["A3 S2: T01 T02 T05 T06 T07 T09 T13-T16\nS* B* C* W01 W02 W10a W12 X12 X15, mandatory pairs (§4),\nthe original Wina dialogue in 6 world states"]
  R3["A3 S3: T03 T04 T10 T11 T12 T19\nW10b-d W12b W17 W18a/b, game client x3 vs headless (§1)"]
  R1 --> X1 --> E1
  R2 --> H2 --> L2 --> X2
  R3 --> N3 --> C3
  X1["A4 S1: 6 data-only extensions in the copy (§5)\nbefore / diff / rebuild / after / negative / revert,\nnew physical primitive note, compile-error diagnostics, ID stability"]
  E1["A5 S1: effects and persistence (§8)\nlast-loaf race, reach lost after queue, save/load, same op id"]
  H2["A4 S2: held-out set written after the freeze\n300 inputs, >=60 by hand, 10 families x 5 ops x 6 variants,\nexpected meaning for each"]
  L2{{"lock S4: hash of the held-out set\nand its expected meanings before any run"}}
  X2["A4 S2: run held-out, round trip by a second listener,\nsingle-rule ablations, limits p50/p95/p99"]
  N3["A5 S3: mind A/B pairs (§6), Overmind A-H (§7)\ncausal path or the first broken edge"]
  C3["A6 S3: campaign 1000x25 paired + live (§12.4),\n10 families x 6 scenarios, 3 meetings over days, 3 x 50 turns (§12.5)"]
  R1 & R2 & R3 & X1 & E1 & X2 & N3 & C3 --> V
  V["V S4, as each lane delivers: observations adapter (one projection per structure,\nno switch on a test id), check.py --actual, evidence.py per profile x seed,\nblind grading without build labels, T24, review of the lane"]
  V --> J2
  J2{"J2 lead: gates PASS / FAIL / PARTIAL / UNVERIFIED with full denominators,\nthe 7 answers, S4 second run reproduces (A7)"}
  J2 --> OUT
  S4H["S4 in parallel: §10 note (NIE USTALONO without proof),\n§12.7 protocol, forms, power simulation, empty blind.csv"] --> J2
  OUT(["A7 to the owner: report/AUDIT-REPORT.md + raw-log manifest\nTECHNICAL and demo readiness; HUMAN = UNVERIFIED"])
```

## Gates and what each waits for

| Gate | Who | Passes when |
|---|---|---|
| G0 | owner | "sprawdź" said, the two choices made (the kit is done: rebuilt byte-exact from the paste on 2026-12-20, see KIT-NOTE.md) |
| P0 | lead | `gate.ps1 -Full` green on the new SHA, goldens re-recorded once; skipped if the owner audits the current state as is |
| A0 | lead | every later measurement can be traced to SHA, profile, seed, binary hash |
| C0 | S4 | `criteria.json` hashed into the manifest before anyone reads a result |
| J1 | lead | A1 says which oracles can be trusted; the three route maps are joined |
| lock | S4 | held-out inputs and expected meanings hashed before S2 runs them |
| J2 | lead | every gate of §9 has a verdict, every case a row, S4 reproduced the key runs |

A3 runs may start before A1 ends, but no verdict is final until A1 has judged its oracle. A blocked gate does not stop the independent nodes (§12).

## Common rules

See `COMMON.md`. In short: measure, do not fix; the repository is read-only for every lane; instrumentation lives only in the lane's detached copy with its patch saved; builds only on F: after the lead's "BUILD OK"; evidence only under this folder; every number has a denominator and a provenance; a non-PASS has a cause (`engine`, `data-gap`, `kit-stale`, `no-observable`, `harness`); S4's criteria are frozen and hashed before any result; HUMAN stays UNVERIFIED.

## Evidence layout

```text
audit-v2-2026-12-20/
  PLAN.md  COMMON.md  S1.md S2.md S3.md S4.md   (packets, written after G0)
  kit/                 extracted with kit-extract.py, sha256 checked (KIT-NOTE.md)
  manifest/            manifest.json, criteria.json, profiles.json
  runs/<sha>/<profile>/<seed>/   plan.json results.json observations.json traces/
  lanes/S1..S4/        scripts, copies/*.patch, reports
  report/              AUDIT-REPORT.md, raw-log manifest with hashes
```

## What the context pass found (2026-12-20, read-only, four Sonnet agents; every item is `[code]` or `[docs]` in `lanes/*/CONTEXT.md`)

Kit against the repository:
- `checker8.diff` is already inside `scripts/check-talk.py` (the `run()` hunk of `b27b5ba`). `probe8.py` therefore tests the patched checker; S4 compares it with the pre-fix file.
- `kit/inventory.py` raises at `validate()` on `world/packs/core/frames.txt:151` (`predicts clears owes payer coin`, from wave 3). S4 adapts only that technical layer, with the diff shown.
- `kit/catalog.json` and the matrix `bindings_review.tsv` are the `e861d90` reference: the matrix still lists frame `give` for pay, lend, borrow and owe. Expected differences: frames `owe`, `pay`, `lend`, the `steal` view and sense, input hashes.
- `crates/worldgraph/tests/golden.rs` expects 37 frames and HEAD has 40; `golden/frames.tsv` was not re-recorded after waves 2a and 3.
- Only about 21 of the 60 kit cases have a counterpart in `docs/dialogs/exchange-controls.txt` (38 scenarios and 60 `say` lines at HEAD, not 36 and 57). The S, B01-B06 and C inputs have no dialogue fixture.
- Kit case texts that the repository does not express: W18a/W18b (deep sleep; the repository's are a closing-hour case), W10b, W10d (`Unresolved`: only `Disputed` exists), W12b, M01 (`oven: true`; wave 2a removed the oven), B06 (no creditor role in `frame owe`), T18 (only a Sell supposition exists). These are `kit-stale` or `no-observable`, not engine failures, and are reported in their own column.
- Concepts and words absent from the data: Try, Walk, Rob, Accidental, Loan, Exchange, Deliver; sword, war, accident. These are `data-gap`.

Engine facts that shape the questions:
- Q2 (procedural meaning): `reader=turn` has three routes in town; `read_direct` is a Rust whitelist; `declined` is never read in town. `/parse` uses `everything()`, a resident uses `Concept::every()`.
- Q3 (extension by data): `Recipe` and the oven are in Rust; only the `trade` contract is evaluated at run time; `TRADES` is a closed list without a baker. A new pack under `world/packs/` enters the game with no code edit.
- Q6 (chat to Overmind): the leader's picture is fed by simulation reports and board notices only; nothing carries a typed line or a rumour to it. Variants B-F of §7 cannot pass; only the downstream half can be tested by direct injection. `Chain::new` is live (headless `main.rs:402`, game `tasks.rs:49`); `TownCouncil` has no non-test caller; trained weights are off in every profile.
- Headless never settles queued deeds (`settle_meat_gift` and `take_meat_orders` are called only by `app-game` and tests), so T21 and M08 need the game client probe or a copy. Headless prints no flag header; the proof of which features were on is argv plus expanded profile plus `/settings`.
- The exchange suite and the Python tests of the checker are not in `scripts/gate.ps1`.

Settled for the plan: paths use `F:\Build` for builds and `E:\uknown-lingua-evidence` for evidence; the kit's `D:/Temp` examples are not used. HUMAN stays UNVERIFIED.

## Packets

`COMMON.md` (rules, causes, evidence format), `S1.md`, `S2.md`, `S3.md`, `S4.md`. Each packet has Phase 1 (maps, designs, criteria: documents only) and Phase 2 (runs). A worker stops after Phase 1 and reports; the lead resumes it with "GO phase 2" through SendMessage, which keeps its context. Workers are started as plain Sonnet agents at medium effort with no `isolation` option, because each makes its own detached copy on F: when it needs one.

## Lead's own steps

- **P0** (needs "sprawdź"): `scripts/gate.ps1 -Full -Target F:\Build\uknown-lingua\audit-v2\p0` on `39e1cff`; repair merge errors; re-record the goldens once with `UPDATE_GOLDEN=1`; commit as `SHA_ref`, with the "not pushed" rule unchanged. If the owner prefers to audit the head as it stands, P0 is skipped and every failing pin is a recorded fact.
- **A0**: manifest with SHA, `git status`, `git diff` if dirty, input hashes (`kit.sha256`, the audit text, `Cargo.lock`, `docs/dialogs/*`), `rustc -Vv`, `cargo metadata`, profiles read from `town/profile.rs`, seeds 1 2 3, and release builds of `SHA_ref` and `e9795c0` (a plain `git archive` export to a folder on F:, no git worktree) with binary hashes. Phase 2 copies, only when a lane needs one: plain directory copies of `SHA_ref` at `F:\ukaudit\<lane>`.
- **J1**: S4's `A1-REPORT.md` decides which oracles are trusted; merge the three route maps; fix the list of first broken edges.
- **J2 and A7**: gates per §9 with both denominators, the seven answers, the TECHNICAL and HUMAN verdicts, a second reproduction by S4, the report in Polish (code and data names in English), raw-log manifest with hashes. Remove the copies.

## Lead's turn budget

The lead takes about seven turns: G0 to P0, P0 to A0, launching C0 and A2, J1 with the A3 launch, the A4/A5/A6 check, J2, and A7. Workers run in the background and report at node ends.
