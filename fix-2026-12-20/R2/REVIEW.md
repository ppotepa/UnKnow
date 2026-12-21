# R2 review: wave-1 repair (uncompiled)

Read-only review. No file in the repository was edited; no cargo, build, test or python was run. Every check below was made by reading the source (CodeGraph and direct reads). Nothing here is compiled or executed.

## Defects

1. **crates/app-headless/src/chatlab/inspect.rs:6** — `use kernel::PersonId;` is out of rustfmt order. `kernel` sorts before `lingua` (line 4). It compiles either way, but `cargo fmt --check` would flag it.
   Fix:
   ```rust
   use kernel::PersonId;
   use lingua::english::graph::verdict::{question, Slip, SlipKind, Verdict};
   use lingua::english::graph::{self, View};
   use lingua::english::LanguageContext;
   ```
   (delete the original line 6)
   Confidence: sure

2. **crates/lingua/src/english/limit_tests.rs:44** — `assert_eq!(a.unsupported, None);` is an expectation nobody has checked. `unsupported` is set by `unsupported_here()` (crates/lingua/src/english/analyze.rs:262, called on any parse failure). A line of 24 nouns has no verb, so the parser may fail on it, and `read.rs` `base()` (around :373) only clears it when `read_question` finds a reading. The `over_limit` None check on line 42 is the part this test can prove.
   Fix: delete line 44, or set the expected value from a real run.
   Confidence: unsure

3. **crates/app-headless/src/chatlab/session.rs:1398–1416** — two new `/why` tests encode values that were never run. `why_lists_every_move_of_a_two_move_line` expects `chosen_moves` to have two moves for "He took it, but he didn't steal it."; its own comment says this is not checked. `why_says_no_limit_for_a_short_line` expects `limit` = "none" for "Hello.", which depends on `read_listener` returning `truncated == false` and `analysis.unsupported == None`. Neither is verified by reading.
   Fix (until a run confirms them):
   ```rust
   #[test]
   #[ignore = "expected value not yet checked by a run"]
   fn why_lists_every_move_of_a_two_move_line() {
   ```
   Same `#[ignore = ...]` for `why_says_no_limit_for_a_short_line`.
   Confidence: unsure

4. **scripts/check-talk.py:76** — `difflib.get_close_matches(words[0], …)` is case-sensitive. A prose comment such as `# Basis 3 is the turn` has `Basis` close to `basis` (ratio 0.8), so it raises. The docstring says prose comments stay comments. Whether a capitalised word is a typo is a design choice, so this is not certain.
   Fix, if capitalised prose should stay comments:
   ```python
   if near and near[0] != words[0] and words[0].islower():
   ```
   Confidence: unsure

## Checked and found right

- `graph/mod.rs:126` `over_limit`: `classify`, `has`, `content_words`, `MAX_WORDS` and `Word.span` exist with these types (graph/mod.rs:11, classes.rs:99/147/88). Return type and `nth` on a temporary iterator compile. `pub(crate)` is reachable from `read.rs` (`pub mod graph`, english/mod.rs:55).
- `read.rs:439–442`: the early return is in `pub fn analyze -> Analysis`. `Analysis` derives `Default` and has `pub unsupported: Option<(usize, usize)>` (mod.rs:665–677). `Engine.analyze` routes to `read::analyze` (mod.rs:731–732), so the public entry sees the check.
- `english/mod.rs`: `#[cfg(test)] mod limit_tests;` at the end, and the file exists. `use super::{Engine, LanguageContext, LanguageEngine}` all resolve (`Engine` is a unit struct, `everything()` at mod.rs:625).
- `limit_tests.rs`: WORDS has 25 entries; span arithmetic (`start_after`) and the `starts_with(WORDS[24])` check agree with byte spans from `tokenize`. Test 3 types (`Vec<&str>`, `&Vec` → `&[&str]`) are valid.
- `command.rs`: new variants `Heard`, `Trouble(String)`, `Request(String)` are in `class()` (Look, lines 122–124) and in the Class doc. `parse` arms use `bare`, `required`, `usage` with matching signatures (lines 353–376). `what != "boar"` (String vs &str) compiles. The HELP table has all three entries. The tests `sample()` (lines 619–621), `every_name_in_help…`, the error list and `each_class_has_its_commands` cover them.
- Other matches over `Command` have fallbacks: `look` (inspect.rs `other =>`), `live` (session.rs `_ =>`), `file_op` (files.rs `other =>`), `Scene::change` (`_ =>`).
- `inspect.rs`: new arms return `()` in every branch. `heard_lines(&self, &[(PersonId, Reach)], &mut Vec<Event>)` matches `last_heard: Option<Vec<(PersonId, Reach)>>` through deref coercion. `first_name` is `pub(crate)` (session.rs:198). No duplicate imports. The `/why` key list test (inspect.rs:551) matches the push order in session.rs (stage keys, then `chosen_moves`, `limit`).
- Claims printed for `/trouble` and `/request`: `fn trouble_day` is private in crates/sim/src/lib.rs:1403, and `post_request` is `pub(crate)` in crates/town/src/request.rs:218. Both are accurate.
- `session.rs`: the `Session` literal at :468 is the only one and sets `last_heard: None` (:479). `PersonId` and `Reach` are already imported in session.rs. `Life::say` returns `Vec<speech::Delivery>` (town lib.rs:480). `Delivery` fields `listener`/`reach` are pub (speech.rs:81–89). `PersonId` is Copy (kernel id.rs:9). `ReadTrace` fields `observed`, `cx`, `text` are pub (speech.rs:789–803). `Observed.moves` is pub (observe.rs:47). `lingua::plan::turn::MAX_TURNS` is a pub const (16). `read_listener` returns `(TurnReadings, Analysis)` (port.rs:402). `TurnReadings.truncated` and `turns` are pub. `is_err` and `why_value` are in `mod tests`.
- `check-talk.py`: `difflib`, `re`, `CHECK_KINDS`, `FIXTURE`/`COMPLEX`/`EXCHANGE` and `EFFECTS` are defined at module level. `lint_attrs` is defined after `Mcl`. Syntax of the multi-line expressions is valid.
- `test_check_talk.py` expectations, recomputed by hand: `lint_attrs` gives directives=3, no_polarity=2, no_tense=3, without_event=1 (matches). The misspelled directive gives line 5 with `chosen` (ratio 0.83). The prose `Turn` and `mclx` lines stay comments. The names trailer is removed before parsing, and a trailer with no node records returns None. `mcl/text.rs:23` writes ` | names ` as the test assumes.
- Existing fixtures: a grep for `# word NUMBER` lines found none in the three suite files or in the test file. The new misspelling error therefore cannot break the existing suites.
- `docs/lingua.md:3362` has section 22.19, which the `read.rs` comment cites.

Not verified here: all of the above is by reading. Nothing was compiled or run.
