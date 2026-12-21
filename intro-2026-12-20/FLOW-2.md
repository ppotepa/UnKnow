# Flow 2: lines about oneself, after the first fix wave (2026-12-20)

## Start state
- Base: `main` after the push of the measurement fixes. `cargo test --workspace` is green.
- Measured on 300 lines (`F:\Build\uknown-lingua\tmp\intro300-after`; the breakdown is in `final\after_breakdown.txt`).
  Profile `full`, after "Hello":

  | Result | Baseline | Now | Target |
  |---|---|---|---|
  | content | 54 | 133 | — |
  | bare "I see." | 72 | 64 | under 15 |
  | clarify | 99 | 79 | under 30 |
  | silence | 75 | 24 | under 15 |

  Cold, silence went from 170 to 5.

## Graph

```mermaid
flowchart TD
  S[main, tests green] --> K1 & K3 & K4 & K5
  S --> K2
  K1[K1 reading of facts - town/player_facts.rs] --> L
  K2[K2 reactions to facts - town/answers/visitor.rs] --> L
  K3[K3 lines that are not read - lingua analyze + constructions] --> L
  K4[K4 words a villager does not know - world packs + vocabulary] --> L
  K5[K5 far guesses for known words - lingua worldread + graph trouble] --> L
  L[Lead: review the diffs, cargo test --workspace, UPDATE_GOLDEN=1, re-measure 300, LOG, commit, push]
```

The five cards are independent; each owns its own files. K2 works against the contract below, the kinds and fields of `player_facts::Said`. It does not wait for K1: its tests build `Said` values by hand.

**Contract (fixed; changes only through the lead).** These rules are already in force:
- `Kind::Origin`: the place name goes in `text`.
- `Kind::State`: the word goes in `text`.
- `Kind::Purpose`: the aim goes in `concept`, or a name goes in `text`.
- `Kind::Plan`: the verb goes in `pred`.
- `Kind::Kin` and `Kind::Friend`: the concept or the name goes in `concept` or `text`.
- `Kind::Age`: the digits go in `text`.
- `Kind::Skill`: the verb goes in `pred`.
- `Kind::Trade`: the trade goes in `concept`.
- `Kind::Like`: new, `pred` = Like, the thing in `concept`, `neg` in `text` = "not". Add `Like` at the end of `Kind`; K1 adds the enum variant, and K2 may match it. If K1 has not landed yet, K2 writes `Kind::Like` and the lead resolves it at merge.

## Rules for every worker
- Edit only the files in your card. No git command that changes anything. Others edit other files at the same time.
- Build directory: `CARGO_TARGET_DIR=F:\Build\uknown-lingua\k<N>`, `TEMP=TMP=F:\Build\uknown-lingua\tmp\k<N>`, `CARGO_BUILD_JOBS=2`. Run only your crate's tests.
- If the build fails in a file that is not yours, wait 60 s and retry, at most 5 times.
- Use CodeGraph first (`codegraph_explore`, projectPath `E:\Git\uknown-lingua`) and `rtk proxy` for shell commands.
- Do not record goldens. Do not weaken tests. Name every expectation you change.
- To check a line in the game: build `cargo build --release -p app-headless`, then run `uknown-headless --seed 1 --days 1 --profile full --script FILE`. The script lines are `08:00 goto inn`, `08:05 say Hello.`, `08:08 say <line>`.
- Report in at most 150 words: files, what each line gives now, tests and their totals, deviations.

## Cards

**K1 — reading the facts** (`crates/town/src/player_facts.rs`)
Make `read` give a fact for each of the lines below. Some lines need a reading from lingua: print the reading first, as `Engine.analyze(..)` gives it. If the reading is missing or wrong, put the line in your report and leave it to K3.
- Origin: "I'm from Varn.", "I am from the north.", "I come from the south.", "I'm from the coast.", "I am from Ostrel.", "I'm from the next town.", "My family is from Varn.", "I came here from the north with my cart.", "I grew up by the river.", "I lived in the forest." The place goes in `text`; a compass word or a noun counts as a place.
- Arrival: "I came over the mountains.", "I've come a long way.", "I came by the road.", "I came from the east road."
- Purpose: "I'm looking for a room.", "I'm looking for my brother.", "I want to settle here.", "I want to live here.". Plan: "I'm on my way to Varn.".
- Trade from work: "I work as a miller.", "I make tools.", "I build houses.", "I grow wheat.", "I work with wood.", "I work at the mill.". Map each to its trade through the worldgraph `TRADES` table where one fits.
- State: "I'm fine.", "I am well, thank you.", "I'm not well.", "I'm sad.", "I am angry.", "I'm busy.", "I am ready.", "I am old.", "I'm young.", "I'm happy to be here.".
- Kin and likes: "My brother lives here.", "I live with my family.", "I am Mira's brother.", "I don't like fish." (Like with "not"), "I'm twenty." (Age).
Add the rows to the test `the_reader_reads_the_new_kinds`, or to a new test beside it. Run: `cargo test -p town --lib player_facts`.

**K2 — reactions** (`crates/town/src/answers/visitor.rs`, `visitor_tests.rs`)
Give each kind below one short reaction. Use only words and builders that the tests show to realise correctly; check each wording with a test that compares the whole string.
- State fine or well: "Good." (Exclaim with Quality::Good, as `reply/reaction.rs` `acknowledge` does). Not well, sad or angry: sympathy (Quality::Bad). Busy: "Then I will not keep you." or the nearest the composer can say. Old or young: no reaction (None).
- Purpose room: the inn and "You can sleep at …". Purpose with a person: "I don't know where he is." or the person's place, if a resident of that name exists. Purpose settle or live: "There is work at …" from the work board, if any.
- Plan "on my way to X": a farewell wish, or the road. Use whatever exists; otherwise None.
- Like and not like: "I like bread too." only if the composer can say it; otherwise None.
- Trade from work: the existing trade reaction is used. Verify it fires when `concept` holds one of the trades K1 will map.
Run: `cargo test -p town --lib answers::visitor`.

**K3 — lines that are not read** (`crates/lingua/src/english/analyze/sentences.rs`, `analyze/questions.rs`, `constructions/joined.rs` and their tests)
Each of these lines gets "What?" or "Sorry?" in the game. First check whether `Engine.analyze` reads it.
- "Everyone calls me Mira." passes the lingua test, but the game answers "What?". Find the difference: lowercasing, the `read_line` path, or the context of the listener in `crates/lingua/src/english/read/reading.rs`. The same applies to "This is Kael speaking.", "Let me introduce myself: I'm Mira.", "Allow me to introduce myself. I am Mira.", "I should introduce myself. My name is Kael." and "I'm Kael, and you?".
- To read: "I can pay.", "I can work.", "I can build.", "I can read.", "I can't pay now.", "I am thirty years old.", "I got here yesterday.", "I feel sick.", "I feel better now.", "My village is two days away.", "I left my home last month.", "I'm very tired after the road.", "I'm only passing through.".
- Joined lines: "I am Anna, I come from Varn and I bake bread.", "Good morning, my name is Oren and I come from the north.", "Hi, I'm Kael. I just arrived.", "My name is Pawel, I am a trader.", "I'm Anna and I'm a baker.".
Do not change a reading that a golden pins without naming it. Run: `cargo test -p lingua --lib`; the known golden `examples.tsv` may move, and you list its moved rows.

**K4 — words a villager does not know** (`world/packs/core/**`; the vocabulary tables of the town: find where a resident's known words come from, e.g. `native-vocab` or `idiolect`, and edit only data or tables, not logic)
These answers name a word as unknown: hunter, fisherman, shepherd, surname, thirsty, mother, sister, married, alone, worried, scared, strong, bored.
- First find out why, for each word: no word in the world files, or a word the resident's vocabulary lacks. fisherman, surname and scared were added today.
- For a missing word, add the word, its concept and its meaning, following the rules of the world files. The build rejects a meaning that uses its own word.
- For a vocabulary gap, add the everyday words to the common vocabulary.
- Run `cargo test -p worldgraph`. The counts in `tests/golden.rs` and `tests/packs.rs` may move: change only the numbers and name them. Leave `describe.tsv`/`roundtrip.tsv` to the lead.

**K5 — far guesses for known words** (`crates/lingua/src/english/worldread.rs`, `crates/lingua/src/english/graph/mod.rs`, only the `trouble` path and its tests)
In these lines every word is known, yet the game offers a far guess:
- "I trade in salt." → "Do you mean ham?"
- "I came to find work." → "a ladder?"
- "I plan to stay." → "a map?"
- "I came to see the market." → "a tunic?"
- "I come from far away." → "pepper or a letter?"
- "I love this town." → "a brooch or a butterfly?"
- "Mira sent me." → "a letter?"
- "I'm the one who called." → "a horn or a raven?"
- "I bake bread." → "bread or flour?"
- "I catch fish." → "a trout or a perch?"
- "I know how to bake." → "a secret?"
Find where `judge()` or `trouble()` turns a whole reading of known words into a guess question, and stop that when the line reads whole with no unknown word. Keep the guess for a line that holds an unknown word (test: "I trade in zorbel." still offers a guess or asks). Un-ignore `a_tied_guess_is_not_offered` in `crates/town/src/speech/tests/opening.rs` and make it pass. That one test is allowed outside your files. Run: `cargo test -p lingua --lib worldread graph` and `cargo test -p town --lib opening`.

## Lead after the cards
Review each diff, then run `cargo test --workspace`. Re-record with `UPDATE_GOLDEN=1` and `cargo run --release -p lingua-bench`, and re-run the 300 lines with `count.py` against the targets. Then LOG.md, the commit and the push.
