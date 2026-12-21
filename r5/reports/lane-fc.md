# F-C wave 6: the Clarify cascade. PATCHED_PENDING_VALIDATION (no cargo run). Diff: diffs/FC-cascade.patch

## Root cause
`TurnReadings::standing()` (plan/turn.rs:255) counts every gap as a refusal. The English turn reader gives `Gap::Conversion`
(links.rs `moves_of`, `Err(gap)`) for a reading it holds but cannot state as an MCL meaning without loss (pin_heard: "See you
later!" lost [role], "Are you sure?" and "You're right." lost [quality], embedded reports, "How much would you pay me...").
Such a line has no turn and one Conversion gap: old standing was already "Refused", but until wave 2 it did not matter:
R4 `analysis_for` kept the attached English analysis (`(Some(kept), _) => kept`) and select.rs refused only when `base == default`.
W1/H8 made the standing decide first (compat.rs:43 strips the analysis to repair hints) and select.rs:22 takes `refused` from
standing, so `interpret_one` skips `dialogue::candidates`, `personal_ask`, the family reader and composition. Result: Clarify
for every line only the legacy reading covers (Farewell, Accept "Are you sure?", "You're right.", the pin_said rows, attention/
clarification/delivery/quotes/hours rows that say such a line; "Yes." and "No, thank you." follow on the changed context).

## Fix (organic: yes, typed gaps only)
- turn.rs `standing`: a Conversion gap alone (no turn, no other gap, no cut search) is no answer about the line: PassedOn, so the
  attached older reading stays (`analysis_for` clones `kept`). Any other gap, or a cut search, still refuses.
- select.rs: the composition reader is skipped on `refused` (the standing), not on "turns empty and any gap" (it would have
  skipped it for Conversion-only lines again).
- rows_b.rs: "parent" and "sibling" rows placed before "mother"/"sister" (same concepts 320/321; the realizer takes the first
  noun of a concept; own.rs says no sex is modelled). Fixes family_is_the_household. Risk: lexicon/inventory order goldens.

## Not done
Hello 🙂 (Unknown gap: not shown to be this cause), "I do not steal it." (legacy reading has `frame: None`; reaction.rs reads
"no frame" as plain past: needs the reader to attach the frame), "How much bread is left?" (needs a turns.txt construction).
Still unverified: overhear/motive::flour (families.txt/binding fix by F-L).
Expected to clear: pin_said x3 rows 011/052/073/102/117, delivery, attention x3, clarification, quotes x2, language hours x3,
settlement a_yes, testimony; goldens may still need re-record.
