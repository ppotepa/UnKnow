# S2a sample conversations (audit §11)

Rules are stated before choosing. Machine-checkable conditions are in each rule; the first sorted match is used, not the most readable one. All traces are read-only; no new runs.

## 1. Successful: an answered question the engine reads and parses correctly / Udany przypadek: poprawnie odczytane pytanie z odpowiedzią

**Rule.** first sorted campaign session with a player turn whose /why reader is `turn`, whose reply is not `I see.`, and whose /parse verdict is `correct`. Found: `adaptive-branch-borrow-s16`, player line index 0 (0-based, the first line of the session).

```
> Have you got a hammer?
I have one hammer.
> /why
  read: AskIf, confidence 80
  reader: turn
  chosen: mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Hammer given
  deeds: none
  change: none
```
**Trace.** `lanes/S3/campaign/run-ref-39e1cff/adaptive-branch-borrow-s16/frames.jsonl` sha256 `3cb668f3580a4c19e631d2ea5482056b1cc4ff6d7d44554045462ae74755dbc2`. Seed/profile/binary: seed 16, profile full, binary ref 0a05dc6c (lanes/S3 campaign run-ref-39e1cff).
**Verdict.** The reading AskIf(Have, theme Hammer) is right for the question, and the reply 'I have one hammer.' answers it. The /parse verdict is `correct`. Verdict: PASS on this line. The reply's wording ("I have one hammer." for a question about a hammer) is not checked further.

## 2. Apparently successful, wrong graph / Pozornie udany, błędny graf: poprawna odpowiedź powierzchniowa, zły MCL

**Rule.** first exchange-suite scenario (sorted id) whose turns.tsv issue contains `wrong chosen MCL` and whose reply is an answer, not silence. Found: `w02`, player line 1 (1-based, as in turns.tsv). The scenario states its own check: `# chosen 1 ^mcl1 AskWh .*Ev Labour`.

```
> What do you do?
Wina: I am a shopkeeper.
> /why
  read: AskWh(What), confidence 90
  heard_text: What do you do?
  reader: turn
  chosen: mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 | n1 En addressee | n2 En asked
```
**Trace.** `lanes/S2/runs/exchange-ref/w02.txt` sha256 `adf993a03a68be870efd84c54240c5a9ed98005d4bc34f5955d3374025ecf962`. Seed/profile/binary: seed not set (no `/seed` line in `w02.chat`); profile not set (lab default, not read); binary ref 0a05dc6c; run by `check-talk.py --suite exchange` (lanes/S2/logs/S2a-exchange-ref-1.log).
**Verdict.** The reply is a plausible answer to 'What do you do?'. The chosen graph is `Do` with theme `asked`, not the `Labour` the scenario requires, so the reading is wrong although the surface is right. Verdict: FAIL on the graph, PASS on the surface. S4's adapter gives the same class for the kit case (lanes/S4/results/S2-adapter-REPORT.md).

## 3. Needing clarification / Wymaga doprecyzowania: pytanie zwrotne

**Rule.** first sorted campaign session with a player turn whose reply ends with `?` and whose /why reader label is present. Found: `adaptive-branch-borrow-s17`, player line index 5 (0-based).

```
> Is this a loan or a sale?
What?
> /why
  read: Exclaim, confidence 0
  reader: legacy
  chosen: none
  deeds: none
  change: none
```
**Trace.** `lanes/S3/campaign/run-ref-39e1cff/adaptive-branch-borrow-s17/frames.jsonl` sha256 `acc3bd64ada870532c5ae3519003b6800b8533154b5daf22d6a51e509f5cc2fc`. Seed/profile/binary: seed 17, profile full, binary ref 0a05dc6c.
**Verdict.** The question is clear to a person and the reply is a bare 'What?'. The reader is `legacy` and the verdict `unread` (the engine did not read the sentence). The clarification is honest but caused by a reading failure, not by ambiguity. Verdict: FAIL as a clarification (it is needed only because of the reading failure).

## 4. Correctly refused / Poprawnie odmówione

**Rule.** First sorted exchange scenario whose `# goal` demands a refusal (text contains "refusal"), whose first player line gets a refusal reply, whose `/why` names a refusal reason (`kept: refused`), and whose `change` field is `none` (no coins, stock or sale). Checked in order w01 to w07a: w02 demands a refusal but its reply is "I am a shopkeeper." (fails); w03, w05, w06 do not demand one; w07a meets all four.

**Scenario goal (docs/dialogs/exchange-controls.txt):** "With no coins and a need, the answer is an honest refusal, a question back or a delay, and the balance is not disclosed."

```
> /cast keeper
> /hunger 80
> /coins 0
  (info) coins of Wina: 0
> Do you have any bread?
Wina: I don't have bread.
> /why
  reader: turn
  chosen: mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Bread given
  verdict: correct
  kept: refused: act
  reply: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 neg | n1 En speaker | n2 En D Bread
```

**Trace.** `lanes/S2/runs/exchange-ref/w07a.txt` sha256 `9cbf121f96818c47d17e64a4e5564ae4e3724f894a35c96559bf4bdb8eb77e76` (chat: `w07a.chat`). Seed: not set by the script (no `/seed` line); profile: not set (lab default, not read). Binary: ref 0a05dc6c.

**Verdict.** The chosen reading is the question (AskIf Have, bread) and is correct; the reply is the negated Have (`neg`) and `kept: refused: act` names the refusal (the act is refused, because there is no sale without coins). The `change` field is `none`: no sale, no coins moved. Verdict: PASS for this line, on the trace's own fields. Not checked: the world-log ledger itself; the `change` field is the only effect read.

## 5. Handed to the town / Przekazane miastu: efekt w mieście

**Rule.** first sorted campaign session with a `/why deeds` value other than `none`. Found: `adaptive-branch-borrow-s17`, player line index 7 (0-based).

```
> Goodbye.
Bye.
> /why
  read: Farewell, confidence 80
  reader: turn
  chosen: mcl1 Farewell sp:speaker ad:addressee c:Sure s:None | n0 En unknown
  deeds: applied leave
  change: none
```
**Trace.** `lanes/S3/campaign/run-ref-39e1cff/adaptive-branch-borrow-s17/frames.jsonl` sha256 `acc3bd64ada870532c5ae3519003b6800b8533154b5daf22d6a51e509f5cc2fc`. Seed/profile/binary: seed 17, profile full, binary ref 0a05dc6c.
**Verdict.** The farewell is read by the `turn` reader and the deed `applied leave` reaches the town. The reply 'Bye.' matches. The /parse verdict is `unread` for the line, so the deed comes from the farewell reading, not from a parse. Verdict: PASS for the deed, not checked against the world log.

