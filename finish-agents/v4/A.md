# Lane A: language (`crates/lingua/**`)

Do one round per message from the lead. Read COMMON.md first.

## Round 1: packet Z3 (PLAN.md lines 95-126)
Do it as written there, with these corrections:
1. Concepts: 13 new ones, at the end of everything, in this order: `Dragon` (Class::Animal), `King` (Person), `Sea` (Place), `Capital` (Place), `Mountains` (Place),
   `Legend` (Thing), `Exist` (Event, signature `agent [place time]`), `Grandfather` (Person), `Grandmother` (Person), `Refuse` (Event, `agent [theme topic recipient]`),
   `East`, `South`, `West` (Place, like `North`, row 317 of `table.rs`). `Animal` exists (P7). Then: `CONCEPTS` 343 -> 356, `Concept::MORE` 136 -> 149
   (`concepts.rs:313`, last line of the list at 324), `mcl()` numbers 343..=355 after `Animal => 342` (line 600), `is_verb` for `Exist`, `Refuse`, and every
   count that a test or a header states (`grep -rn "343\|136" crates/lingua/src/mcl crates/lingua/src/english/*inventory* crates/lingua/src/mcl/legend.rs`; only the counts that mean these tables).
   Rows in `docs/mcl-legend.tsv`. The pattern to copy is commit `cbfd29f` and the earlier one that added `Notice` .. `Animal`: `git log --oneline -S'"Animal", class' -- crates/lingua/src/mcl/table.rs`, then `git show <it> -- crates/lingua` shows every file a concept goes through (lemmas, entries, lexicon, dict).
2. `dict.rs`: `Dragon => [KindOf: "Animal", FoundAt: "Mountains"]`, `King => [KindOf: "Person"]`, `Grandfather`/`Grandmother => [KindOf: "Person"]`, `Sea`, `Capital`, `Mountains => [KindOf: "Place"]` if `Place` is a row target there, `Legend => [KindOf: "Thing"]`.
3. `Ent::Kind`, `Ent::Canon`, `Source::Legend`: all matches. Non-test places found: lingua `mcl/{text,bytes,valid,canon,context,compare,ladder,rungs,gist}.rs`, `english/{adapt,frame,frame/b2,say,turns,response,realize}.rs`,
   `english/constructions/{simple,voice,joined}.rs`; other crates: `know/src/{context,recall,state}.rs`, `overmind/src/spell.rs`, `town/src/answers/{families,buying,quarrels,recall}.rs`, `town/src/hear.rs`, `app-game/src/reads.rs`,
   `app-headless/src/{pairs,stage}.rs`. Open each `match` on `Ent` or `Source` and add arms where there is no `_`. You may edit those lines in other lanes' crates (only to add an arm).
   In `text.rs` the forms are `K Dragon`, `C 4` in `ent_text` (41) and `parse` (258), `Legend` in `source_text` (29) and `source_parse` (240).
   `scripts/mcl-check.py` gets the same forms.
4. `bytes.rs` line 403 refuses any other version: accept 2 and 3.
5. Reader (step 10): a bare plural subject with the simple present, "Do <plural> exist?", a bare plural after `hear of`, `see` with "ever/never", and "the dragon" with no earlier
   mention (`LanguageContext.mentions`, `referents`) -> `Ent::Kind`. ONLY for concepts of `Class::Animal` in this packet, and never for goods: "Do you sell apples?" and "I like dogs" must read exactly as today.
   If a message that reads today would change (`Boar`, `Deer` in the plural), leave those as they are and make the kind only for `Dragon` and for the verb `Exist`; say so in the report.
6. Reader rows of COMMON section 5 for `Exist`, `King`, `Sea`, `Capital`, `Mountains`, "Have you heard of dragons?", "Have you ever seen a dragon?", "I have never seen a dragon.", "There is a dragon in the forest!".
   "heard of" is `Hear` with a topic. Directions: "The sea is east of here." / "The sea lies to the east." -> `Be` with the place `East`.
7. Realizer: `Kind(c)` as a subject or a topic -> bare plural ("dragons"); as the object of `See`/`Kill` -> "a dragon". `Canon(_)` has no wording: the realizer refuses the
   message the same way it refuses other things it cannot name (the town names it before wording).
Also in this round, because others need it: the two fields of `LanguageContext` (`learned`, `coined`, both `Vec`), filled with `Vec::new()` at every literal
(`english/mod.rs:609`, `english/port.rs:116`, tests that write all fields; `town/src/speech.rs:1303` gets `learned: Vec::new(), coined: Vec::new()` by your hand, lane C fills it later).

## Round 2: the reader's half of learning, reasons and opinions
1. **`english/learn.rs`** (new; `pub mod learn;` in `english/mod.rs`): the five items of COMMON section 5. PLAN.md 415-435 (Z12 steps 1, 3) and 491-509 (Z11 steps 2, 4).
   - `definition`: whole line "A/An X is a (kind of) Y." where X is no word of the lexicon and Y reads as a known thing, animal, person or place concept. Use the lexicon look-up that `graph/inventory.rs` uses for `class_only`.
   - `hypotheses`: the line ends in "?", exactly one unknown word and it is the first, the rest reads as one noun group. Candidates in order "Do you want {x}?", "Do you have {x}?", "Do you like {x}?"; food and drink (`dict::is_a` Food, Drink) put `want` first, else `have` first. Keep only candidates whose reading by `analyze` is clean. `{x}` is the noun group as typed.
   - `match_extra` in `intents.rs` with the file's own pattern compiler (`pattern`, 125) and `walk`/`fill`. Compiling on each call is fine (at most 8 rules).
2. Hooks in `english/read.rs::analyze` (429): after the file's own intent rules found nothing, `cx.learned` through `match_extra`, the result read like a canonical line (`analyze_canonical`). With an empty list nothing changes, not even the order of calls.
   A word of `cx.coined` is a noun of its parent concept in the entry look-up, so "Do you have a crossbow?" reads with `Bow`, and the word as typed is not reported unknown.
3. `english/recall.rs`: the "Why" rows of COMMON section 5 (PLAN.md step 7 of Z5, line 159). Whole lines only. "Why?" alone must keep today's reading when it already gives one that the town answers (`grep -rn '"why' crates/lingua/src/english`); then map that reading instead of adding a second one, and report which.
4. `english/constructions/read/reported.rs`: `think`, `believe`, `suppose` with a third person as the subject (PLAN.md 522). "I think ..." keeps its reading. A nested attitude ("X thinks Y thinks") gives no reading.
5. The two questions about what people say (COMMON section 5).
6. `lead.rs`: worded answers others ask for, if the lead lists any.

## Round 3: packet Z16 (PLAN.md 398-412) and the wordings
1. Z16 in `answers/common.rs` and `answers/{news,place,holdings,work}.rs`. `world.canon.by_concept(..).len() == 1` counts as unique. Only behind `tr.intent`/the player as the one asking, if the call has it; otherwise keep today's article.
2. Read back every new wording the other lanes added (`git diff crates/lingua/src/english/lead.rs`, `grep -rn "Say::new" ` in files of `git diff --stat`): for each sentence decide by reading the code whether the reader gives the same meaning; fix the reader or the wording. List them in the report.
3. `docs/mcl-examples.txt`: the new forms.
