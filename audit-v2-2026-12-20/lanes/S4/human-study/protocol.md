# Protocol (written before any data; HUMAN = UNVERIFIED until it is run and analysed)

No human data exists. Nothing below was run with people.

## Questions and end points (pre-registered, audit §10 and §12.7)
- P1 identification: in a blind pair, a rater tries to say which side is the machine. Primary: observed rate and its 95% Wilson interval; "indistinguishable" requires the interval inside 40-60%.
- P2 usefulness: goal-completion in the machine arm minus the human arm; the lower 95% bound must be above -10 percentage points, and at least 85% of the NPC's goals must be met.
- P3 naturalness: 1-5 rating per side, reported, not gated.

## Roles
**Moderator.** Starts each session from a fresh save of the build under test (commit and package hash recorded). Reads the script below aloud. Never hints, never explains the game after the start. Records everything in the form. Stops a session at 15 minutes or on request.
Script for the **player**: "You are in a small town. You can talk to people by typing short lines. Your goal for this session is on the card. You may stop at any time. I cannot answer game questions."
**Actor** (the human who plays the resident in the human arm): receives the same card of the resident's state and goals as the machine's world state, in plain words, cannot see the player's identity, types at the same rate limit as the machine reply, may not use knowledge outside the card. Instructed: "Answer as the resident would. Do not be funnier or more helpful than the card says."
Both sides see the same interface; replies are shown in the same format; a delay equal to the median machine delay is applied to the human arm.

## Design
Pairs: each rater sees two transcripts of the same scenario and seed, one machine and one human actor, in a random order (seed recorded). 10 families x 6 conversation scenarios of `manifest/heldout-lock-procedure.md` supply the scenarios. A rater sees at most 10 pairs (clusters = raters).

## Freeze rules (fixed before the first session)
- **Sample size:** 300 pairs, minimum 30 raters; fixed in advance. `power_sim.out.txt` (simulation): with 300 independent pairs and a true rate of 0.50, the chance that the interval sits inside 40-60% is about 0.88; with clustering (10 pairs per rater, assumed ICC 0.05) about 0.67; at 0.45 or 0.55 it is 0.43 or lower. A study at 300 pairs therefore cannot show indistinguishability reliably; the owner decides whether to enlarge to 600 (about 0.997 at p=0.5, independent).
- **No optional stopping:** analysis happens once, after the planned count. No peeking, no adding pairs after seeing results.
- **Ties** (rater cannot decide): counted as 0.5 in the identification rate, and also reported as a separate count; a rate with ties dropped is reported beside it.
- **Drop-outs:** a rater who completes fewer than 5 pairs is excluded; all their pairs are listed; excluded pairs are replaced only by pre-assigned reserve pairs (10% reserve, same scenarios). The count and reasons are reported. A session aborted by a technical fault is a harness fault: logged, re-run, not scored.
- **Clusters:** raters, scenarios and seeds are clusters; the interval is computed with a cluster bootstrap over raters (seed recorded) and the Wilson interval on effective n = n/(1+(m-1)ICC) with ICC estimated from data; both are reported, the wider one decides.
- **Exclusions after the fact:** none, except by rules written here. Failed attention check (a pair with an obvious control line) excludes the rater.
- **Blinding:** side order randomised; transcripts stripped of timing and system messages; no model name or build id visible.
- **Data:** `blind.csv` (header in this folder), one row per pair and rater. Analysis script to be written against the empty header and checked on synthetic rows only.

## What cannot be said without people
Any statement about naturalness, usefulness or indistinguishability. A model judge may not stand in.
