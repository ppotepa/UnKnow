
# I2 · integration (town call sites) · PATCHED_PENDING_VALIDATION · nothing compiled · diffs/I2-integration.patch (16 files, town only)

1. TaskOutcome: `Family::TaskOutcome(good)` (reply/types.rs→Common, conversing.rs arm), `families::task_outcome` → `common::task_outcome`; one.rs list + further.rs arm. Candidate is `moves::fragment()`: `moves::task_outcome` does not exist (lingua, not mine).
2. Repair: one.rs calls `reference::repair_request` before any reader; Repeat→`moves::repeat()` (Meta::Repeat), Reword→`moves::fragment()` (Meta::Reword, existing plain reword). B05D "expansion" does not exist in W4 code (blocked in wave 4), so Reword stays shorter/plain. Removed nothing: the string rows are in lingua `analyze/social.rs`, outside my allowlist (I1/K).
3. bind_fragment → `expect::resume` (Answered/Ambiguous→WhichQuestion/Expired dropped). Expiry acknowledgement NOT worded: no dialogue carries it.
4. `Realized.arrival` via `reply::arrival`; `Told.arrival` gates `complete_parts`. `pending` has no consumer.
5. `Open.speech` (`said_in(line.id)`), `Floor::resolve`+`answer` in bind_fragment; route.rs `!c.closed`; `meet_referent` on sale and gift. NOT wired: `Floor::resumed()` (no store of unsaid parts).
6. B07C: `note_trade_words(.., now)` uses `take_item` (spread test updated); `hear_form` in teach_word, `coin_form` in coin_name. NOT wired: say_form, settle_form, choose_form (no realised-form hook).
Organic: yes. Hash: last_item removed at a sale.
