
## H9 · "who runs it" (keeper sense) · PATCHED_PENDING_VALIDATION · organic yes
Files: `languages/en/turns-2.txt` (`Owns` += "keeps"; rule `KeptSite` = "it" | Article N:place; construction `run-site`, means owner); `dialogue/tests.rs` (5 tests appended); `turns/quotes.rs` (H8 `SearchLimit` pattern now `(r, stop)`, `*stop`). `meaning.rs` and `one.rs` unchanged: "owner" and pronoun arms already give `Work::Owner` / `SiteOwner`, routed by one.rs to `place_form`.
Tests: `a_keeper_of_a_named_site_is_the_owner_whatever_the_verb` (old: "Who runs the inn?" has no Work form); `a_keeper_of_it_is_the_site_owner_as_owning_it_is`; `run_with_this_stays_the_manager_question` (guard); `she_runs_fast_is_not_a_keeper_question` (guard); `where_is_the_mill_and_who_runs_it_keep_both_requests_in_the_order_said` (old: second request no move).
Deviation: "this" stays with manage-workplace, so "Who runs this shop?" = manager, "Who runs the inn?" = owner. Owner to decide.
Outside allowlist: `turns/parts.rs:254` and `:431` build `Gap::SearchLimit` with one field; need the H8 second field.
Digest: `dialogue.rs:419` turns check → 30667 bytes, 899 lines, 0xdf264375ea5848cd (formula checked on HEAD: 30273/891/0x70ada8ec3e3a41d7). K re-records.
Risks: turn-level two moves unverified (composition child path); `intents-2.txt:166` still reads "who runs (this|the) …" separately. Nothing compiled or run.
