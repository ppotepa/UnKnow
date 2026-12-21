# Differences between e9795c0 and ref, full profile, seeds 1-3

Differing transcripts: 117 of 285. Ref = `lanes/S2/runs/ref/decisive-full-dev/full-sN/<case>.txt`; e9795c0 = `lanes/S2/runs/e9795c0/decisive-full/full-sN/<case>.txt`. In the first-line examples, ref is first and e9795c0 second. Transcripts with different line counts (ref longer): MP 6.

| family | transcripts | changed lines by class |
|---|---|---|
| B | 12 | turns verdict label: 15 |
| C | 3 | turns verdict label: 3 |
| MP | 33 | other info line: 180; turns verdict label: 45; input/echo: 30; field chosen: 21; field choice: 21; field kept: 21; listening count: 21; field stage.read: 21; field reply: 9; field decision_meaning: 9; field worded_text: 9; field delivered_parts: 9; reply wording/silence: 6; field focus: 6; field Wina: 3; field stage.text: 3; field Cara: 3; field Rivin: 3 |
| S | 21 | turns verdict label: 21; field chosen: 12; field choice: 12; field kept: 12; listening count: 12; field stage.read: 12 |
| T | 21 | turns verdict label: 24 |
| W | 6 | turns verdict label: 6 |
| WINA | 18 | turns verdict label: 108 |
| X | 3 | turns verdict label: 3 |

## First differing line per family and class

- **B / turns verdict label** (e.g. `B09` seed 1): ref `turns: unobserved: mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En addressee | n2 En` | e9795c0 `turns: differs: mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En addressee | n2 En D `; transcripts e.g. s1:B09, s1:B11, s1:B12, s1:B13
- **C / turns verdict label** (e.g. `C08` seed 1): ref `turns: unobserved: mcl1 Assert sp:speaker ad:addressee c:Think s:None | n0 Ev Leave agent:n1 source:n2 | n1 En D Person given | n2 En unknow` | e9795c0 `turns: differs: mcl1 Assert sp:speaker ad:addressee c:Think s:None | n0 Ev Leave agent:n1 source:n2 | n1 En D Person given | n2 En unknown`; transcripts e.g. s1:C08, s2:C08, s3:C08
- **MP / field Cara** (e.g. `MP04a` seed 2): ref `Cara: I see.` | e9795c0 `Cara: What do you mean, stole?`; transcripts e.g. s2:MP04a, s2:MP04b, s2:MP11
- **MP / field Rivin** (e.g. `MP04a` seed 3): ref `Rivin: I see.` | e9795c0 `Rivin: What do you mean, stole?`; transcripts e.g. s3:MP04a, s3:MP04b, s3:MP11
- **MP / field Wina** (e.g. `MP04a` seed 1): ref `Wina: I see.` | e9795c0 `Wina: What do you mean, stole?`; transcripts e.g. s1:MP04a, s1:MP04b, s1:MP11
- **MP / field choice** (e.g. `MP03a` seed 1): ref `choice: direct, Ordinary, graph -, anchor None, attention 55, gap Some(Trouble { kind: Unexpected { span: (19, 25), expected: ["ADJ", "ADV",` | e9795c0 `choice: direct, Ordinary, graph -, anchor None, attention 35, gap Some(Trouble { kind: Unexpected { span: (19, 25), expected: ["ADJ", "ADV",`; transcripts e.g. s1:MP03a, s1:MP03b, s1:MP04a, s1:MP04b
- **MP / field chosen** (e.g. `MP03a` seed 1): ref `chosen: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op And n1 n5 | n1 Ev Steal agent:n2 theme:n3 source:n4 neg | n2 En unknown | ` | e9795c0 `chosen: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op And n1 n4 | n1 Ev Take agent:n2 theme:n3 | n2 En unknown | n3 En unknown |`; transcripts e.g. s1:MP03a, s1:MP03b, s1:MP04a, s1:MP04b
- **MP / field decision_meaning** (e.g. `MP04a` seed 1): ref `decision_meaning: mcl1 Exclaim sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 | n1 En speaker | n2 En unknown` | e9795c0 `decision_meaning: mcl1 Clarify sp:speaker ad:addressee c:Sure s:None | n0 En unknown`; transcripts e.g. s1:MP04a, s1:MP04b, s1:MP11, s2:MP04a
- **MP / field delivered_parts** (e.g. `MP04a` seed 1): ref `delivered_parts: 62:0 mcl1 Exclaim sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 | n1 En speaker | n2 En unknown` | e9795c0 `delivered_parts: none`; transcripts e.g. s1:MP04a, s1:MP04b, s1:MP11, s2:MP04a
- **MP / field focus** (e.g. `MP04b` seed 1): ref `focus: Steal` | e9795c0 `focus: Take`; transcripts e.g. s1:MP04b, s2:MP04b, s3:MP04b
- **MP / field kept** (e.g. `MP03a` seed 1): ref `kept: refused: lost` | e9795c0 `kept: not taken in`; transcripts e.g. s1:MP03a, s1:MP03b, s1:MP04a, s1:MP04b
- **MP / field reply** (e.g. `MP04a` seed 1): ref `reply: mcl1 Exclaim sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 | n1 En speaker | n2 En unknown` | e9795c0 `reply: mcl1 Clarify sp:speaker ad:addressee c:Sure s:None | n0 En unknown`; transcripts e.g. s1:MP04a, s1:MP04b, s1:MP11, s2:MP04a
- **MP / field stage.read** (e.g. `MP03a` seed 1): ref `stage.read: reader=legacy readings=1 unknown=0 class_only=0 unsupported=false` | e9795c0 `stage.read: reader=legacy readings=1 unknown=0 class_only=1 unsupported=false`; transcripts e.g. s1:MP03a, s1:MP03b, s1:MP04a, s1:MP04b
- **MP / field stage.text** (e.g. `MP11` seed 1): ref `stage.text: You need flour and you need wood.` | e9795c0 `stage.text: You need flour.`; transcripts e.g. s1:MP11, s2:MP11, s3:MP11
- **MP / field worded_text** (e.g. `MP04a` seed 1): ref `worded_text: I see.` | e9795c0 `worded_text: What do you mean, stole?`; transcripts e.g. s1:MP04a, s1:MP04b, s1:MP11, s2:MP04a
- **MP / input/echo** (e.g. `MP04a` seed 1): ref `stage.intention: none` | e9795c0 `> /parse I didn't say he stole it.`; transcripts e.g. s1:MP04a, s1:MP04b, s2:MP04a, s2:MP04b
- **MP / listening count** (e.g. `MP03a` seed 1): ref `listening: 55` | e9795c0 `listening: 35`; transcripts e.g. s1:MP03a, s1:MP03b, s1:MP04a, s1:MP04b
- **MP / other info line** (e.g. `MP04a` seed 1): ref `stage.message: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op Not n1 | n1 Op Says n2 n3 | n2 En speaker | n3 Ev Steal agent:n4 th` | e9795c0 `stage.text: What do you mean, stole?`; transcripts e.g. s1:MP04a, s1:MP04b, s2:MP04a, s2:MP04b
- **MP / reply wording/silence** (e.g. `MP04a` seed 1): ref `(info) .: END` | e9795c0 `Wina: Who?`; transcripts e.g. s1:MP04a, s2:MP04a, s3:MP04a
- **MP / turns verdict label** (e.g. `MP01a` seed 1): ref `turns: unobserved: mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 | n3` | e9795c0 `turns: same: mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 | n3 En ad`; transcripts e.g. s1:MP01a, s1:MP01b, s1:MP02a, s1:MP02b
- **S / field choice** (e.g. `S02` seed 1): ref `choice: direct, Ordinary, graph -, anchor None, attention 55, gap None, prior question None, base mcl1 Assert sp:speaker ad:addressee c:Sure` | e9795c0 `choice: direct, Ordinary, graph -, anchor None, attention 35, gap None, prior question None, base mcl1 Assert sp:speaker ad:addressee c:Sure`; transcripts e.g. s1:S02, s1:S03, s1:S06, s1:S08
- **S / field chosen** (e.g. `S02` seed 1): ref `chosen: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Steal agent:n1 theme:n2 source:n3 | n1 En unknown | n2 En unknown | n3 En ` | e9795c0 `chosen: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Take agent:n1 theme:n2 | n1 En unknown | n2 En unknown`; transcripts e.g. s1:S02, s1:S03, s1:S06, s1:S08
- **S / field kept** (e.g. `S02` seed 1): ref `kept: refused: lost` | e9795c0 `kept: not taken in`; transcripts e.g. s1:S02, s1:S03, s1:S06, s1:S08
- **S / field stage.read** (e.g. `S02` seed 1): ref `stage.read: reader=legacy readings=1 unknown=0 class_only=0 unsupported=false` | e9795c0 `stage.read: reader=legacy readings=1 unknown=0 class_only=1 unsupported=false`; transcripts e.g. s1:S02, s1:S03, s1:S06, s1:S08
- **S / listening count** (e.g. `S02` seed 1): ref `listening: 55` | e9795c0 `listening: 35`; transcripts e.g. s1:S02, s1:S03, s1:S06, s1:S08
- **S / turns verdict label** (e.g. `S01` seed 1): ref `turns: unobserved: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Take agent:n1 theme:n2 | n1 En D Person given | n2 En D Thing g` | e9795c0 `turns: differs: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Take agent:n1 theme:n2 | n1 En D Person given | n2 En D Thing give`; transcripts e.g. s1:S01, s1:S02, s1:S03, s1:S06
- **T / turns verdict label** (e.g. `T01a` seed 1): ref `turns: unobserved: mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 | n3` | e9795c0 `turns: same: mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 | n3 En ad`; transcripts e.g. s1:T01a, s1:T01b, s1:T01c, s1:T05
- **W / turns verdict label** (e.g. `W02` seed 1): ref `turns: unobserved: mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 | n1 En addressee | n2 En asked` | e9795c0 `turns: same: mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 | n1 En addressee | n2 En asked`; transcripts e.g. s1:W02, s1:W10a, s2:W02, s2:W10a
- **WINA / turns verdict label** (e.g. `WINA-1` seed 1): ref `turns: differs: mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En asked // mcl1 AskW` | e9795c0 `turns: same: mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En asked // mcl1 AskWh s`; transcripts e.g. s1:WINA-1, s1:WINA-2, s1:WINA-3, s1:WINA-4
- **X / turns verdict label** (e.g. `X15` seed 1): ref `turns: unobserved: mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Op If.unlikely n1 n4 | n1 Ev Buy agent:n2 theme:n3 | n2 En spea` | e9795c0 `turns: same: mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Op If.unlikely n1 n4 | n1 Ev Buy agent:n2 theme:n3 | n2 En speaker | `; transcripts e.g. s1:X15, s2:X15, s3:X15

## Reading of the groups (inferred from the code and the transcripts, not measured against the criteria)

- **Turn verdict label (B, C, S, T, W, WINA, X; 126 + 45 lines):** ref says `turns: unobserved`, e9795c0 says `same` or `differs` for the same turn. `Verdict::Unobserved` is returned when no used text is seen (crates/town/src/speech/observe.rs:69-75); the verdict was added by audit waves 1 and 3 (b27b5ba, 327346f). e9795c0's `same` verdicts were made without an observed use, so they are not evidence. Neutral for speech; the e9795c0 verdicts should not be used as a baseline.
- **Steal kept distinct from Take (S02, S03, S06, S08, MP03a, MP04b; 21 + 12 transcripts):** ref chooses `Steal` with its source, e9795c0 chooses `Take`. Window: f92e98f "Keep English Steal distinct from Take", 4ef83df. Improvement, as far as the Steal cases go (inferred).
- **Negated theft reports (MP04a, x13, x14; 9 + 3 + 3):** e9795c0 answers `What do you mean, stole?` (a clarification); ref answers `I see.` (for "I didn't say he stole it") or `Who?`. Ref's parse of MP04a is `verdict: broken: unexpected`, yet it replies with acceptance. Candidate **regression** (window 3082f3d, 49247bb, be39293; not isolated).
- **Listening/attention (S, MP; 21 + 12 lines):** ref 55, e9795c0 35 for the same turns (listener graph v2, ce91ac4 / 02573f9). Direction is not defined by any criterion read here: **neutral/unknown**.
- **MP11 bake answer:** ref `You need flour and you need wood.`, e9795c0 `You need flour.` (window ee736a9, Bake from one recipe). Possible **improvement**; not verified.
- **Line count:** MP has 6 transcripts where ref is 5 lines longer (the parse block of MP04a/MP04b).

## Exchange suite (scripts/check-talk.py --suite exchange), turns.tsv

Ref (lanes/S2/runs/exchange-ref) and e9795c0 (lanes/S2/runs/exchange-e9795c0) both flag the same 14 turns in 13 scenarios; exit 1 both. Issue string = the failed directive. Replies differ only in x13 and x14 (see above).

| case/turn | directive (issue) | cause class |
|---|---|---|
| w01/2 | review wording | wording (name "Ada" not resident, see objections item 9) |
| w02/1 | wrong chosen MCL; wrong decision MCL | reader |
| w08/2, w09/2 | wrong chosen relation | reader |
| w10/2 | wrong decision MCL | reader |
| w10b/1 | wrong decision MCL | reader |
| w10b/3 | wrong chosen relation | reader |
| w12/1 | wrong decision MCL | reader |
| w17/3 | rejected reply | wording |
| w18a/1 | answered where silence was due | silence |
| x12/1 | wrong chosen MCL; wrong chosen relation; meaning | reader |
| x12a/1 | wrong chosen relation; wrong decision MCL | reader |
| x13/1 | wrong chosen MCL; wrong chosen relation | reader |
| x14/1 | wrong chosen MCL; wrong chosen relation | reader |

No `effect` or `Unobserved` issue was flagged. Denominators: this suite has 61 turns (ref and e9795c0: legacy share 38/61 = 0.623 by count_legacy). The historical figure 34/57 = 0.596 uses 57 turns; the two shares are not on the same denominator (static turn count changed).

## Reader label per family (ref, profile full, seeds 1-3)

Source: `lanes/S2/logs/S2a-reader-by-family-full.txt` (counts of `reader:` lines in /why probes).

| family | probes | turn | composition | family | legacy |
|---|---|---|---|---|---|
| ALL | 492 | 90 | 45 | 0 | 357 |
| B | 42 | 9 | 3 | 0 | 30 |
| C | 36 | 0 | 0 | 0 | 36 |
| MP | 174 | 12 | 6 | 0 | 156 |
| S | 30 | 0 | 0 | 0 | 30 |
| T | 66 | 12 | 0 | 0 | 54 |
| W | 12 | 3 | 0 | 0 | 9 |
| WINA | 126 | 54 | 36 | 0 | 36 |
| X | 6 | 0 | 0 | 0 | 6 |

The `family` reader label never occurs; `unobserved` never occurs. Legacy is 357/492 = 0.726 of probes overall. Procedural (turn or composition) readings are concentrated in WINA (90 of 126) and MP/B/T; C, S and X are all legacy.

## Dev-talk profile fact

`dev-talk` sets `--speech organic` but not `--organic all` (crates/town/src/profile.rs:49-79); the Organic default is all-off (crates/town/src/features.rs:10). Its 164/164 legacy share is a profile fact, not engine quality.
