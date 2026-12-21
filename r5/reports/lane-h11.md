
## H11 · "What happened to the bread?" · BLOCKED · no files edited

Findings: (1) The construction needs a dialogue `Form` variant. `Form` is in `dialogue.rs`, outside the allowlist. No existing variant fits: `Story::About` is the talk's story, `Memory` is a past event. (2) The row that answers "Did you bring it?" is `common.rs:58-60` (`delivery`, `tasks::Delivered`), dispatched from `common.rs`, also outside the allowlist. `tasks.rs` has no answer entry point. (3) `Task` carries `deed: Deed::Bring` and no good (`overmind/leader.rs:79`). The good appears only on `Delivery.goods` (`chain/delivery.rs:38`) after a try. A typed "about the bread" link to an untried errand has no source. (4) `deliver` has concept None (`entry/rows_a.rs:149`), so "Did you deliver it?" may not reach `Bring`. Unverified.

Needed: `dialogue.rs` `Form::TaskOutcome { good }`; `meaning.rs` arm; `turns-2.txt` construction `task-outcome` ("What happened to X / with X / became of X"; bare "What happened?" stays Story); `common.rs` row calling `tasks::outcome`; a good field on `Task` or an accepted limit. Tests not written. Nothing compiled or run.

## H11b · "What happened to the bread?" (task outcome) · PATCHED_PENDING_VALIDATION · organic yes
Files: `dialogue.rs` (`Form::TaskOutcome { good }`); `dialogue/meaning.rs` (arm "task-outcome"); `languages/en/turns-2.txt` (rule TaskAsk, construction task-outcome: "What happened to/with X", "What became of X"); `dialogue/tests.rs` (2 tests); `answers/tasks.rs` (Amount, Stage, Outcome, `outcome`, 9 tests); `answers/common.rs` (`task_outcome` wording). No new files. Diff: `diffs/H11b-task-outcome.patch`.
Tests (new functions, so nothing to fail on old code): three surfaces give equal TaskOutcome; bare "What happened?" is not; author/hand/bystander/no-match/latest-errand in tasks.rs.
Deviations: bare "What happened?" is news (`news.rs:84`), not a Story form. Participant = author, hand, or told-of; board-only = unknown. Lapsed = Failed. Good binds via `chain.errands[].goods` or `deliveries_of().goods`; the lack is private, so not used.
NOT WIRED (outside allowlist, compile breaks until done): `speech/interpret/one.rs:120-137` is an exhaustive Form match and needs a `Form::TaskOutcome` arm; `further.rs` needs an arm calling `moves::task_outcome(good)` and a Family route to `common::task_outcome` (via families.rs).
Golden: grammar and dialogue digests move (K re-records). Not compiled or run.
