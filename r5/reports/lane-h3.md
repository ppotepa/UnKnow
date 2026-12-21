
## B08A-score · PATCHED_PENDING_VALIDATION
- **Files (all new, untracked, no git writes):** `scripts/dialogue_score.py` (481 lines), `scripts/test_dialogue_score.py` (469), `scripts/fixtures/dialogue_score/{identity_ok.json, scenarios_ok.jsonl, scenarios_wrong_seed.jsonl, scenarios_sealed.jsonl}`.
- **Tests (written, not run per RULES):** 26 unittest cases covering every B08A bullet: empty data, partial timeout, missing arm, no eligible cases, duplicate verdict and evidence, wrong seed, sealed seed, engine drift, tied deed as critical FAIL, 1-in-1000 leak, 89/100 vs 90/100, 10 axes at 10 plus 2 at 8, failed mandatory, unmeasured optional, 9 PASS plus failed optional accepted. Parser checked read-only on the real HANDOFF: 120 controls, 10 per axis.
- **Deviations:** exit 0 = outputs written, verdict in `summary.json`; exit 2 = invalid, nothing written. Optional `--scenarios` enables the seed guard; seeds 21–25 always rejected.
- **Interface changes:** none. **Golden/hash moves:** none.
- **Organic:** n/a (no language code).
- **Risks:** nothing executed yet; Wilson formula is hand-checked only; evidence paths must be unique per control, which is strict.
