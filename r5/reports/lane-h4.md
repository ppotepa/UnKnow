## B08B-kit · PATCHED_PENDING_VALIDATION (sampler) · kit written, gate BLOCKED
files: `scripts/analyze_dialogue_campaign_review.py` (additions only: `session_sample` and helpers, `session-sample` subcommand); `scripts/test_session_sampler.py` (new, untracked); kit in `E:\uknown-lingua-evidence\r5\study\`.
tests (not run): 14 in test_session_sampler.py: complete pairs; incomplete pair excluded; too few raises; below minimum refused; missing turn; unpaired; adaptive vs scripted input; seeded labels; key separate; redaction; speaker roles; CLI writes and refuses overwrite; key in sheet folder refused; sealed refused.
deviations: CLI lives in the review module (analyzer script is outside allowlist). Input is analyzer output folders. Faults, repeat mismatch and scripted input divergence skip a pair.
risks: judge anchors are DRAFT (owner's not in handoff). Practice cards drafted from task names. Label test unverified. Patch: diffs\h4-B08B.patch.
