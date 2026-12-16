# Measures: organic speech over all variants of conversation scenarios (2026-12-16)

The owner's goal: speech that is organic, tested over every variant of a conversation, not over a hand-written list. The lab now has a catalogue of intents with oracles, a generator that paraphrases them with noise, a context matrix, and a score. Lab only: no game behaviour changed; the oracles only read the world.

## What exists

- `docs/dialogs/intents.txt`: 61 intents in 10 groups (identity, state, place, time, commerce, request, social, manners, meta, smalltalk), 4 to 8 templates each and follow-up lines for some. Each names an oracle.
- `crates/app-headless/src/dialogs/oracle.rs`: the oracles, in Rust, checked against what the transcript header prints (trade, name, age, home, work, places, people, goods held, the real price of bread for this player and for a stranger, hunger, tension, the clock). Examples: job names the trade; price of bread gives the keeper's real quote, price of a thing not held says plainly it is not held; where-is names the real place or a direction (an absent place must be said not to be known); time must agree with the hour; insult must not be friendly. An intent with no checkable fact is "on topic and not a dead end".
- `gen.rs`: `uknown-headless dialogs --generate --intents docs/dialogs/intents.txt --seed S --n N [--profile P,P2] [--out DIR] [--sample K] [--verify]`. N intent lines (templates, slots from the world, noise: lowercase, missing or doubled punctuation, contractions, chat spelling, one-letter typos, politeness wrappers) in a matrix of six residents (keeper at 10, warm host at 8, irritable smith at 14, wary farmer at 17, stern warden at 19, hungry cook at 12) and thread shapes: opening, follow-up, ellipsis ("And you?", "Why?"), topic change, the same question twice, and memory (tell a name, a trade, an origin, then ask in the same talk, after 1 hour, the next day). Seed 1, N 2000 gives 470 scenarios and 2899 lines said. Scenarios run on all cores (one town each); `--verify` plays twice and compares the text.
- `organic.rs`: the metrics, the report, the 30 worst exchanges, and the blind sample (`organic.sample.txt` for the owner, key apart; grade natural / artificial / cut off).

## Metrics (per intent, over the lines its own oracle judges)

pass: the oracle held. dead: no answer, "I don't know.", "Come again?", "Hm?", "No thanks." with no reason. rep: the same wording (after hiding the resident's own name, trade, places, goods and numbers, so a correct fact may repeat) said again by the same resident to the same intent; lower is better. var: how many of the six residents say it in a wording of their own. init: the answer asks back or adds a second sentence. score = 100 (0.5 pass + 0.2 (1 - dead) + 0.1 (1 - rep) + 0.1 var + 0.1 init). Lines said when the resident is asleep (22:00 to 05:00) are skipped.

## Baseline to beat (seed 1, n 2000, `dev-talk`; `full` is within 0.5 of each cell and the same total)

| intent | group | oracle | n | pass | dead | rep | var | init | score |
|---|---|---|---|---|---|---|---|---|---|
| job | identity | Trade | 35 | 17% | 83% | 51% | 0.80 | 63% | 31 |
| name | identity | Name | 48 | 15% | 83% | 56% | 1.00 | 54% | 30 |
| whoami | identity | Whoami | 33 | 12% | 88% | 52% | 1.00 | 64% | 30 |
| age | identity | Age | 40 | 0% | 100% | 72% | 1.00 | 98% | 22 |
| origin | identity | Origin | 44 | 0% | 100% | 59% | 0.33 | 84% | 16 |
| family | identity | Family | 35 | 0% | 100% | 69% | 0.50 | 89% | 17 |
| home | identity | Home | 41 | 51% | 49% | 61% | 0.40 | 44% | 48 |
| workplace | identity | Work | 38 | 32% | 68% | 63% | 1.00 | 66% | 42 |
| mood | state | Mood | 42 | 10% | 83% | 52% | 0.75 | 50% | 25 |
| smalltalk-day | state | Mood | 40 | 18% | 80% | 72% | 0.80 | 78% | 31 |
| hunger | state | Hunger | 36 | 0% | 100% | 58% | 0.40 | 89% | 17 |
| health | state | Health | 41 | 0% | 100% | 68% | 0.75 | 49% | 16 |
| busy | state | Topic | 34 | 6% | 94% | 44% | 0.80 | 68% | 24 |
| where-place | place | Place | 48 | 6% | 90% | 56% | 1.00 | 73% | 27 |
| way | place | Way | 38 | 0% | 100% | 53% | 0.50 | 89% | 19 |
| distance | place | Distance | 40 | 0% | 100% | 72% | 0.75 | 75% | 18 |
| absent-place | place | Place | 31 | 0% | 100% | 42% | 0.60 | 100% | 22 |
| where-am-i | place | PlaceAny | 34 | 41% | 59% | 47% | 0.75 | 56% | 47 |
| where-sleep | place | PlaceAny | 38 | 18% | 82% | 58% | 0.75 | 24% | 27 |
| where-eat | place | PlaceAny | 40 | 32% | 68% | 68% | 0.75 | 25% | 36 |
| where-buy | place | PlaceAny | 33 | 21% | 79% | 61% | 1.00 | 24% | 31 |
| where-person | place | Person | 36 | 19% | 92% | 61% | 1.00 | 72% | 32 |
| time | time | Time | 38 | 5% | 89% | 42% | 0.75 | 47% | 23 |
| day | time | Day | 37 | 32% | 59% | 70% | 1.00 | 30% | 40 |
| weather | time | Weather | 32 | 0% | 100% | 59% | 0.75 | 66% | 18 |
| season | time | Season | 39 | 23% | 64% | 51% | 0.75 | 41% | 35 |
| price | commerce | Price | 41 | 10% | 90% | 56% | 0.50 | 78% | 24 |
| stock | commerce | Stock | 39 | 0% | 100% | 67% | 0.75 | 51% | 16 |
| buy-have | commerce | Buy | 41 | 2% | 98% | 37% | 0.67 | 71% | 22 |
| buy-want | commerce | Buy | 44 | 25% | 73% | 48% | 0.60 | 52% | 34 |
| sell-player | commerce | Sell | 34 | 6% | 94% | 44% | 0.75 | 74% | 25 |
| haggle | commerce | Haggle | 45 | 0% | 100% | 64% | 0.75 | 98% | 21 |
| pay | commerce | Topic | 36 | 0% | 100% | 64% | 0.50 | 92% | 18 |
| borrow | commerce | Help | 38 | 13% | 87% | 61% | 1.00 | 45% | 28 |
| help | request | Help | 39 | 0% | 100% | 49% | 0.75 | 38% | 16 |
| follow-me | request | Follow | 36 | 0% | 100% | 69% | 1.00 | 47% | 18 |
| wait-here | request | Follow | 31 | 0% | 100% | 61% | 0.75 | 29% | 14 |
| bring | request | Follow | 37 | 38% | 62% | 57% | 1.00 | 38% | 45 |
| gossip | social | Gossip | 35 | 0% | 97% | 63% | 0.67 | 63% | 17 |
| news | social | Gossip | 37 | 43% | 57% | 59% | 0.80 | 57% | 48 |
| about-person | social | Person | 44 | 48% | 84% | 50% | 0.80 | 36% | 44 |
| opinion-person | social | Opinion | 41 | 5% | 95% | 63% | 1.00 | 71% | 24 |
| opinion-place | social | Opinion | 30 | 0% | 97% | 57% | 0.67 | 70% | 19 |
| safe | social | Topic | 43 | 0% | 100% | 49% | 0.50 | 95% | 20 |
| greeting | manners | Greet | 35 | 69% | 31% | 74% | 0.67 | 29% | 60 |
| greeting-time | manners | Greet | 37 | 38% | 62% | 70% | 1.00 | 59% | 45 |
| farewell | manners | Farewell | 37 | 65% | 35% | 62% | 0.40 | 30% | 56 |
| thanks | manners | Thanks | 37 | 19% | 73% | 73% | 0.80 | 59% | 32 |
| apology | manners | Apology | 35 | 66% | 34% | 69% | 0.75 | 26% | 59 |
| compliment | manners | Compliment | 39 | 5% | 77% | 59% | 0.80 | 59% | 25 |
| insult | manners | Insult | 34 | 0% | 100% | 53% | 0.75 | 91% | 21 |
| threat | manners | Insult | 36 | 0% | 100% | 72% | 1.00 | 97% | 23 |
| repeat | meta | Topic | 32 | 0% | 100% | 62% | 0.50 | 88% | 18 |
| understand | meta | Topic | 34 | 0% | 100% | 79% | 1.00 | 100% | 22 |
| speak-up | meta | Topic | 37 | 0% | 100% | 68% | 0.80 | 92% | 20 |
| agree | meta | Topic | 39 | 51% | 49% | 69% | 0.75 | 49% | 51 |
| disagree | meta | Topic | 35 | 0% | 100% | 43% | 0.67 | 94% | 22 |
| smalltalk-nice | smalltalk | Topic | 40 | 25% | 75% | 65% | 0.80 | 78% | 37 |
| smalltalk-fun | smalltalk | Topic | 34 | 0% | 100% | 59% | 0.75 | 82% | 20 |
| smalltalk-know-me | smalltalk | Topic | 36 | 0% | 100% | 69% | 1.00 | 64% | 19 |
| joke | smalltalk | Topic | 35 | 0% | 100% | 60% | 0.20 | 83% | 14 |

**Total score 28.2 of 100** (mean of 61 intents). All lines: pass 15%, dead 85%, init 64% of 2294.

| group | intents | mean score |
|---|---|---|
| commerce | 8 | 23.4 |
| identity | 8 | 29.6 |
| manners | 8 | 40.2 |
| meta | 5 | 26.6 |
| place | 9 | 28.8 |
| request | 4 | 23.3 |
| smalltalk | 4 | 22.6 |
| social | 6 | 28.6 |
| state | 5 | 22.7 |
| time | 4 | 29.1 |

| thread shape | n | pass | dead | note |
|---|---|---|---|---|
| open | 1877 | 15% | 85% |  |
| follow | 70 | 3% | 100% |  |
| ellipsis | 348 | 0% | 86% |  |
| change | 169 | 20% | 80% |  |
| twice | 178 | 16% | 85% | the same text again to the same question: 70 of 178 |

| memory: the player tells, then asks | n per cell | in the same talk | after 1 hour | the next day |
|---|---|---|---|---|
| name | 6 | 100% | 100% | 100% |
| trade | 6 | 0% | 0% | 0% |
| origin | 6 | 0% | 0% | 0% |

| resident | n | pass | dead |
|---|---|---|---|
| keeper 10:00 | 418 | 12% | 89% |
| warm host 08:00 | 395 | 21% | 79% |
| irritable smith 14:00 | 425 | 15% | 85% |
| wary farmer 17:00 | 393 | 12% | 88% |
| stern warden 19:00 | 272 | 16% | 84% |
| hungry cook 12:00 | 391 | 13% | 82% |

Worst intents: wait-here (14), joke (14), health (16), origin (16), stock (16).

`full` on the same lines: total score 28.2, pass 15%, dead 85%, memory the same, worst intents wait-here, joke, stock, health, origin. Both profiles are the same to within wording.

## Reading the baseline

- Dead ends are 85% of the answers: "Sorry, what do you mean?", "I don't know.", "No thanks.", "Hm?". The few intents that pass are the social ones (greeting 69%, farewell 65%, apology 66%, agree 51%) and a handful of facts the game already answers: home, where-am-i, news, about-person, where-eat, where-sleep.
- Not answered at all by anything but a repair question: age, origin, family, hunger, health, the way, distance, weather, stock, haggle, help, follow, insult, threat, repeat, understand, joke. Insult and threat are never answered as an insult (the oracle wants "not friendly").
- Memory: a told name comes back (100%, same talk, an hour, a day); a told trade and a told origin do not (0%): "I see." and then "I don't know." (this agrees with docs/measures/dialogs.md).
- Ellipsis ("And you?", "Why?") passes 0%: the answer repeats ("I am well.") or has nothing to do with the thread.
- The same question twice gets the same text again in 70 of 178 pairs.
- Variety by character is high only because the dead-end fallbacks differ by wording; the warm host answers best (21% pass), the keeper and the wary farmer worst (12%).

## How to repeat

`uknown-headless dialogs --generate --intents docs/dialogs/intents.txt --seed 1 --n 2000 --profile dev-talk,full --out DIR --sample 30 --verify` (about 3 minutes a profile on 16 cores, release build). The out folder holds `organic.report.md`, per-profile `organic.<profile>.lines.tsv` (every exchange with its verdict and the reason) and transcripts, and the blind sample with its key. Compare a later run with this table; a change that is better raises pass and score and lowers dead.
