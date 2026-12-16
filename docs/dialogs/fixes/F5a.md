# F5a: "I don't know." for the price of bread the resident does not have

Size: small. Smaller model: yes. Conflicts: `crates/town/src/reply.rs` (with F1, F5c, F5d): run in the order F5a, F5d, F5c, F1.

## Symptom and lab cases

`trade-price`, `twice-price`, `thread-it`, `thread-cheaper` turn 1, `farewell-after-trade`, `multi-greet-ask`: "How much is the bread?" gets "I don't know." from the keeper, clerk, smith, stallkeeper, farmer. The same resident answers "Do you have bread?" with "I don't have bread." Checked with seven trades on seed 1: only the host and the cook hold bread and answer "The bread costs 2 coins." The others have none, and the honest answer is the second one, not "I don't know."

(The measure said "the store's own bread"; in this town the store holds none: `own_things` is empty for the keeper and the clerk.)

## Cause (exact)

`reply.rs` `fn price` (line 936) calls `priced` (line 918). For `Arg::Thing { concept: Bread, referent: None }` `priced` does `let kind = kind_for(...)?; (own_things(g, me, kind).first()?.0, kind)` (line 925 to 926): when the resident has none the `?` returns None, and `price` turns every None into `dk(reg)` (line 938: `let Some((id, kind, concept)) = priced(...) else { return dk(reg) }`).

## Change

In `price`, tell "none held" apart from "cannot tell". Replace line 938 with:

```rust
    let Some((id, kind, concept)) = priced(me, c, ctx, g, tr.organic) else {
        // A thing the language names and a seller who holds none: "I don't have bread.", as `have` says it.
        if let Arg::Thing { concept, referent: None, .. } = c.thing {
            if let Some(kind) = kind_for(concept, me, g, tr.organic) {
                if g.living.is_some() && own_things(g, me, kind).is_empty() {
                    return Some((no_have(concept, reg), None, 3 + slow));
                }
            }
        }
        return dk(reg);
    };
```
(`no_have` is at line 1143; `have` at line 899 uses the same condition.) A kind with no word (`kind_for` None) and a bare "How much?" with nothing spoken of keep "I don't know.".

## New tests

File `crates/town/src/speech.rs`, `mod tests`, with `Fix` (host is the inn's seller, holds bread). `fn the_price_of_bread_a_resident_does_not_hold_is_not_unknown()`: choose a resident who holds none: the smith or any resident of another trade. If `Fix` has no helper for another resident, ask the host for a thing the host does not hold (the existing tests use "Do you have wood?"): `"How much is the wood?"` is in `EIGHT` (line 2366), so assert on `EIGHT`'s fourth line's answer is unchanged only if it is grounded; use axe: `ask_host("How much is the axe?")` and assert text `"I don't have axes."` (the plan `no_have(Concept::Axe)`; if the printed text differs use what `have` prints for "Do you have an axe?" in the same fixture, they share `no_have`). And `ask_host("How much is the bread?")` still says "The bread costs 2 coins." (host holds bread; this is the lab's `p-host` result).

Better in the lab, the actual regression test: add to `basic.txt` nothing; the lab run is the check (below).

## What may move

- `golden/town-eight-lines.txt`, `town-pin-run.txt`, `town-pin-said-run.txt`: a "I don't know." that becomes "I don't have X." in a price question is the intended move. Acceptable when the diff shows only that wording change on lines that are price questions to a seller with no stock. Re-record with `UPDATE_GOLDEN=1 cargo test -p town`, review `git diff golden`.
- `the_eight_lines_at_the_inn_get_grounded_answers` line 4 ("How much is the wood?"): the host holds wood in that fixture; if it fails the diff must be exactly that answer text.

## Re-run

`dialogs --suite docs/dialogs/basic.txt --only trade-price` (and `twice-price`, `thread-it`). Before: "I don't know." Expected after: "I don't have bread." Indicator b on `twice-price` will still crack (same answer repeated: F5b).
