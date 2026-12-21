# Audit 2026-12-20 (Lingua migration and dialogue controller) - flow graph

Source: the owner's audit of concat.zip, decision PARTIAL. Four agents: S1, S2 (Sonnet, medium), H1, H2 (Haiku).
Lead (the coordinator) alone integrates and records. All on `main`, no worktrees, nothing compiled or tested
until the owner says "sprawdź" (gate G1). Rules: COMMON.md. Packets: S1.md S2.md H1.md H2.md. Reports: reports/.

```mermaid
flowchart TD
  N0["N0 lead: checker patch, App. A (silence skips effects)  DONE"] --> H1
  N0 --> S2
  subgraph WAVE1 [Wave 1 - parallel, disjoint files]
    S1["S1 Sonnet: effects lane (L1, P0)\nTakeMeat Queued->Applied/Rejected, TakeUp/Accept,\nmodality 'You have/can have the meat', save+replay sale, receipts growth\ncrates town + app-game"]
    S2["S2 Sonnet: semantic oracles (L5, L4 part)\ngraph-relation oracle (renumbering safe), W08 W09 X12-X15,\nW10 split AskIf/AskWh, product+quantity follow-ups\ncheck-talk.py oracles, exchange-controls.txt, test_check_talk.py"]
    H1["H1 Haiku: run()-level tests (L5, P0)\nsilence x4 effects, missing/duplicate fields, answer where silence due,\nall actors, mutation coverage\nNEW scripts/test_check_talk_run.py"]
    H2["H2 Haiku: verify + specs (read-only repo)\nA: each audit finding vs working tree (CONFIRMED/CHANGED/NOT FOUND)\nB: specs for L2 (Owe/Pay/Lend/Borrow, Bake), L3 (Steal), L4 (open roles)\nreports/ only"]
  end
  S1 --> J1
  S2 --> J1
  H1 --> J1
  H2 --> J1
  J1{"J1 lead: read diffs, cross-check\nS2 oracle vs H1 tests (same run() contract)\nH2 reads S1/S2/H1 diffs by checklist"} --> G1
  G1(["G1 owner: 'sprawdź'\npython -I scripts/test_check_talk*.py, then gate -Full, exchange suite, T01-T24"]) --> W2
  W2["Wave 2 (after G1 numbers):\nL2 data frames, L3 Steal kept in nesting, L4 open-role set,\nrunning of exchange suite red-before-green"]
  J1 --> LOG["lead: LOG.md entry, report % left"]
```

Dependencies that matter: H1 and S2 both read check-talk.py; S2 owns it, H1 only reads (run() signature
`run(case, engine, out) -> (case, rows)` and `cases(text, exchange=True)` are frozen for both).
S1 touches no Python. H2 touches no repo file.

Deferred on purpose (need G1 numbers or a compiler): L2 data apply (world pack and worldgraph goldens),
L3 Steal/Take in lingua, L4 turns.rs open-role set, Bake from one recipe.

## Wave 2 (owner: "kontynuuj aż skończysz", 2026-12-20; still nothing compiled or tested)

```mermaid
flowchart TD
  W1["Wave 1 committed b27b5ba"] --> SA & SB & HA & HB
  SA["SA Sonnet: L4 open roles + if-fast-path\ncrates/town/src/turns.rs, speech.rs (topic passing ~1845-1855 only), lingua english/turns.rs"]
  SB["SB Sonnet: L3 Steal kept, Take as view + TakeUp/Accept settle (S1 leftover)\nlingua english/frame.rs general.rs concepts.rs, town answers/news.rs people.rs, app-game lib/board if needed"]
  HA["HA Haiku: L2 data + Steal-as-method\nworld/packs/core/frames.txt, concepts/80-activities.txt, worldgraph tests (add only)"]
  HB["HB Haiku: Bake from one recipe\ncrates/town/src/answers/frames_q.rs (+ its tests)"]
  SA & SB & HA & HB --> J2["J2 lead: read diffs, commit by lane, LOG, memory"]
  J2 --> G1(["G1 owner 'sprawdź': golden re-record (frames.tsv), gate -Full"])
```
File ownership: HA alone edits frames.txt (the Steal-method lines too, so SB does not touch it).
speech.rs is touched by SA (one region) and SB (TakeUp/Accept settle only): single small Edit calls, re-read before each.
Out of scope on purpose: a new Outcome variant that clears a relation (Pay cannot clear a debt yet), spoken-thanks-after-rejection.
