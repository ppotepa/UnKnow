# R5.1 follow-ups for the lead (from reports S1.1-S5.2, HEAD d930da39). All static; none verified.

## 1. Golden / hash / digest re-records expected (owner's run first; UPDATE_GOLDEN=1 by the coordinator only, once per merge)
- S1.4: dialogue streams test, hash 30273 against 31133 (partial-turn composition keeps earlier moves).
- S4.2: `pre_steal_checkpoint`: replay gives 92 events (digest 4c71c35d4d918674) against saved 78 (events, state and the transitional state literal); re-record after S1 settles.
- S1.1: examples.tsv / inventory (`the_inventory_is_what_the_reader_gives`, limit_tests line ~527) is the lead's golden.
- S1.5: no recorded hash known for manner/say text changes; check at the run.
- S2.3 (F192): "Hello." to "Greetings." variants in the pinned corpus; the pin_said oracle is not edited.
- None expected: S1.2, S1.3, S2.1, S2.2, S2.4, S2.5, S3.1-S3.4, S4.1, S4.3, S4.4, S5.2.

## 2. Mod lines
All present in the tree (checked): `standing_tests`, `compat_tests`, `variant_domains` (speech/tests/mod.rs:32), `partial_tests`, `damage`, `chain_tests`, `layout_tests`, `hidden_tests`, `loss_tests`, `dispute_tests`, `paid_tests`, `retry_tests` x2, `transfer_tests`, `recall_tests`, `open_tests`, `manner_tense_tests`, `request_tests`, `budget_edges`, `mutations`, `full_effect`.
Not Rust: add `scripts/test_dialogue_release.py` to the scripts test list if one exists (none found in scripts/*.ps1 or *.py; check gate.ps1).

## 3. Interface changes requested / outside-allowlist production edits
- S1.1: `english/reference/chart.rs::picked` uses `found.parses` without checking `found.incomplete`; add `if found.incomplete { return None }` (S2/lead).
- S1.1: at `peak_items: 0` the refused insertion is already counted in `work.insertions` (tested as <= 1, not changed).
- S1.4: data for "who runs it" as keeper (languages/en verb or construction) so `where_is_the_mill_and_who_runs_it...` can give 2 moves; `Who owns it?` is fixed text for `Form::SiteOwner` (composition.rs:324): replace by a typed reading.
- S1.4 (organic debt): "Pardon?" is pinned as Clarify in english/tests.rs:140, recall/tests.rs:231, repair_tests.rs:9; no fixed "Pardon?" row in constructions/social.
- S2.4: `class_of` matches `legend::name_of` strings (Today/Tomorrow); use a concept id (lingua owns the legend).
- S2.5: Inv.1 needs `Lab.links { trigger, listener, offered: Vec<usize>, delivered: Vec<usize> }` in records.rs (S2.4's file). F248 needs a Lab field for why a fact is missing.
- S2.3: S1 must set the frame/time for typed negations ("I do not steal it." gives frame None, time None).
- S1.5: `engine_impl::repair` with no readings returns UnknownWord for refused lines with attachment (and ignores `ambiguous_ref`/`unsupported`); S1.2 confirms the same.
- S3.3: `variants()` fills "..." with "something" (loss_tests may expose it); outcome records have no capacity bound.
- F019 (golden, peer-owned): cap the mismatch report at about 20 differences; print the paths written under UPDATE_GOLDEN.
- F001 (Cargo.toml, peer-owned): measure line-tables-only against full debug; see S5.1.md.
- S5.2: `analyze-dialogue-campaign.py` untouched; blind_review raises on missing earlier turns.

## 4. HYPOTHESIS items (no reproducer; no change made)
- S1.1: none beyond the `picked` gap above (F020 inspected).
- S1.2: F067 (repair ignores `ambiguous_ref`/`unsupported` with no reading); F107 (`read::base`, `read_question`, `implicit_recall`, `analyze_plain` do not gate on over_limit; no path reaches them with 25 words).
- S1.3: F080 (improve.rs).
- S1.4: F057-F063, F066, F081, F082, F123 (no red test, no reproducer); F064/F065 second move blocked on data.
- S1.5: F094 (`verb_form("gave", Past)` would give "gaved"; no caller passes a non-lemma); "Who asked you?" no reply (answers/common.rs:54 `last_order(a).and_then(order_author)` returns None).
- S2.1: F140 (the Row-31 `Ask` arm has no town test; needs the reading of "Who asked you?" to give Ask with Patient/Recipient = Me).
- S2.2: `a_wrong_report_checked_lowers_trust` and `answered_motive_does_not_repeat` (same family as the overhear "0 claims" failures).
- S2.3: F204 (settlement_flow: `respond_one` `clear` rejects a per-sentence reading with an `Arg::Unknown` role); denial test frame.
- S2.4: the two bare-answer completions stay red, cause in `bind_fragment` / `expect::bind`; the BindWhy verdict will name it.
- S2.5: F248; red `a_yes_that_answers_a_repair_question` (settlement.rs:436): suspect the `it` anchor.
- S3.1: F033 (identical-tick different-source conflict untested), F037 (question-tick filter).
- S3.2: F170 (partial or quoted quantity).
- S3.3: F178/F179 town-level equal-decision run not written; F235 correction after delay.
- S3.4: `coin_form` on a held key overwrites its history (not reachable now); F220 may be vacuous if talk closes before 11 minutes.
- S4.2: F013 and `save::cuts` x2 (same cause as the motion-line reds).
- S4.3: loading before settlement; task expiry by leadership change.
- S4.4: F257 no invalid-pack test.

## 5. Checks to run in the owner's check, by batch (what the run must show)
- S1 (lingua/grammar): the three `limit_tests` reds (selection of chart-reading grammar rows); motion-line reds "I'm going to the shop", "Come to the farm" (ALREADY_FIXED by 39bba192 per S1.3, re-run to confirm); the 4 repair tests and `a_self_repair` (39bba192); `manner_tense_tests`, `open_tests` (new, fail on old code).
- S2 (town speech/motive/reply): `recall_tests`, `accounting_tests::outstanding`, `variant_domains`, `turn_talk::offer_lapsed`, motive `organic`/`extension` additions; `settlement_flow` still red expected.
- S3 (know/floor/memory/repertoire): `chain_tests`, floor `two_people_held_back_in_turn`, `a_full_list_of_threads...`, `hear/once`, `layout_tests`, overhear `loss_tests` (possible real defect), `dispute_tests`, `spread_cohorts`.
- S4 (app-headless/chain/ledger/worldgraph): `full_effect` slow test (60+ runs, G7FULLMISS/G7FULLSKIP prints; zero positives fails), `save/tests/damage.rs`, chain `settlement.rs`, `paid_tests`, `retry_tests`, `transfer_tests`, `stable_ids`, `hints_meanings`; `Frozen` needs PartialEq + Debug (compile risk).
- S5 (scripts, not run): `python -I -B scripts/test_dialogue_release.py` and `test_dialogue_score.py`, `test_dialogue_evidence.py`, `test_session_sampler.py`; `rules.py register --check` (F184).
- Compile risks named by workers: S3.3 `hidden_tests` Input fields and `Evidence::Witnessed`, `layout_tests` `concept("Bread")`; S2.2 `candidates_with` count risk; S2.5 none; S1.5 `#[path]` mod in manner.rs.

## 6. Open (not done by anyone)
- Round 5 (S1.6, decision 310): no code, no report.
- Controls not exercised: O06.03 deepened, O06.10, O09.08, O03.05/O05.04 (S2.5), O09.05/06/10 (S2.3), O05.06 (S2.3/S2.4), O12.* only partly.
- S3 inv.3 S4 checkpoints, S2 inv.2-3, S1.2 investigations 3-4, F075 per-family role comparison.
- Ledger: all 304 rows still TODO in `ledger.tsv`; update from the reports after the owner's run.
