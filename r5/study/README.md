# B08B study kit • EN-R5 • GATE: BLOCKED

**Status: BLOCKED.** No participant has been recruited, consented or played. No session, transcript, rating or statistic exists. Nothing in this folder is measured data. Every acceptance row that depends on people stays UNMEASURED.

Unblock only when all of these exist:
1. At least 20 consenting adults, each signed or confirmed the consent text under the owner's approval (`consent-template.md`).
2. A playable candidate build and the baseline build, both pinned to a revision.
3. 100 real sessions of 8–20 turns (5 tasks × 20 participants, see `scenario-allocation.tsv`), exported with `analyze-dialogue-campaign.py`.
4. Held-out goal cards written by an independent author (`held-out-goal-cards-TEMPLATE.md`). The practice cards here are not the held-out set.
5. Three judges who rated the blinded sheet with `judge-rating-sheet.md`.

## Files

| File | Purpose | Ready? |
|---|---|---|
| `instructions-participants.md` | Goals-only sheet read by each participant | Draft, owner review |
| `consent-template.md` | Generic consent text with placeholders | Template, owner approval needed |
| `scenario-allocation.tsv` | 100 sessions: 20 participants × 5 tasks, balanced; speaker and setting slots are codes | Generated, seed 20261220 |
| `practice-goal-cards.md` | Five practice goal cards, one per task | Draft, owner review |
| `held-out-goal-cards-TEMPLATE.md` | Empty template; **TO BE WRITTEN BY AN INDEPENDENT AUTHOR** | Not written |
| `judge-rating-sheet.md` | Rating criteria, 1/3/5 anchors, columns for TSV entry | Anchors are drafts |

## How the allocation works

- Each participant plays all five tasks once. The starting task shifts by one per participant, so each task is first for four participants and last for four.
- Each task gets 20 sessions: five for each of four speaker slots (`SP1`–`SP4`) and five for each of four setting slots (`ST1`–`ST4`), shuffled with a fixed seed.
- The slot codes are not names. The coordinator maps them to residents and places from the frozen scenario set before any session starts. The mapping is kept outside the blinded material.

## Blinding and analysis

- Export each run with `analyze-dialogue-campaign.py`, then sample whole session pairs:
  `python -I -B scripts/analyze_dialogue_campaign_review.py session-sample --before <run-A-analysis> --after <run-B-analysis> --out <blind.json> --key <key.json> --count 100 --seed <n> --redact <player name> ...`
- The blinded sheet holds the typed input and the heard lines only, with speakers relabelled `player` or `resident-N`. Version hints, debug text and player identifiers are redacted. The key file holds the A/B labels and every skipped pair with its reason. Keep the key away from judges.
- Incomplete or failing pairs are skipped and listed in the key. The sampler refuses to sample fewer than 100 pairs.

## Limits

- The 1/3/5 anchors in `judge-rating-sheet.md` are drafts. The owner's given anchors were not in the handoff text used here.
- The study cannot show cross-language coverage. It covers English only.
- Participants' practice cards are not the held-out set. Results from practice cards alone must not be reported as acceptance.
