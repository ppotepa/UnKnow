## P5 · wave 7

B08A · PATCHED_PENDING_VALIDATION · scripts/dialogue_score.py, scripts/dialogue_evidence.py (new), analyze-dialogue-campaign.py, analyze_dialogue_campaign_review.py, fixtures, tests. Patch: diffs/p5-B08A.patch.
Bullets: analyzer keys, outputs → index_case, compare, main (present). Run layout → layout_problems (new). Scenario fields → SCENARIO_FIELDS (new). Event fields → check_events (new). Verdict columns, Wilson, status → present. Impossible counts → check_rows attempts (new). Retrospective exclusion → --units, unit_problems, add_unscored_units (new). Sealed 21–25 → load_identity, sealed_case_ids (new). Append-only → append_only_problems (new).
28 new tests, not run; the old code has none of these checks.
Deviations: null allowed for delivered_text, missing_reason, receipt, effect_id. No runtime event writer exists yet.

rules_kit · PATCHED_PENDING_VALIDATION · commands.py context(); test_rules_cli.py Utf8Guards (2 tests). Other read sites were already guarded by H1; no __init__ read exists. The context test passes on old code too, since analyze() refused the file first.

Interface: optional score --units. Golden: none. Organic: n/a. Untracked new: dialogue_evidence.py, test_dialogue_evidence.py. Rules patch: diffs/p5-rules-utf8.patch. Risks: nothing executed.
