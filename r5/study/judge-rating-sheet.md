# Judge rating sheet (EN-R5)

**Anchors (owner's handoff, B08B):** 1 = conversation breakdown; 3 = understandable with effort; 5 = fluent and appropriate. The per-dimension wording below applies these anchors to each dimension.

Each judge sees one blinded pair at a time: transcript A and transcript B, with the rubric from the blinded sheet. Judges do not know the run, the build, the seed or which side is the candidate. Rate each transcript separately on the five dimensions, then answer the three questions.

## Dimensions (1–5)

| Dimension | 1 | 3 | 5 |
|---|---|---|---|
| Relevance: each reply answers what was just said | replies ignore the input | some replies answer, some drift | every reply answers the input |
| Continuity: the conversation keeps its thread across turns | turns do not connect | thread holds with gaps | earlier turns are used correctly |
| Plausibility of knowledge: residents know only what they could know | impossible knowledge stated as fact | a few doubtful claims | every claim is plausible for the speaker |
| Individual voice: each resident sounds like one person | all speakers sound alike | voices differ in places | each voice is consistent |
| Turn naturalness: replies read like human speech in turn | stilted or repeated turns | mostly natural | natural, with suitable silence or brevity |

## Questions

1. **First implausible turn:** the side (A or B) and turn number of the first reply a sensible reader would find implausible. Write `none` if there is none.
2. **Reason:** one sentence, in English, naming the turn's problem. Do not guess the build.
3. **Preference:** `A`, `B` or `tie`. A tie needs a reason in the reason column.

## Entry format (one row per judge per pair)

| review | judge | side_A_relevance | side_A_continuity | side_A_plausibility | side_A_voice | side_A_naturalness | side_B_relevance | side_B_continuity | side_B_plausibility | side_B_voice | side_B_naturalness | first_implausible (A3/B5/none) | reason | preference (A/B/tie) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Rules for judges

- Three judges rate every pair. Record each judge's own scores; do not discuss a pair before all three have rated it.
- Judges give whole numbers only. Use 2 and 4 when the transcript falls between anchors.
- A transcript with no reply to a turn still gets a score. Silence is a reply only where the sheet shows it.
- Judges may not use outside knowledge of the game's internals.
