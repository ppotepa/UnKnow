# Check of lanes/S4/human-study against §12.7 (S4, 2026-12-20): my own package, read as if by another reader
Files present: README.md, protocol.md, form.md, power_sim.py, power_sim.out.txt, blind.csv (header only). No human data, none invented.
| §12.7 requirement | status | where / gap |
|---|---|---|
| two instructions for the moderator (player, actor) | partly | protocol.md has a player script and an actor paragraph. |
| player reaches the goal without questions about the technology, and after BOTH sessions names the human interlocutor | MISSING | protocol.md designs a RATER who reads two transcripts; the audit asks for a live player who plays two sessions (one with the human actor, one with the machine) and then picks. The design must be changed or the deviation recorded as a decision. |
| actor gets only the knowledge available to the role and controlled action tools; does not see the NPC text or the expected result; may not deliberately spoil quality | partly | card of the resident's state and "may not use knowledge outside the card" are there; "does not see NPC text / expected result" and "no deliberate degrading" are not said in those words; "controlled action tools" not defined. |
| moderator assigns random A/B labels | present | order randomised, seed recorded. |
| balanced order and allocation of goals | MISSING | no counterbalancing scheme (Latin square or block randomisation) is stated. |
| answer key separate from the material visible to the judge; anonymised identifiers | MISSING | the key (`side_a_is_machine`) sits in blind.csv with the other columns and there is no separate key file or rule; only "no model name or build id visible"; pair, rater and scenario ids are not anonymised. |
| form per pair: A/B choice | present | |
| confidence 0-100 | WRONG | form.md has 1-5; blind.csv has no confidence column. |
| rating of each character 1-5 | present as "naturalness per side" | |
| the moment of greatest inconsistency | MISSING | no field. |
| short justification | present | free comment. |
| goal confirmation by an independent assessor from the world log | MISSING | form records goal completed per side but not who confirmed it or from what log; no assessor role in the protocol. |
| blind.csv as an analytic table after unblinding, never shown to the subject | partly | header exists; the "do not show" rule is absent; header lacks confidence, inconsistency moment, assessor decision, exclusion flag. |
| exclusions defined in advance | present | freeze rules. |
| judge sensitivity demonstrated by an extra control pair with a deliberately simplified bot, outside the main result; a bad control = protocol problem; judges not removed afterwards | MISSING | only an attention-check line is mentioned. |
| compare planned power for BOTH pass conditions and choose the larger required sample | partly | power_sim covers both conditions, but protocol.md fixes 300 pairs although its own simulation says 300 cannot show indistinguishability reliably (0.88 independent, 0.67 clustered) and leaves 600 to the owner. The audit requires the larger required sample to be chosen, not 300. |
| freeze: size, ties, breaks, missing data, group analyses | present | freeze rules (ties 0.5, drop-outs, clusters). |
| pass requires both chapter-10 conditions simultaneously; insufficient precision reported as NIEROZSTRZYGNIĘTE | partly | P1 and P2 criteria are stated; "both at once" and the word NIEROZSTRZYGNIĘTE (undecided) are not. |
| if the study may not be run: end at protocol and empty data; no human result from simulation | present | README and protocol. |
Fixes I will make unless told otherwise (documents only, no data): live player design (or a recorded decision), counterbalancing, separate key file and anonymised ids, confidence 0-100, inconsistency moment field, independent assessor from the world log, control pair with a simplified bot, sample size set to the larger of the two requirements, both-conditions and NIEROZSTRZYGNIĘTE rule, blind.csv header extended.
