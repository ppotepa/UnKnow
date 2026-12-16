# F5d: no reply to "I will take the cheaper one."

Size: small. Smaller model: yes. Conflicts: `reply.rs` (with F1, F5a, F5c): run after F5a. The reader side is F3.

## Symptom and lab case

`thread-cheaper` turn 4: "I will take the cheaper one." gets NO REPLY (indicator g, "none planned"). `trade-buy` turn 2 "I will take it." is answered ("I don't have bread."), so the silence is specific to a reading whose thing is empty.

## Cause (exact)

The reader matches "the cheaper one" (`reference.rs comparison`) but with one unpriced thing it picks nothing, so the line is read `Promise Take`, thing not a `Thing` (MCL `n2 En unknown`; `read: act=Promise pred=Take conf=92 missing=[] unknown=0`). In `reply.rs` `respond_one` the arm at line 785 `Act::Promise if ... c.pred == Concept::Take` (organic, no open quote: `open_quote(...).is_none()`) calls `unquoted` (line 1052), whose first line is `let Arg::Thing { concept, .. } = c.thing else { return None };`. None is "no plan". `reply_to` (line 637) then tries `react` only for `Act::Assert`, so a Promise returns no turn and the resident stays silent.

(If a worker finds the thing is `Arg::Third(2)` instead, `lingua::repair` returns `UnresolvedReferent` and `speak` says "Which one do you mean?" already; the lab shows silence, so it is `Arg::None` or `Arg::Unknown` that passes `clear`. Check with one `eprintln!("{:?}", c.thing)` in the arm and remove it.)

## Change

`unquoted` line 1053, replace `else { return None }` by a question of which one (the plan the repair path itself uses, `speech.rs` line 1700: `Say::new(Act::Clarify, Concept::Be).thing(Np::Asked).plan()`):

```rust
    let Arg::Thing { concept, .. } = c.thing else {
        return Some((Say::new(Act::Clarify, Concept::Be).thing(Np::Asked).register(reg).plan(), None, 2 + slow));
    };
```
Text expected: "Which one do you mean?". Do not change `buy` (line 1066): its `None` for "yes to nothing asked" is right.

## New test

In `reply.rs` `mod tests` or `speech.rs` `mod tests` (`Fix`): `fn taking_the_cheaper_one_with_nothing_to_compare_asks_which()`: `f.ask_host("How much is the bread?")` then `f.ask_host("I will take the cheaper one.")`, assert the second answer's `plan.utt.act == Act::Clarify` and `utter.text == "Which one do you mean?"`. (If the fixture's bread has two priced things the line may resolve; then ask "How much is the wood?" first so that only one thing is spoken of, or use a line with the pick but a bare thing: the reading must be the unresolved one.)

## What may move

Goldens that contain a line "I'll take the cheaper one" or a Promise Take with no thing: none known. `town-pin-run`/`said-run` should not move; if one moves, the only acceptable diff is a "Which one do you mean?" where there was no line.

## Re-run

`dialogs --suite docs/dialogs/basic.txt --only thread-cheaper`. Before: turn 4 NO REPLY, g CRACK. After: "Which one do you mean?"; g ok. (Turn 4 indicator a stays cracked until F3 and more: the reading holds nothing of the talk; that is correct and honest, the unresolved reading is asked about.)
