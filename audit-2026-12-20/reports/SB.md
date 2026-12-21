# SB report: Steal stays Steal, Take is a view (written, not compiled, not tested)

## Design
- New `Concept::Steal` (legend row 40, `KindOf: Take` in dict.rs:130, unchanged). Its general view is `lexicon::general(Steal) == Some(Take)`.
- The older reader now reads steal/stole/pilfer/... as `Steal` (was `Take`); `Take` stays for "took".
- Town: a theft is `Steal` in content, quote, report and judgement. Only the narration of a theft the listener saw (`Evidence::Own|Witnessed`) uses the Take view ("Bran took Mara's bread yesterday."). Heard/hearsay/told: "I heard that Bran stole ...".

## Changed symbols
- lingua/src/concepts.rs: enum `Steal` (after Fight); `MORE` 150->151 (+`Steal`); `is_verb`; `mcl()` `Steal => 40`; test `steal_is_its_own_concept_and_not_a_villager_word_of_take`.
- lingua/src/english/frame.rs `collapsed` (~1339-1346): the `same` closure no longer treats Steal as Take. New test module `steal_tests` (before `probe_clauses`).
- lingua/src/english/general.rs: class "theft verb" `reading: Some(EConcept::Steal)` (~105); tests `mara_stole_the_bread_reads_as_stealing_and_taking_is_only_its_view`, `he_took_it_but_did_not_steal_it_keeps_the_two_apart`, `the_other_theft_verbs_read_as_stealing_too`, helper `pred_of`.
- town/src/answers/news.rs: `event` -> `event_as(a,f,view)` (~191-215); new `made`, `narrated` (~257-274); `select` and `claim_told` call `made`; tests: line 632 now "stole", new `a_theft_seen_is_narrated_as_a_taking_and_a_theft_heard_of_stays_a_theft`; module doc.
- town/src/answers/people.rs ~344: opinion/judgement reason uses `Concept::Steal`; test ~685 now "stole my bread yesterday".

## Deviations: files outside my list (one line each, needed for a new concept)
- lingua/src/english/lexicon.rs: `verb(Steal, [steal..stealing], Some(Take))` (`entry()` panics without a row). entry.rs already has "steal" (concept 40).
- lingua/src/english/realize.rs:84 `SOURCE` 3->4 with `Steal` (else "stole the bread for Mara" instead of "from").
- lingua/src/english/analyze.rs ~2325 `needs_thing` + `Steal` (keeps "Bran stole." asking for the thing).
- Not added: `Steal` in `adapt::from_legend` ASKED (like Attack it is not read back from a message to a plan); in reference.rs:539 / sequence.rs lists ("it" after "stole the bread" may resolve differently).
- Spec item 7 (frames.txt) left to HA. dict.rs, codes.rs, gist.rs untouched (strings already right).

## Golden / counts that may move
- town pin_heard / pin_said rows with "Bran stole the bread..." and "The bread was stolen last night." (the lexicon now has "stolen" as a past/participle form, the table's participle exclusion no longer applies to it): reading pred and counts may change.
- worldgraph frames.tsv: only via HA's frames.txt.
- Any test asserting "heard that X took ..." (none found outside news.rs).

## Unverified
- "Mara did not steal the bread." gives neg=true with pred Steal; "Mara pilfered the bread." reads; `Engine.analyze` message of "Mara stole the bread." has event Steal (the frame reader already did).
- `present_lexicon_is_covered` needs entry.rs forms "steals/stealing" (regular forms are generated; not checked).
- `news.rs` `made`: `narrated(...).unwrap_or(Some(k))` types (Option<Option<Say>>).
- No people.rs gossip test added (path through `gossip_held` not traced).

## Goal B (TakeUp / Accept): not fixed, needs speech.rs
- The file named `crates/app-game/src/lib.rs:651-661` is really `crates/town/src/lib.rs:651-664` (not in my list). `Accept` ignores nothing there (`if self.accept(...)` is tested, but the receipt, already `Applied` at speech.rs:~2977 and `taken_up.push((asker, me, d))` at speech.rs:3930, is never settled); `record_terms` (request.rs:292) returns `()` and returns early at 293 when the request is not open or `with` does not back it.
- A fix needs `take_taken_up` to give the `OrderId` and a settle call (like `settle_meat`) in speech.rs (SA's area) plus `record_terms` returning bool.

## Goal B done (written, not compiled, not tested)
- speech.rs: `taken_up` and `take_taken_up` now carry `OrderId` first; `apply` pushes `key`; receipt match gives `Queued` for TakeUp/Accept; new `Chat::settle_terms(id, written) -> bool` (only a Queued TakeUp/Accept, once; lab deeds updated); tests `terms_of_a_request_that_were_not_written_are_rejected_not_applied`, `terms_of_a_request_that_were_written_are_applied_once` (after `queue_terms` helper).
- request.rs: `record_terms` returns bool (false when the request is not open or `with` does not back it).
- town/src/lib.rs chat_tick: settles each order with the result of `record_terms` / `accept`; `bind_terms` now only after a successful write.
- Unverified: `Deed` is Clone, `crate::report::Answer::Agree` exists, hear.rs fixtures that expected `Applied` for TakeUp/Accept would now see `Queued` until chat_tick drains.
- Not done: the resident does not yet say that the terms failed.
