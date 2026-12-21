# Owner's audit 2026-12-20 (condensed from the Polish text; file:line refs are of the exported snapshot, not necessarily HEAD)
Snapshot = concat.zip export, not proof of git HEAD. Auditor had no Cargo: static reading + synthetic engine output.
Decision PARTIAL. Best: world description (35/37 frames have typed requires/predicts). Most urgent: measurement.

## P0 controller skips effects on expected silence
scripts/check-talk.py:390-396 `run` skipped check_directives when silence was expected. Mutating deeds/change/counterpart/
obligations in 57 turns: 224/228 caught; the 4 misses were W18a. Fix (Appendix A) APPLIED BY LEAD already.
Pickup: repo test of `run` for full flow: correct silence, silence with each of the 4 effects, missing and duplicate fields,
an answer where silence was expected. Rule for all actors, no exception by test id.

## P0 Wina (W08/W09) passes with reversed roles; weak semantic oracles
Of 315 checks 228 are "no effect". Only 19 `chosen` and 2 `projection` check meaning; 36 of 57 turns have none.
Corrupted synthetic transcripts all gave empty issue + Observed:
- W08.2, W09.2: player buys bread from NPC, no Wants -> require: wish holder and buyer are the NPC. W08: check the repair
  concerns the earlier move; W09: no false repair.
- X12: no chosen graph, generic don't-know -> require controlled knowledge of two shops and kept relation Near(Inn); separate
  probe without that knowledge.
- X13: Say without negation, Steal with negation -> require Not(Say(Steal)), negation on the concrete node.
- X14: only negated Steal, no Say -> require Say(Not(Steal)), embedded theft.
- X15: lone Buy, no condition, no delivery -> require If linking Buy and Bring, shared theme, roles/scope agree.
Positive control: W05.2 (same wrong buyer graph is rejected by buying_desire). Generalize role check to a repair with
optional context theme. Do not force fixed node numbers: compare relations and variable identity after parsing the graph,
tolerate equivalent numberings. Also check the reply plan and the line actually delivered.
W10 (docs/dialogs/exchange-controls.txt:181-194) expects AskWh for "Do you sell anything?": split polar AskIf from the goods-
list question "What do you sell?". Simulate an NPC-asked product question and quantity question. "Some flour. Five bags."
= flour, qty 5, unit Bag. Without an active question a clarification is fine. Do not force a purchase or convert bags to mass.

## P0 order queue vs real result
crates/town/src/speech.rs:3848-3855 returns true after queuing TakeMeat; 2977-2979 then assigns Applied.
crates/app-game/src/board.rs:99-101 ignores give_meat's result; crates/app-game/src/wild.rs:240-248 can return false
(no permission / operation not done). Breaks T21/M08 final confirmation.
Pickup: pass an operation id to the queue consumer; return Queued, then Applied or Rejected with reason and actual change.
Simulate: lost reach before execution, real execution, re-delivery after save. On refusal no success confirmation may remain.
Check TakeUp and Accept (similar pattern).
Extra pair: "You have the meat." vs "You can have the meat." With projection Assert(Have), speech/interpret.rs:293 and
answers/takeup.rs:56-69 allow gift binding. Needs modality + consent check (static-analysis risk; plain possession statement
not run).

## P1 semantics / mechanics
- Steal/Take: lingua/src/mcl/dict.rs:130 keeps KindOf, but english/frame.rs:1343-1344 treats readings as equivalent; test
  english/general.rs:2701-2705 requires Take; town/src/answers/news.rs:197-205, people.rs:343 project Take. Keep Steal in
  content and quote; expose Take as a general view; separate accusation, observation, permission, judgement.
  "He took it but didn't steal it" must be consistent.
- Steal as method: world/packs/core/frames.txt:229-235 assumes precious+unguarded object and suspicion. Those may describe a
  concrete method; do not exclude theft of ordinary bread, nor give everyone knowledge of the culprit.
- Owe/Pay/Lend/Borrow: world/packs/core/concepts/80-activities.txt:444-465 all use frame give; frames.txt:130-135 predicts
  transfer. Owe = state, Pay = repayment, Loan = owner's behaviour + obligation to return. Declaration alone doesn't prove
  the game transfers on Owe.
- Gift vs sale: town/src/reply.rs:2966 creates Sell for zero; speech.rs:3878-3898 may register both. Classify meaning and
  operation separately; check counters, memory, re-telling a gift.
- Bake: town/src/ledger.rs:72-77 needs flour + wood; answers/frames_q.rs:222-228 returns a single material or tool;
  worldgraph/tests/golden/frames.tsv:13 says flour and bakery. Generate requirements from ONE recipe, keep quantities and
  station access; check no-wood case. Only production contract.evaluate caller: speech.rs:662-683 (sale_contract).
- Expectation is mostly deadline+topic: town/src/turns.rs:94,368-419. `asked` closes the earlier case of the pair; an
  understood non-question without a topic may close the expectation; speech.rs:1845-1855 passes one topic. Two competing open
  roles are unsolved. Probes: flour quantity question, age digression, "Five bags."; two quantity requests for different
  goods -> on a tie NPC asks which product. X15: explicit noun, no referent, fresh mention of flour, limited vocabulary.
  lingua/src/english/turns.rs:868-882 if-fast path returns family_question(text) replacing listener analysis. Test
  town/src/speech.rs:8085-8097 checks event names and no action, not object node identity nor pronoun resolution.
- Repetition: speech.rs:2859-2867 blocks key reuse; test at 6838-6852 inserts the earlier entry by hand. Need one full run:
  real sale -> save -> load -> same operation repeated (T20/M05). Measure growth of receipts (map keeps full records, hash
  walks keys). app-headless/src/save.rs:746,1189 cover restore of pending repair and save mid sale talk.

## Order (five lanes in the audit; this wave has four agents)
L5 tests first (red before fixes) | L1 queue vs effect + save replay + legacy-entry register | L2 debt/pay/gift/loan + Bake |
L3 Steal in nesting/knowledge/narration, conditions tied to roles | L4 set of typed open roles, finish W10, W17, "No" as
rejection of reading vs refusal to act. Remove the older path by families only after equivalence is confirmed.
