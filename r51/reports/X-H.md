# X-H · app-headless · no file edited

Re-ran the 12 failing bin tests once through the slot (log: C:\Users\ppotepa\AppData\Local\Temp\xh1.log): the same 12 still red, 39 passed. `tests/profile.rs` not re-run (same cause as the pins). No change in crates/app-headless (git status clean there). Every red traces upstream (lingua/town/world); none is an app-headless defect I could show.

| test | cause | action | status |
|---|---|---|---|
| chatlab named_owner_and_manager…, named_hours_a_supervisor… | `/why`: `reader: legacy`, `read: Exclaim, confidence 0`: "Who runs/owns Sarner Goods?", "When does it open?" are not read as questions (replies "what do you mean, runs?"). Reading/lexicon in lingua | X-L1/X-L2: lingua questions with `runs`/`owns`/`open` + named site; retest chatlab::tests | upstream |
| g7 one_report_changes_one_decision, delivered_once_even_when_wage_waits | G7 rows: `claim refused:concept`, `held_delta no_claim`, later rows not reached for "I have no bread." (Assert read, concept refused) | X-T1/X-T2: town claim/concept for this assertion; harness rows are only reporting | upstream |
| save cuts: clarification, after_the_slot_is_bound (slow), retraction | no seed of 12 shows reply pending + question open (no clarification ever opens), so the same upstream reading gap | follows chatlab fix | upstream |
| lines_pin, probe culture_off, affect_off, weights, pre_steal_checkpoint, profile pin | pinned hashes moved: world/state changed upstream | NOT re-recorded | lead |

Pin values (old → new):
- lines_pin seed 1: state a9e37f976e56ae44 → 23ab83ee59b415a5; digest 22f002191d6a0922 → c65d308a0aa1254c; first diverging line: line 774 (day 65, 656 lines, f53b1a9d467d7247 → a59cc3999cd11520). Line counts unchanged (3696), so content changed, not volume.
- probe: seed1 town e28d89ac7c9ff865 → da0855e84bba371e; road 3e59d97d0380a214 → 46f64367c125da5b; seed2 town fe27791fe029a62f → 48e18413cdb492c2; road 8d46703be3c02e6d → 0e27a51b3be77ebe.
- affect_off and weights: left/right hash lists differ (all 3 seeds; weights Net+Compare). The test's pinned value is the right-hand side, the run gave the left; see digest files.
- pre_steal: replay c80a83d8b5b7329b vs save d15f3e9459a8e218.
- profile full: seed1 b06632a01530905d/987 lines → 8836416b854b3469/999; seed2 0a998d8b9bccf0d9/996 → 6dc985de6de3b060/999; seed3 02aa06e82fcf5b40 → 63df389286d29844 (979 lines). Lines near 999 suggest a cap (profile output capped?) — oracle check for lead.

Semantic oracle: first diverging event not computed (no oracle tool run; ran no UPDATE_GOLDEN). Recommend after X-L/X-T land, rerun these 12 and then diff chronicle-pin-lines day 65 for the first changed event line.
