# HB: Bake requirement from one recipe (written, not compiled, not tested)

Scope: `crates/town/src/answers/frames_q.rs` only (code and its test module). No commit, no build, no tests run.

## What changed

- `Work::Needs` arm of `answer()`: when the activity's result maps to a recipe output (`recipe_of`), the answer comes from
  `Recipe::info()` instead of `r.value("material").or(tool)`. The old path stays for every other frame.
- `recipe_of(g, act)`: the activity's `result` (legend concept, e.g. bread) is matched to the `Recipe::ALL` entry whose
  `outputs` contain a kind with `concept_of(k).mcl()` equal to it. Bake: bread -> `Kind::Loaf` -> `Recipe::Bake`.
- `recipe_needs(recipe, lacking)`: all of `info.inputs` (flour 1, wood 1), plus `info.tool` when there is one and nothing is
  lacking. If some inputs are lacking, only those are named.
- `input_ent(k, n)`: concept via `crate::reply::concept_of(k)` then `.mcl()`; `Ent::Desc` with `count` only when n > 1
  (Bake has no count above 1, so both inputs are plain).
- `recipe_message(recipe, lacking)`: one `Need` statement per input (agent `Addressee`). Several are joined by
  `lingua::english::speech::asserted_together`, so one answer carries every input. Signatures of `answer`, `plan` and
  `read_reply` are unchanged, so callers outside the file need no edit.
- Lacking inputs: `making::missing(l, recipe, place, me)`, where `place` is the asked person's work place (`people[me].work`)
  and `l` is `Ground.living`. If `living` is None, nothing is lacking.
- Station: the oven (`has_oven`, ledger.rs:312) is not in `inputs` and is never named. Left out on purpose.
- Doc comment at the top updated for the recipe path.

## Needed outside this file (not done; I may not edit these)

1. `crates/town/src/answers/making.rs:196`: `fn missing` must become `pub(crate) fn missing`. Until then frames_q.rs does not
   compile (it imports `super::making::missing`).

## Risks and deviations

- `asserted_together` returns None for a join it cannot make; then `answer` returns None for Bake (no fallback to a single
  input). Not verified.
- Wording of the joined answer ("You need flour and wood" or similar) was not checked; the realiser is not run here.
- Existing test `an_answer_with_only_the_legend_in_it_reads_back_as_the_same_message` reads the Needs answer back and
  compares with `spell()`. For Bake the answer is now a conjunction; if the reader does not return the same conjunction, that
  test fails. Not verified.
- Lacking tools are not detected: `making::missing` checks inputs only, so a missing tool is named only through the "nothing
  lacking" list. Affects Saw (tool Saw); Bake has no tool.
- Place for "lacking" is the asked person's workplace. making.rs uses the tavern for the cook; the two can differ.
- `worldgraph/tests/golden/frames.tsv:13` still says `instrument=hammer/anvil/tongs` for bake. Not owned here; the recipe
  path ignores that instrument for Bake, so the golden row is stale but harmless to this answer. Coordinator re-records.

## Tests added (in frames_q.rs test module)

- `bake_is_the_recipe_of_the_bread_activity_and_makes_three_loaves_as_the_ledger_says`: `recipe_of` gives Bake; `Bake.outputs == [(Loaf, 3)]`.
- `bake_names_flour_and_wood_and_not_the_oven`: joined message validates; text has flour and wood; no "oven".
- `a_baker_without_wood_is_told_of_wood_and_not_of_flour`: `recipe_message(Bake, [Wood])` names wood, not flour.
  This is at the message level with a given lacking list, not end to end through a fixture person with stock.
- `a_recipe_with_a_tool_names_the_tool_only_when_nothing_is_lacking`: Saw gives wood 2 + saw 1; with wood lacking, wood only.

## Left undone / not verified

- Nothing compiled, no tests run. Re-read once for types (Option `?` usage, `Ent::Desc` fields, `plan_of_message` and
  `asserted_together` signatures, `mcl()` on english `Concept`, `Recipe::ALL` by value, `Graph::names_of`/`fixed`).
- No end-to-end check that a real resident lacking wood gets "wood" from `answer()`.
