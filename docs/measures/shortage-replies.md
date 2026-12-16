# Why a shortage run has five times the replies (measure of 2S8's slow test)

The ignored test `without_food_differs_from_the_control_slow` (`crates/app-headless/tests/shortage.rs`) is slow because the `--without food` arm holds several times as many lines and replies as the control. [2S9.md](2S9.md) gives "about 5,700 to 6,000 replies over 30 days against 790 to 920" and says it was "not profiled". This file says where the extra lines come from, with numbers, and names the limit that is missing.

## Run

- **Commit:** `feecaba` (main), with the diagnostic of this packet on branch `worktree-agent-a49735677ba42dbf2`. Release build of `uknown-headless` in `D:\Temp\w-replies2`, 2026-12-16, on the worker's machine.
- **Diagnostic (the only code change):** with the environment variable `UKNOWN_SPEECH_MOTIVE` set, each `emit` record of `--speech-log` ends with ` motive=<label>` (`crates/app-headless/src/speechlog.rs`, `emit_line`). Unset, the records are unchanged. Every line of the 10-day runs below has its motive.
- **Runs:** seed 1, 10 days, `--living on --speech organic --speech-metrics`, with and without `--without food`, both with `--speech-log`. The control has 0 hungry on every day; the no-food arm has 30 of 30 hungry from day 2 to day 10.
- **Timing (no logs):** the same two runs, 10 days, seed 1: control 24.9 s, `--without food` 137.1 s (5.5 times). One machine, one run each; other builds shared the disk, so the times carry noise. The 30-day figures of 2S8 (21 s and 211 s) were not run here (the owner's limit is 10 days).

Classes in the tables (from the motive recorded on each line):

- **Reply** = motive `question`: the reply path (`motive.rs` module doc: "Answer is carried out by the chat's reply path, whose lines are tagged `Motive::Question`"). A few news lines with the same motive are counted here too.
- **Request** = a self-started line with motive `hunger`, aimed at one person, that asks (a `?`, "bring", "please", "would / could / can / will you") and does not say "I don't have". This is `CandKind::ExpressNeed` in `Life::candidates`.
- **Hunger remark** = any other `hunger` line (a remark after a refusal, a mutter such as "I have to sleep.").
- **Shortage request** = motive `shortage:<thing>` to a person; **greeting** = motive `greeting`.
- **Self-started** = every line that is not a reply. "Hungry" is the count at the end of each day, from the headless table; hungry person-hours are taken as that count times 24.

## Totals (10 days, seed 1)

| Class | Control | `--without food` | Ratio |
|---|---|---|---|
| Lines (all) | 1,033 | 4,987 | 4.8 |
| Replies (`question`) | 385 | 2,006 | 5.2 |
| Hunger requests | 40 | 1,601 | 40 |
| Hunger remarks | 106 | 814 | 7.7 |
| Shortage requests | 20 | 122 | 6.1 |
| Shortage mutters | 2 | 19 | 9.5 |
| Greetings | 480 | 425 | 0.9 |
| Self-started (not replies) | 648 | 2,981 | 4.6 |

The extra lines are hunger requests and the replies and remarks they bring. Greetings do not grow.

## Per day

Control (hungry 0 on every day; the day's end count in the last column):

| Day | Replies | Hunger requests | Hunger remarks | Shortage requests | Greetings | Self-started | Hungry |
|---|---|---|---|---|---|---|---|
| 1 | 49 | 8 | 13 | 4 | 70 | 95 | 0 |
| 2 | 75 | 4 | 16 | 14 | 55 | 91 | 0 |
| 3 | 34 | 4 | 6 | 1 | 50 | 61 | 0 |
| 4 | 42 | 4 | 11 | 1 | 49 | 65 | 0 |
| 5 | 37 | 3 | 11 | 0 | 46 | 60 | 0 |
| 6 | 28 | 4 | 9 | 0 | 40 | 53 | 0 |
| 7 | 28 | 2 | 9 | 0 | 36 | 47 | 0 |
| 8 | 32 | 3 | 16 | 0 | 47 | 66 | 0 |
| 9 | 32 | 4 | 8 | 0 | 45 | 57 | 0 |
| 10 | 28 | 4 | 7 | 0 | 42 | 53 | 0 |

`--without food` (hungry 0 on day 1, then 30 of 30 on every day):

| Day | Replies | Hunger requests | Hunger remarks | Shortage requests | Greetings | Self-started | Hungry |
|---|---|---|---|---|---|---|---|
| 1 | 65 | 8 | 13 | 13 | 65 | 101 | 0 |
| 2 | 48 | 6 | 16 | 14 | 45 | 83 | 30 |
| 3 | 231 | 190 | 95 | 13 | 41 | 341 | 30 |
| 4 | 240 | 201 | 100 | 11 | 42 | 356 | 30 |
| 5 | 234 | 201 | 101 | 12 | 41 | 357 | 30 |
| 6 | 246 | 203 | 96 | 11 | 34 | 346 | 30 |
| 7 | 235 | 200 | 97 | 11 | 34 | 344 | 30 |
| 8 | 239 | 199 | 104 | 12 | 45 | 361 | 30 |
| 9 | 244 | 200 | 95 | 13 | 38 | 348 | 30 |
| 10 | 224 | 193 | 97 | 12 | 40 | 344 | 30 |

From day 3 on the no-food arm runs at about 200 hunger requests, 240 replies and 100 remarks a day.

## Requests per hungry villager per hour

- 1,601 hunger requests over 270 hungry person-days (9 days of 30 people; day 1 has none hungry): **0.25 a hungry person-hour** (0.22 over all 30 people for 10 days).
- The gap between one resident's own hunger requests: **minimum 119 to 120 minutes, median 120 minutes**, 90th percentile about 10 hours. No gap is shorter than two hours. The two-hour floor is the motive cooldown (`motive.rs`, `Motive::cooldown`: `Hunger => 2 * GameTime::HOUR`; `cooldown_of` gives the tag of a hunger line the same value; the score of a cooling candidate drops by 100, `score`).
- So a hungry person asks about every two hours when someone is near, and the request count scales with how many people are hungry at once.

## Refusals and re-asking

- **93 percent of the hunger requests are refused.** 1,488 of 1,601 are followed by a "no bread" reply from the one asked (the reply's text: "I don't have bread.", "I do not have bread.").
- **No immediate re-ask to the same person.** After a refusal the asker's next hunger request to that same person came at the earliest 119 minutes later, median 593 minutes, because the next request goes to whoever is nearest, not to the one who refused.
- **A reciprocal ask, in 16 percent of refusals.** In 241 of the 1,488 refusals the one who refused asked the asker for bread within 15 minutes. Both are hungry and both have none: the pair pass the same request back and forth.
- **Remarks with the same motive.** The 814 "hunger" remarks are lines such as "Oh, I don't have bread!" or "I have to sleep."; their timing against the refusals was not measured.
- **Pairs.** Within one hour 28 pairs asked each other for bread in both directions.

Example, `--without food`, day 3 to 4 (game seconds from the log, times as the log has them): p24 asks p17 "Could you bring me some bread?" (`hunger`); p17 answers "No thanks. I don't have bread." (`question`) a minute later; 19 minutes after that p17 asks p24 "Would you bring me some bread?" (`hunger`), and p24 answers "Sorry, what do you mean?" (`question`); then p24 asks p17 "Could you bring me some bread?" again about two hours after the first ask, and p17 refuses again. Both are repeated every two hours for the rest of the run.

## The repeated exchanges

Same speaker, listener and text within an hour (`replies2.py`, the ranking by the most in one hour). Seven of 2,259 distinct exchanges repeat at least twice within an hour; none of the control's 856 do.

| Speaker to listener | Text | Most in one hour | All-run count | Motive |
|---|---|---|---|---|
| p0 to p9 | "I don't have flour." | 2 | 22 | question |
| p20 to p9 | "I don't have flour." | 2 | 19 | question |
| p19 to p9 | "I don't have flour." | 2 | 15 | question |
| p24 to p17 | "Sorry, what do you mean?" | 2 | 8 | question |
| p5 to p11 | "Sorry, what do you mean?" | 2 | 6 | question |
| p20 to p8 | "What do you mean?" | 2 | 5 | question |
| p2 to p10 | "Pardon?" | 2 | 3 | question |
| p4 to p27 | "I do not have bread." | 1 | 31 | question |
| p4 to p23 | "I don't have bread." | 1 | 28 | question |
| p5 to p11 | "I don't have bread." | 1 | 28 | question |

The repeats by the hour are small. The big counts are spread over the run: the same refusal by the same person recurs about every two hours to a day. The "what do you mean?" repeats are the repair path (`chat-english-analysis.md`: one clarification per exchange), not the cause of the volume.

## The cause

With no food, everyone is hungry from day 2, and nothing in the request path remembers an answer:

1. **Hunger asks are not recorded.** `Motives::said` (`crates/town/src/motive.rs`, line 776) writes an `Asked` entry only for a shortage request (line 798: `Motive::Shortage(k)` with `CandKind::ExpressNeed`). A hunger request leaves no entry, so no later check can see it was refused.
2. **The shortage rule is not applied to hunger.** `Motives::blocked` (line 616: a request put today and answered, or put twice, is not put again for the same lack) is used only in the cook branch of `Life::candidates` (line 1632, `let open = ...`). The hunger branch (line 1660 onward) does not call it.
3. **The listener is chosen even when believed empty.** The hunger holder is `near.iter().find(believed > 0).or(near.first())` (line 1662): when nobody near is believed to hold bread, the nearest person is asked anyway, including someone who has just said "I don't have bread".
4. **The only brake is the cooldown per resident** (two hours, a hard floor in the measures above). It is per resident, not per listener and not per answer, so a refused person is asked again by someone else as soon as the two hours have passed, and the refused one asks back.

Points 1 to 3 are why the requests stay at the cooldown's pace for every hungry person: the town has about 30 people asking every two hours, 93 percent refused. The 5x is the number of hungry people times that pace. The control has none hungry, so it has almost no requests.

## Where the limit belongs, and what the documents say

- **File and function:** `crates/town/src/motive.rs`, `Life::candidates`, the hunger branch (lines 1660 to 1680), with `Motives::said` (line 776) recording the ask and `Motives::blocked` (line 616) deciding whether it may be put again. `cooldown` (line 130) stays as the floor.
- **What the documents say.** No document gives a number for how often a hungry villager may ask. `docs/overmind.md` says patience "lengthens waiting and lowers interrupting" (section on feelings, line 109 and 184) and says nothing of a cap on asking. The rules that exist are: `docs/chat-english-analysis.md` line 97, "Clarification is allowed once per exchange and an unknown word is asked about once a day"; `docs/lingua.md` line 1622, row 3S8e, "tell a fact, ask, wait a day, ask again" (a re-ask after a day is the designed pattern). The shortage rule in `motive.rs` (once a day per lack, lifted by a new day or a changed lack) is the same idea, and it is not applied to hunger. The `docs/overmind.md` table row for starting a line (line 277) lists "cooldown" as an input, with no value.
- So the document's intent, read from 3S8e and the shortage rule, is "ask once, wait a day, ask again"; the code has that rule for shortages only.

## Proposed fix

Give hunger requests the shortage rule in `crates/town/src/motive.rs`: record each hunger request in `Motives::said` as an `Asked` entry, so `Motives::blocked` applies; skip any listener believed to hold no bread (the `believed > 0` test of line 1662 becomes a filter, not a preference); and when no one near is open to ask, call `note_unmet` and stay silent, as the cook branch already does, instead of asking the nearest again. Then a refused person is not asked again that day, a new day or a changed answer lifts it, and a hungry resident with no open listener stops asking. This is a proposal and is not measured: the expected effect is that the request lines fall toward one per hungry person per day, with greetings and the rest unchanged. It should be measured again at 10 days on seed 1 (`--without food` against the control) and then at 30 days by the owner.

## Not checked

- One seed (1), 10 days, one run each, one machine. The 30-day ratio of 2S8 (211 s against 21 s, about 10 times) was not reproduced; the 10-day ratio here is 5.5 times, and the ratio of lines is 4.8.
- Request, remark and reply classes come from the motive and the text, not from the chat's own reading; the request test is a pattern on the text.
- Hungry person-hours use the end-of-day count times 24.
- The fix is a proposal. Nothing in `motive.rs` was changed except the diagnostic in `speechlog.rs`; no hash was re-recorded.
- The speed question (why the time grows faster than the lines) is not profiled; the lines and the replies grow about 5 times, the time about 5.5 times, so the per-line cost is about the same in both arms.

## Commands

```
set UKNOWN_SPEECH_MOTIVE=1
uknown-headless.exe --seed 1 --days 10 --living on --speech organic --speech-metrics --speech-log ctl-speech.log
uknown-headless.exe --seed 1 --days 10 --living on --speech organic --speech-metrics --without food --speech-log nofood-speech.log
python -I replies2.py nofood-speech.log 0,30,30,30,30,30,30,30,30,30
python -I refusal2.py replies2.py nofood-speech.log
```

The two analysis scripts were kept beside the logs in `D:\Temp\w-replies2`, not in the repository.
