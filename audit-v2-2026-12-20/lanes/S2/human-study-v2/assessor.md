# Assessor role and independence

The assessor confirms, for each session, whether the resident's goal was completed. The assessor reads only the **world log** of that session (the build's log of goal and deed states, with arm labels removed). The assessor does not read transcripts, does not see the arm, the side or the key, and does not talk to the rater.

## Who may not be the assessor
- the moderator, the player, the actor, and any rater of the same pair;
- anyone who wrote or changed the build under test or its log format.

## How independence is kept
1. The assessor receives the log files only, renamed to the anonymised pair id, with arm labels stripped by a script that is written before the study and checked on synthetic logs.
2. A second assessor re-confirms a random 10 % of sessions (seed recorded); disagreements are reported and resolved by the rule written in the protocol, not by a later decision.
3. The assessor records `goal_completed_side_*` on the data sheet with the assessor's id; the assessor never sees the answer key.

No assessor has been named. The role is unfilled.
