# F5c: refusals with no reason ("No thanks.", "No.")

Size: medium. Part mechanical (steps 1 and 2), part design (step 3: say so before starting). Smaller model: steps 1 and 2 yes; step 3 needs a bigger model or the owner. Conflicts: `reply.rs` (with F1, F5a, F5d): run after F5d and before F1.

## Symptom and lab cases

Indicator d: 5 of 10 refusals have no reason. `thread-whynot` turn 1 ("Can I have some bread for free?" "No thanks."), `refuse-loan` ("Lend me ten coins." "No thanks."), `trait-warm` / `trait-cold` turn 3 ("Can I have some bread?" "No thanks."), `refuse-hard` ("Can I stay here tonight?" "No."). The follow-up "Why not?" then gets "I don't know." (`thread-whynot` turn 2, `refuse-loan` turn 2): the reader has no last refusal to give the reason of, see F3/F5 notes below.

## Causes (exact), by line

1. "Can I have (some) bread?" (`Request`, `pred Have`, agent Speaker, thing bread): none of the arms of `respond_one` takes a Request with `pred Have` (the price arm at line 788 takes `Cost | Buy | Give | Take`), so it falls to line 855: `Act::Request if w >= 25 => Some((plan(Act::Refuse, None, Certainty::Sure, reg), ...))`, a bare Refuse ("No thanks."). The host who holds eight loaves refuses to sell, which is wrong, not only reasonless: "Give me some bread." (pred Give) gets "The bread costs two coins." (`refuse-free` turn 1).
2. "Lend me ten coins." (`Request`, `pred Lend`, `coins Some(10)`): the borrow arm (line 827) is `c.pred == Concept::Borrow`; `Lend` is not matched, so the same line 855.
3. "Can I stay here tonight?" (`pred Stay`) and anything else the rules do not ground: the same line 855 (here printed "No." because the register is Curt).

## Change

### Step 1 (mechanical): a request to have a thing is a request for its price

Insert before line 854 (`// A request that parsed but nothing grounds`):

```rust
        // "Can I have bread?": a request to have a thing is the buyer's question of the price (as "Give me bread.").
        Act::Request if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && matches!(c.thing, Arg::Thing { .. })) => {
            price(me, asker, c?, ctx, g, reg, slow, tr)
        }
```
After F5a, a resident without stock says "I don't have bread." (a reason), and the host says "The bread costs 2 coins." Indicator d then no longer applies to those lines (no refusal at all). Check `refuse-free`, `thread-whynot`, `trait-warm`, `trait-cold`.

### Step 2 (mechanical): lending coins is refused with a reason

Insert before line 827:

```rust
        // "Lend me ten coins.": a refusal that says why (what is held is the ledger's, not invented).
        Act::Request if c.is_some_and(|c| c.pred == Concept::Lend && c.coins.is_some()) => {
            Some((lend_refusal(me, c?, g, reg), None, 3 + slow))
        }
```
with, near `no_have`:

```rust
fn lend_refusal(me: PersonId, c: &Content, g: &Ground, reg: Register) -> SpeechPlan {
    let held = g.living.map_or(0, |l| l.ledger.coins(crate::ledger::Account::Person(me)));
    Say::new(Act::Refuse, Concept::Lend)
        .agent(Np::Speaker).patient(Np::Addressee).coins(c.coins.unwrap_or(0))
        .because(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).coins(held))
        .register(reg).plan()
}
```
The reason is the real purse of the resident ("because I have N coins"). The realizer must word it: build the plan in a unit test first and print `Engine.realize(&plan, &cx).text` (see `say.rs` line 768 for a plan of the same shape: `Say::new(Act::Refuse, C::Buy)...because(...)`). Accept the wording if it is a clause with "because" ("I won't lend you 10 coins because I have 37 coins."); if the realizer gives a bare refusal or loses the reason, STOP and report: then the composer needs a line (not Haiku work).

### Step 3 (design, do NOT give to a small model): the generic refusal

Line 855 will still say "No thanks." to "Can I stay here tonight?" and anything ungrounded. A reason there must come from a ground fact (no room: the inn's beds; the shop closed; the resident busy). That is a table of reasons by `pred` against the world, a decision-layer design with a composer line for each. Options for the owner: (a) keep the bare refusal and relax indicator d to "reason or an unconditional refusal of a forbidden thing"; (b) change line 855 to the clarify "Sorry, what do you mean?" for predicates with no ground (honest: the resident did not understand what is being asked); (c) one reason table by `pred`. Recommended: (b) for `Stay`, `Open`, `Do` and others the reader read but nothing grounds; (c) later. Not specified further here.

## New tests

`speech.rs` `mod tests` with `Fix`:
- `fn can_i_have_bread_is_the_price_not_a_refusal()`: `ask_host("Can I have some bread?")`, assert `plan.utt.act != Act::Refuse` and `text` contains "bread".
- `fn lending_coins_is_refused_with_a_reason()`: `ask_host("Lend me ten coins.")`, assert `plan.utt.act == Act::Refuse` and `plan.utt.content.as_ref().is_some_and(|c| c.reason.is_some())` and `text.contains("because")`. (The lab marks the reason when `AnswerView.reason` is true or the text has a reason word, `judge.rs` line 106.)

## What may move

`golden/town-pin-scenes.txt` (scripted requests), `town-pin-run.txt`, `town-pin-said-run.txt`: a "No thanks." that becomes a price or a reason for a "Can I have X" or a lend request is intended. Acceptable only when the diff is on such lines. Tests that expect the old refusal (search `Act::Refuse` in `speech.rs` tests, line 3870 "a_hostile ... answers curtly": that one is `What is your name?` and is unaffected).

## Re-run

`dialogs --suite docs/dialogs/basic.txt --only thread-whynot` (also `refuse-loan`, `trait-warm`, `trait-cold`, `refuse-free`, `refuse-hard`). Expected: `thread-whynot` turn 1 answers the price or "I don't have bread." (no refusal); `refuse-loan` turn 1 "... because ..."; `refuse-hard` unchanged until step 3. "Why not?" after a refusal stays an F3-adjacent reader matter: `last_refusal` (reference.rs line 143) needs `cx.last` to be the refusal, but `cx.last` is the resident's plan, which it is; the cracks of `thread-whynot` turn 2 are indicator a (the reading has no topic of the talk), a lab matter like F2: after step 1 there is no refusal to ask about.
