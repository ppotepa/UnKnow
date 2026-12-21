
## B01B-overhear-2 · PATCHED_PENDING_VALIDATION (H7)

- **Files:** `crates/town/src/overhear.rs`: `keep` returns `Result<Vec<Heard>, &'static str>` (Ok never empty); the `Log::hold` loop for extra clauses is removed. `crates/town/src/speech/route.rs` (call site only): loops over the claims, same `Kept::Stored` / hold / `self.heard` bookkeeping per claim, refusal unchanged. `crates/town/src/overhear/tests.rs`: `kept_of_line` takes the Vec and asserts `take_waiting` is empty; blurred and name tests use the Vec; new `both_clauses_of_a_two_clause_line_come_back_in_the_order_said` (bread/salt, both orders).
- **Log::hold** kept (route.rs still uses it for the head).
- **Tests and old code:** the Vec-based helper does not compile on the old `Result<Heard>`. A two-claim line on old code would leave its second claim in `take_waiting`, failing the helper's empty-wait assertion. Question-refused-alone now asserts `len == 1`. Duplicate test is a guard only; it also passes on old code.
- **Not run** (RULES): bread/salt claim order and `len == 1` for the question line are unverified.
- **Golden/hash:** may move for lines with 2+ clauses. Extras of a player line now go to `self.heard`, not the waiting queue (packet behaviour).
- **Organic:** yes.
- **Risks:** `take_heard` now sees extra clauses of player lines.
