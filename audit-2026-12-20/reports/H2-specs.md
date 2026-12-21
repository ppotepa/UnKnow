# H2 implementation specs for the next wave (static; nothing compiled or run)

## L2 data: Owe, Pay, Lend/Borrow, and Bake requirements

Grammar the loader accepts (crates/worldgraph/src/source.rs:692-734): `frame <name> <verb> | <past>`, `role <name> <kind>[|kind] [need]`, `view <activity> <actor>`, `requires owns A O`, `requires consents A`, `requires <Prerequisite> R`, `predicts transfer O FROM TO`, `predicts <Change> R`, `predicts <RoleRelation> A B`. Relations: at, owes, wounded_either, knows, may_believe, married_to (source.rs:193-200). Outcomes are only Transfer, State, Relation (source.rs:214-218): nothing removes a relation.
Domain checks (source.rs:1196-1215): transfer from/to must be `being`, object `object`; `Owes` takes (`being`, `activity|object`). So a debt to a person cannot be written as `owes debtor creditor`.

1. Owe (state, no transfer): new `frame owe owe | owed` in world/packs/core/frames.txt with `role debtor person`, `role coin object`, `predicts owes debtor coin`. No Transfer effect.
2. Pay (repayment): `frame pay pay | paid`, roles payer, payee (person), coin (object); `requires owns payer coin`; `predicts transfer coin payer payee`. Clearing the owes relation needs a new Outcome variant (Rust: source.rs:214-218, loader 716-723, `Contract::evaluate` at 237). Until then the frame claims only the transfer.
3. Lend (owner's act and obligation): `frame lend lend | lent`, roles lender, borrower (person), coin (object); `requires owns lender coin`; `requires consents lender`; `predicts transfer coin lender borrower`; `predicts owes borrower coin`.
4. Borrow: a `view borrow borrower` line inside the lend frame (grammar at source.rs:706-710), not a second frame with duplicate effects.
5. world/packs/core/concepts/80-activities.txt:444-465: change `frame: give` (446 pay, 451 lend, 458 borrow, 464 owe) to the new frame names. Keep `is: trade_act` and `opposite: borrow` (454).
6. Invariants: no frame named pay/lend/owe/borrow exists yet (checked). Owe has zero Transfer effects; Lend and Pay each have a Transfer; Lend requires owns and consents.
7. Tests: worldgraph loader test (empty `errs` for the new lines); a contract test in the style of crates/worldgraph/tests/packs.rs:451-457 (`evaluate(|_| None) == Err(None)`; owns false gives Err(Some(owns))); golden frames() test (golden.rs:166-182).
8. Golden moves: crates/worldgraph/tests/golden/frames.tsv (rows for the four activities, frame column; digest). Re-recorded only by the coordinator with UPDATE_GOLDEN=1.
9. Bake: replace answers/frames_q.rs:222-228 (`let needed = r.value("material").or(tool)?`) with requirements from `Recipe::Bake.info().inputs` (ledger.rs:72-77: flour 1, wood 1 -> loaf 3), mapping Kind to concept with `reply::concept_of`. `making.rs:90-101` already computes `missing(l, recipe, t, me)`; reuse it for the "lacks" case.
10. Station: Bake has `tool: None`; the oven is the `has_oven` flag (ledger.rs:312). frames.tsv:13 gives `instrument=hammer/anvil/tongs` (a smithing tool): change to an oven entry, or leave the station out of the frame and say so.
11. Bake tests: flour + wood -> both named; wood missing -> the answer names wood, not flour; the loaf count (3) matches ledger.rs:887.
12. Not determined: whether one `statement("Need", ...)` can carry two themes or needs one statement per input; whether `coin` is a descendant of `object` for the loader (30-items.txt:835 not traced); whether the Owe verb `owe` is free in the mcl dictionary (dict.rs:139 has `Owe => Have`).

## L3: keep Steal in content, expose Take as a view

1. Keep the legend row as the general view: mcl/dict.rs:130 `Steal => KindOf: Take` is already correct (a theft is a kind of taking).
2. Stop equating them where meaning is read: english/frame.rs:1343-1344 (`same` closure) should not accept Steal as Take. The reading stays Steal; the older reader's Take becomes a view, not an equivalence.
3. english/general.rs:2701-2705 (`mara_stole_the_bread_reads_as_taking`): assert pred Steal, and assert the Take view of it separately.
4. Town narration: answers/news.rs:197-202 and answers/people.rs:343-344 build `Concept::Take`. Produce Steal content and derive a Take view for narration only for an observation (`Act::Assert`); accusation, permission and judgement take their own act.
5. A Steal concept is not in lingua/src/concepts.rs (Take is at :109; the weight match at :452-460 must get an entry); the legend name is a string in mcl/codes.rs:72 and gist.rs. Add the concept there, not by string.
6. Invariant: "He took it but didn't steal it" gives Assert(Take) with Not(Steal), never a Steal from a Take alone.
7. Steal as method (world/packs/core/frames.txt:229-235): drop `requires unguarded theme` (233) and the `value:precious|value:dear` role need (232) so ordinary bread can be stolen; make `predicts suspected thief` (235) a knowledge effect of a witness, not a global fact.
8. Tests: general.rs test (above); a people.rs test with a held Gist "Steal" (people.rs:629, 681-683) narrating as Take with the thief named; a frame test that "steal" of bread gives a transfer and no suspicion.
9. Golden moves: crates/worldgraph/tests/golden/frames.tsv (steal row) and any describe/understand golden rows that narrate theft.
10. Not determined: the Act set for accusation (no accusation act found in the mcl act list by name here); whether Concept::Steal can replace Take in every use in town without touching people.rs's `told` branch.

## L4: a set of typed open roles, a tie rule, and the if-fast-path

1. Today: one `expectation: Option<Expectation>` per Item (town/src/turns.rs:91) and one `topic: Option<Concept>` (:85). `asked` (368-375) sets AnswerUntil; `heard_on_with_understanding` (388-419) closes by topic or by an understood non-question with no topic.
2. Target: `Item.open: Vec<OpenRole>`, with `OpenRole { slot: (event, role), topic: Option<Concept>, expectation: Expectation }`. Keep the old field until equivalence is shown, then remove it by family.
3. Close rule: a line closes only the roles whose topic equals the line's topic. A non-question with no topic closes none (fixes the condition near turns.rs:396-398).
4. Tie rule: if two open quantity roles for different goods both match a bare quantity ("Five bags."), the NPC asks "Which product?" and binds nothing. Speech passes the set, not one topic (speech.rs:1845-1855; today `topic.filter(|_| understood)` at 1855).
5. If-fast-path (lingua/src/english/turns.rs:874-882): it returns `family_question(text)` and drops `analysis` (869). Return it only when its reading spans the whole line; otherwise fall through to the normal analysis.
6. Invariant: the flour question stays open after an age digression; "Five bags." binds quantity 5 and unit Bag to the open flour role; no purchase is made.
7. Tests: W10 probes (exchange-controls.txt:181-194) with the NPC's product question; a two-goods tie; speech.rs:8085-8097 extended to check the object node (flour) and a pronoun "it" resolve to the earlier mention, not just the event names.
8. Golden: none expected to move from the set change alone; narration golden rows move only if the tie prompt changes wording.
9. Not determined: where the quantity request is stored today (not traced in speech.rs); how the tie is detected without a clock (must use the open roles' order and the line's noun, no hashing); whether `family_question` returns a whole-line reading for all `if` lines.
