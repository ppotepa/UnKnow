# F5e: no reply at night (the lab, not the game)

Size: small. Smaller model: yes. Conflicts: `judge.rs` (with F2, F4) and `docs/dialogs/basic.txt` (with F4). Run after F4.

## Symptom and lab case

`refuse-shop` (`time 23:30`): both lines get NO REPLY, reach `Ignored`, indicator g CRACK (decision).

## Finding: correct behaviour, a false crack

`speech.rs` `route` line 1027: `if reply::asleep(g, s.who) || unwilling { ... Reach::Ignored }`; `reply::asleep` (`reply.rs` line 1213) is the body's `Activity::Sleep`. The resident (Wina, home "Drayley house") sleeps from about 22:00: measured with the same two lines at 18:00, 20:00, 21:30 (answered, "No thanks.") and 22:30, 23:30 (reach Ignored, both lines). A sleeping person does not answer a line said in the room; nothing to fix in the game.

## Change (lab only)

1. `docs/dialogs/basic.txt` `refuse-shop`: `time 23:30` becomes `time 21:30` (awake, at home: answers). Add one scenario that SHOWS the sleep so it stays measured:

```
scenario night-asleep
time 23:30
say Good evening.
```
(with `resident role keeper` as the file's default for the scenario is the line `resident role keeper` at the top of the others; copy that line from `thread-it`).
2. `judge.rs` indicator g (line 124): a silence of a resident who is asleep is not a crack. The lab cannot ask the world directly, the transcript has the reach: `Ignored` plus a clock in the night hours. Replace the `None =>` arm:

```rust
            None if t.reach == "Ignored" && night(t.at) => Cell::Na,
            None => Cell::Crack(...existing...),
```
with `fn night(at: u64) -> bool { let h = (at % 86_400) / 3_600; h >= 22 || h < 5 }` (game seconds, `Turn.at`; check against `play.rs` that `at` is game seconds of the day: the transcript shows `d61 23:30:00` for `at`). A resident awake and "Ignored" (unwilling, `reply::willing` under 10) still cracks. If a resident's sleep hours differ (the schedule is per person), 22 to 5 is the lab's rule; say so in a comment.

## New test

`dialogs/mod.rs` tests: play `night-asleep`; assert its `cells[6]` is `judge::Cell::Na` and the transcript has no `crack\tnight-asleep` line. Play `refuse-shop` at 21:30 and assert an answer exists (`g` ok).

## What may move

The lab counts: g cracked 3 falls to 1 (refuse-shop 2 turns leave; `thread-cheaper` turn 4 leaves with F5d). Update `docs/measures/dialogs.md` from the final run. No game pin moves.

## Re-run

`dialogs --suite docs/dialogs/basic.txt --only refuse-shop` and `--only night-asleep`.
