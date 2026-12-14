# Playtest 1 (probe, `--living on`, seeds 1 and 2, road scenario)

Raw sessions: `D:\Temp\lw-playtest\` (`s1-seed1.out`, `s1-seed2.out`, `s2*-seed1.out`, `s4-seed1.out`, `r1-seed1.out`, `r2-seed2.out`). Command files beside them. Nothing was fixed.

## Faults

| # | Severity | Fault | Likely place |
|---|---|---|---|
| 1 | wrong fact | `state` has no project / stage lines in the road scenario, and `research` is absent from state, so "how goes the road" cannot be checked against state at all. docs/probe.md promises project lines. | `crates/app-game/src/probe*` / state writer, docs/probe.md |
| 2 | silent failure | "How goes the road?" is answered "Sorry, what do you mean?" on days 61, 65 and 69 (seed 1 road). No progress is ever reported. | `crates/lingua` (intent for road/project status), `crates/app-game/src/converse.rs` |
| 3 | silent failure | Seed 2, inn at noon: no person is in the inn (the keeper is elsewhere). Every `say` (greeting, bread, price, buy) returns `said` and then `timeout`; no line says nobody hears. The whole session 1 is dead on this seed. | `crates/app-game/src/converse.rs`, `crates/genesis` / schedules (inn staffing at 12:00) |
| 4 | silent failure | `say /to Lemon Do you have bread?`, `/to Zorblax ...`, `/to Lemon`, `/to` are sent as plain text, no reply, no `err`, no "unknown name" message. Also `say Lemon, how much is the bread?` (name learnt) gets no reply. | `crates/app-game/src/converse.rs`, `crates/lingua/src/parse.rs` |
| 5 | wrong fact | `whisper Lemon ...` and `whisper "Lemon Marler" ...` fail with "Nobody near answers to that." right after the keeper said "My name is Lemon Marler." and stands 2 tiles away. A learnt name is not accepted. `whisper cook` and `whisper innkeeper` fail too, though the keeper's own ambient line says "The cook's work is thankless". Only the look word `keeper` works. | `crates/app-game/src/pointer.rs` / probe whisper resolver, `crates/know` |
| 6 | odd wording | The whisper error is written into the chat log as a world event: `line who="" text="Saw: Nobody near answers to that." src=happened` (four times), plus a toast. | `crates/app-game/src/journal.rs` / probe error path |
| 7 | wrong fact | After the purchase: `inventory` says `coins coins=40 purse=38`; `state` says `coins=40 purse=38`. The loaf is held, 2 coins left the ledger, but the carried coins did not change. docs/probe.md says `coins` is what the player carries. | `crates/app-game/src/shop.rs`, `crates/overmind/src/apply.rs` |
| 8 | odd wording | "Thank you." after buying is answered "Yes of course." (the same line as the sale confirmation). The sale reply to "I'll take it." is also only "Yes of course." with no price or count. | `crates/lingua` reply templates, `crates/phrase/src/sentence.rs` |
| 9 | silent failure | Questions the inn cannot answer all give "Sorry, what do you mean?": "Do you have a sword?", "Where is the well?", "Can you lend me an axe?", "Can I have it for free?", "blorp zazz", the 219-character line, the emoji line. A missing item is not said to be missing. | `crates/lingua/src/parse.rs`, `crates/lingua/src/blur.rs` |
| 10 | odd wording | The emoji line is echoed in the chat as `text=?` (`line who=You text=? src=said`). The `said` response shows the emoji, the log shows `?`. | `crates/present/src/font.rs` / chat line store |
| 11 | odd wording | "Who are you?" and "What is your name?" give the identical reply; no role is told. After a purchase, both stay unchanged. | `crates/lingua` |
| 12 | odd wording | The keeper repeats ambient lines every 3 game minutes ("Hmph. The cook's work is thankless." / "Tsk. Everything takes too long." / "Pah. I have had enough of it."), 50 times in one wait; the next morning the same person says "The cook's lot is a good one". Mood contradicts itself day to day, and all ambient output floods the `wait` response (hundreds of lines for `wait minutes=240`). | `crates/app-game/src/wild.rs` / `crates/overmind/src/society.rs`, probe `wait` output |
| 13 | odd wording | `examine` at (5,2) says "Nothing is on the counter." while the loaves (qty 8) lie on the counter at x=1; `examine` picks the nearest counter tile only. Also the doc names `goto table` and `goto counter`: both give `err unknown place table` / `counter`. | `crates/app-game/src/interior.rs`, probe `goto` / docs/probe.md |
| 14 | odd wording | `thing` lines duplicate: two bowls (ids 4, 6) on the same tile, two cups (5, 7) on the same tile; the loaf stack shows `qty=7 on=8` after a sale (stale `on`). | `crates/app-game/src/room.rs` / `board.rs` |
| 15 | silent failure | `act` facing a person opens the talk menu; every later `say` / `call` returns `err busy: a talk or a window has the keys`, and no probe command closes it (only `key`). A probe session can be locked by one `act`. | probe `act` / `crates/app-game/src/pointer.rs` |
| 16 | odd wording | An unrequested reply: after `whisper keeper psst, do you have bread?` (accepted, `whispered to=keeper`) the answer, 1 minute later, is "Hmph. The cook's work is thankless." The whisper itself is never answered. | `crates/app-game/src/converse.rs` |
| 17 | odd wording | `say` with empty text: `err say needs text` (correct), but `wait reply` after it then reports `timeout`. `state` field names differ from docs/probe.md (`time day=61 clock=...`, no `at=`, no `held=`). Day starts at 61, docs say day 1. | docs/probe.md, probe state writer |

Not faulty but to know: nobody is in the inn at 16:05, 23:05, 04:05; replies need `wait reply` (they are not in the `say` response). No crash and no hang in any session; every `err` seen is listed above.

Severity count: wrong fact 3 (1, 5, 7), silent failure 5 (2, 3, 4, 9, 15), odd wording 9.

## Transcripts relied on

Seed 1, inn (`s1-seed1.out`):

```
line t=12:03 who="a broad middle-aged balding stranger in orange" text="Good day." src=heard
said text="Do you have bread?"
line ... text="I have eight loaves." src=heard
said text="How much is it?"
line ... text="The bread costs 2 coins." src=heard
said text="I'll take it."
line ... text="Yes of course." src=heard
said text="Thank you."
line ... text="Yes of course." src=heard
item kind="loaf of bread" qty=1
held id=83 kind=loaf qty=1 owner=Person(PersonId(16))
coins coins=40 purse=38
said text="Do you have a sword?"      -> "Sorry, what do you mean?"
said text="What is your name?"       -> "My name is Lemon Marler."
said text="Who are you?"             -> "My name is Lemon Marler."
said text="Where is the well?"       -> "Sorry, what do you mean?"
err say needs text
said text=😀 ... line who=You text=? src=said
said text="Do you have bread?"       -> "I have seven loaves."   (state: loaf qty=7)
said text=Goodbye.                   -> "Farewell."
```

Seed 2, inn (`s1-seed2.out`): `arrived x=7 y=8 place="The Ember Barrel"`, then for every `say`: `said text="Do you have bread?"` / `timeout secs=10`; `coins coins=40 purse=40` to the end; no `person` line in the inn.

Whisper and calling (`s2d-seed1.out`):

```
called text=Hello!                      -> "Good day."
said text="/to Lemon Do you have bread?"   timeout secs=10
whispered to=keeper text="psst, do you have bread?"   timeout secs=10
err Nobody near answers to that.        (whisper Lemon, whisper "Lemon Marler", whisper innkeeper)
line t=12:06 ... text="Hmph. The cook's work is thankless." src=heard
```

Greetings by day part (`s4-seed1.out`): 12:05 "Good day."; 19:05 "Good evening." (from a patron); 08:06 "Good morning." (after `call Good morning.`). Ambient: "Fine morning." from 07:00, "Fine evening." from 18:36, "Fine night." at 22:00. No reply at 16:05, 23:05 and 04:05 (nobody in the inn).

Road, seed 1 (`r1-seed1.out`):

```
day 61  say Why don't we build a road through the forest?  -> "I don't need a road because I don't go to the forest."   (stallkeeper in pink)
day 61  say How goes the road?                             -> "Sorry, what do you mean?"
day 65  say How goes the road?                             -> "Sorry, what do you mean?"
day 69  say How goes the road?                             -> "Sorry, what do you mean?"
day 69  say Why don't we build a road through the forest?  -> "I need a road because I go to the forest."          (broad stranger in red)
```

`state` in these runs held no project line at any day.

Probe lock (`r2-seed2.out`): after `act` facing a person: `card ... text="> Talk | - Trade"`, then `err busy: a talk or a window has the keys` for every `call` and `say`.

## What worked

- `goto` to inn, square, well, forge ("Venn Forge"), farm ("Woldley Farm"), home ("Garr house"), shrine; bad words give `err unknown place banana`, `err 9999,9999 is not walkable`, `err goto needs a place or x,y`.
- Bread facts match state: 8 loaves, price 2, after sale 7 loaves and purse 38; the same question asked twice gives the same answer.
- `wait minutes=240/180/300` moves `time` exactly; residents' `activity` changes from `work` to `social` (19:05); daypart greetings are right.
- Empty `say` gives a clear `err`; whisper with no text gives `err whisper needs NAME TEXT`; no hang, no crash; every game process was stopped by `-Stop` (none left).
