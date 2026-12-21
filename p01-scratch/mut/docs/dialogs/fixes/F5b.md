# F5b: the same answer three times (repeat guard)

Size: medium. Needs care, not a bigger model, if the design below is followed exactly. Smaller model: Haiku can do it from this text; review the golden diff. Conflicts: `crates/town/src/speech.rs` (with F1, F6); touches the golden pins. Run last among the code items.

## Symptom and lab cases

`twice-price` turns 2 and 3 ("I don't know." three times, same question), `twice-where` ("The inn is The Ember Plow." twice), `memory-day-greeting` ("Hello." twice, the second after a day: acceptable), `greet-twice`/`greet-introduce` ("Hello." / "Hello, Ada." to a different line), `thread-it` ("I don't know." twice to different questions), `trade-buy` ("I don't have bread." twice), `long-mixed`. Indicator b: 11 cracked of 109.

Which repeats are faults: the same text to the SAME question asked again in the same talk should be said as a person says it: "As I said, ..." or a short line. A repeat to a DIFFERENT line ("I don't know." for two different questions) is not a fault of wording; leave it (the F5a/F1 fixes remove most of them). So this item guards only the same-question case.

## Where the memory lives

`speech.rs`: `struct Conv` (line 296) is the conversation; it already holds `pardoned: Vec<PersonId>` (line 312) and `haggled: u8` for the same kind of guard ("Pardon?" once, "too much" a few times), set in `speak` at lines 1721 to 1745. The recent answers live there too:

1. Add to `Conv` a field `told: Vec<(PersonId, u64, String)>` (who answered, the reading's key, the text said), capped at 4, with the constructor at line 1437 (`Conv { ... }`) getting `told: Vec::new()`. The key of the line asked: `repertoire::word_key(&p.line)` is used at line 1699; `p.line` is the player's text. Use `lingua::english::reference` no; the plain lowercase words joined: `p.line.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")` with punctuation stripped (`trim_matches(|c: char| !c.is_alphanumeric())` per word).
2. In `speak`, after `text` is made and before the name logic (the line `// A name the player gave is used when ...`, about line 1818), insert:

```rust
let key = ask_key(&p.line);
if self.mode == SpeechMode::Organic && parts.len() == 1 && !matches!(parts[0].utt.act, Act::Greet | Act::Farewell | Act::Clarify) {
    let conv = &mut self.convs[ci];
    if conv.told.iter().any(|(w, k, t)| *w == p.me && *k == key && *t == text) {
        text = format!("As I said, {}", lower_first(&text));
    }
    conv.told.retain(|(w, k, _)| !(*w == p.me && *k == key));
    conv.told.push((p.me, key, text.clone()));
    if conv.told.len() > 4 { conv.told.remove(0); }
}
```
with `fn ask_key(line: &str) -> u64` (hash the normalised words with `kernel::Hash64`) and `fn lower_first(s: &str) -> String` (first char lowercased unless the second char is also upper-case). "As I said, I don't know." and "As I said, the bread costs 2 coins." are the results. A repeat that already starts with "As I said," is not wrapped again (check `text.starts_with("As I said")` by comparing the stored `t` which then already holds the prefix: store the bare text before wrapping, compare the bare text).
3. `said_record` (`keep_said`, line 1818 area): the row keeps `text_print(&text)` of the final text; no change.

Greetings, farewells and clarifications are excluded: "Hello." to "Hello again." is a different line, and "Pardon?" has its own guard.

## New tests

`speech.rs` `mod tests` with `Fix`: `fn the_same_question_twice_is_answered_as_said_before()`:

```rust
let mut f = Fix::new();
let (_, s) = f.ask_host("How much is the bread?");
let first = only(s).utter.text;                    // "The bread costs 2 coins."
let (_, s) = f.ask_host("How much is the bread?");
let second = only(s).utter.text;
assert_eq!(first, "The bread costs 2 coins.");
assert_eq!(second, "As I said, the bread costs 2 coins.");
let (_, s) = f.ask_host("Do you have bread?");     // another line: no prefix
assert!(!only(s).utter.text.starts_with("As I said"));
```
(use the price the fixture really gives: print `first` and write the same figure; the lab says 2 coins for the host on seed 1, `Fix::new()` is seed 7 and may differ).

## What may move

All of `golden/town-pin-run.txt`, `town-pin-scenes.txt`, `town-pin-said-run.txt`, `town-eight-lines.txt`, `town-minds.txt` hold lines said to the player twice. Acceptable moves: ONLY lines that were identical to the previous line of the same speaker to the same question now start with "As I said, ". Any other change (a different resident silent, a different count, a changed hash that is not explained by those lines) means the guard fired where it should not: stop. The state hash (`Chat::hash_into`, line 2065) must not read `told`; keep `told` out of the hash like `pardoned`, so only the text moves.

## Re-run

`dialogs --suite docs/dialogs/basic.txt --only twice-price` (and `twice-where`). Before: b CRACK on turns 2 and 3. After: "As I said, ..." and indicator b ok (the judge compares answer texts: different text, no crack).

Note for the judge: indicator b compares exact text (`judge.rs` line ~165); an "As I said, " prefix makes the texts differ, which is the intended meaning of "not a repeat".
