# P2 · R5 wave 7 (mcl/**, plan/**) · code only, nothing run

**1. witness_b `it_is_bound…` · BLOCKED (outside my files; test unchanged)**
Panic at witness_b.rs:47: `two.ambiguous_ref` false. Cause: english/reference.rs `pick_kind` (P1). The last line is the axe's delivery, so the axe gets +40 (mentioned last): 110 vs 66, margin 44 ≥ 15, no tie. The test matches card .07 (HANDOFF:146), so it stays. Owner decides: P1 stops the last-line bonus breaking a tie, or the card makes the last-line item the focus and the test moves to a neutral last line (recency gives margin 4, a tie).

**2. "two flour" · BLOCKED (P1)**
No MCL unit node is missing: `Ent::Desc{Flour, count 2}` is valid, and mcl has no nodes.rs. A unit concept would change the legend and wire (docs/mcl-legend.tsv), so it is not mine. The refusal is english/plan.rs:289. The unit is added only with a voice (constructions/simple/nodes.rs:113, `set.is_some()`), so the voiceless gate writes "two flour". P1 must say a unit that reads back, or READS_BACK_AT_LEAST (5076) falls.

**3. TurnReadings::standing · PATCHED_PENDING_VALIDATION**
Files: plan/validate_tests.rs (new `a_conversion_gap_alone_passes_the_line_on_and_any_other_answer_with_it_refuses`; old code gives Refused); plan/listener.rs, plan/turn.rs (docs said PassedOn means "no gap"). Organic: yes. Diff: diffs/p2-wave7.patch. No new files.
Callers agree: compat.rs and graph::standing (P1), town select.rs:22, one.rs:71, interpret.rs:279. english/port/listener.rs needs no change.
