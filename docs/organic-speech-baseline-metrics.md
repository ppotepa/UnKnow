# Organic speech: baseline speech metrics (packet B1)

Measured on the old speech (`--speech old`) with `--speech-metrics`, 30 residents, 7 days, seeds 201 to 204 (development seeds). Every number is an integer; `_pm` is per mille (1000 = all), so `lines_per_resident_day_mean_pm=2123` is 2.123 lines per resident per day.

## How the lines are seen

- Legacy resident talk has no text in the town core; the game words it with the rule voice. The driver words each talk, news and startle happening with the same voice tables (`Talk` as `legacy-talk`, `News` and `Startle` as `voice`). The text is a stand-in, not the game's own salt, so exact strings differ from a game session; counts and repeat behaviour are those of the same tables.
- The chat with the visitor (`--script`) is read from the run's log. A question is a visitor line ending in `?` or starting with a question word. The reply is the first resident line after it, before the next visitor line. Content reply = anything but "what do you mean"; clarify = the "Sorry, what do you mean?" reply.
- No motive: every legacy and voice line; chat replies count as motivated only when they answer a question.
- Repeat: a line the same speaker already said, at most 7 days earlier, over all residents' lines.
- `deliveries_per_utterance` is known only for chat replies (listeners who were not out of range).
- Measures do not change the state hash (checked on every run below).

## Commands

```
cargo build -p app-headless            # CARGO_TARGET_DIR=D:\Temp\os-b1
uknown-headless --seed S --days 7 --living on --speech old --speech-metrics
uknown-headless --seed S --days 7 --speech old --script D:\Temp\os-b1\inn.txt --speech-metrics
```

`inn.txt` (lines on two days, then a closing line on day 7 so the script spans the week):

```
08:00 goto inn
08:05 say Good morning.
08:10 say How much bread do you have?
08:15 say How much is the bread?
08:20 say I would like to buy a loaf of bread.
08:25 say What is your name?
08:30 say Do you have any moonstone?
08:35 say Where is the well?
+1 08:05 ... the same seven lines at +1 08:05 to +1 08:35
+6 20:00 say Good evening.
```

## Living, no script

| seed | lines | per resident-day mean_pm / max | exact repeat 7d_pm | distinct_pm | no motive_pm |
|---|---|---|---|---|---|
| 201 | 446 | 2123 / 17 | 73 | 760 | 1000 |
| 202 | 449 | 2138 / 18 | 71 | 777 | 1000 |
| 203 | 393 | 1871 / 11 | 38 | 816 | 1000 |
| 204 | 439 | 2090 / 10 | 47 | 829 | 1000 |

State hashes: 201 `40361eb8be06a556`, 202 `c6448f0b755d9e78`, 203 `e519934ca0bee13c`, 204 `63a18a884366972e`.

## With the inn script

| seed | lines | per resident-day mean_pm / max | repeat_pm | distinct_pm | no motive_pm | questions | content / clarify / none_pm | deliveries per utterance_pm |
|---|---|---|---|---|---|---|---|---|
| 201 | 454 | 2161 / 17 | 94 | 746 | 977 | 10 | 400 / 600 / 0 | 3933 |
| 202 | 454 | 2161 / 18 | 83 | 773 | 977 | 10 | 400 / 600 / 0 | 2333 |
| 203 | 403 | 1919 / 11 | 59 | 801 | 975 | 10 | 400 / 600 / 0 | 3000 |
| 204 | 451 | 2147 / 11 | 59 | 813 | 977 | 10 | 400 / 600 / 0 | 2733 |

State hashes: 201 `44d32a08eebf384e`, 202 `79dec9d84aeb3221`, 203 `83ae1620edba0c9f`, 204 `f62a26914990460a`.

Of the ten questions (five asked on each of two days) the old chat answers four with content and six with the clarify reply; none stays unanswered.

## Not checked

One script, one town size (30), debug build, one run per seed (runs are deterministic). The wording of legacy talk is the driver's stand-in for the game's.
