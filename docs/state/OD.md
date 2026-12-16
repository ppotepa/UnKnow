# OD: the speaker's language (`native-vocab`, `idiolect`)

State of the branch. Both switches are off in `dev`; `full` has them on.

**native-vocab.** `town/src/speech.rs` `start_vocab()` (called from `vocab_of()`): with `Organic.native_vocab` a resident's `knows` and `says` are every concept (`Concept::ALL`), so `lang()` needs no edit. Off: unchanged (`rare()`, `trade_words()` and the learner's limits stay). Test: `a_native_resident_knows_every_concept_and_the_old_one_lacks_the_rare_words`.

**idiolect.** `town/src/idiolect.rs`: `profile(seed, who, person)` is a stable `Idiom` (opener, yes, no, thanks, farewell, hedge) from the seed, trade, age, sociability and warmth (talk: terse / plain / talkative) and patience and risk (hedge); `in_mood` drops fillers and courtesies while a mood is short or sharp (`reply::Mood::manner`). `Chat.idioms` keeps the profile last seen (filled in `vocab_of`, read in `vary`, hashed only while the switch is on). The composer side: `lingua/src/english/constructions/voice.rs` (`Idiom`, `Setting.idiom`; bare acts Thank, Farewell, Accept, Refuse in Plain, Warm and Polite), `simple.rs` (`hedge_register`: "I believe"), `realize.rs` (`Variation.idiom`, `with_opener`: "Well, the inn is ...", "Er, I have ..."). The old realizer ignores the idiom. Every wording is read back: `composer_tests.rs` `idiom_wordings_of_*`. Wordings are only those the reader reads ("aye", "cheers", "much obliged", "ah", "let me see", "I'd rather not" are not read, so they are not used; the reader is `analyze.rs`, not mine).

## Measure 1: gap corpus, `dev-talk` against `dev-talk+native-vocab` (646 lines, seed 1)
The classes of `docs/measures/gaps.md`, by a script from the transcript (U: the reader names an unknown or class-only word, or "What is a X?"; R: no reading; M: a reading and a fall-through reply; G: the rest, so C is inside G and the count of G is lenient).

| run | G (with C) | M | U | R |
|---|---|---|---|---|
| dev-talk | 191 | 169 | 167 | 119 |
| dev-talk+native-vocab | 195 | 177 | 152 | 122 |

The 15 lines freed from U (smith, make, open, evening, ...) are now read; 4 are answered, 8 fall to M ("I don't know."), 3 to R. What is left in U are words the language has no concept for (father, church, doctor, age, cheese, smithy ...): a lexicon matter, not a vocabulary one.

## Measure 2: `docs/dialogs/organic-od.txt` (five lines to six residents; a host and a smith asked on two days), `dev-talk` against `dev-talk+idiolect`
Distinct wordings of a line across the six residents: bread 1 (the stock differs: 2) to 3; hungry 1 to 3; "Can you sell me some bread?" 1 to 2; "Where is the inn?" 1 to 3; "Goodbye." 1 to 3 (Take care, Goodbye, Farewell). The host says "Er, ..." and the keeper "Well, ..." each time; the smith, farmer, carpenter and warden (terse or plain) say no filler. On two days the host kept "Er," and the same farewell; the smith kept the same lines (the same resident words the same message the same way; only a short mood changes it). Variety is modest: most replies of the lab are "I don't know." or a bare refusal, which have no domain yet.

## Left for `reply.rs` (not edited)
1. "Where is the smith?" (word known, no smith in town) is answered "I don't know." by `answers::place::reply`; it should be the thing: "I don't know of a smith here." (a `dont_know` with the kind named; needs a construction in lingua too).
2. "Do you sell cheese?" / "Do you have cheese?": cheese is a class word with no concept, so `respond_inner`'s `!clear` branch (about line 703, `return Some((plan(Act::Clarify, ...)))`) asks "What is a cheese?". For an `AskIf` or `Request` about having or selling with `heard.class_only` non-empty, answer "I don't have cheese." through the `have()` arm with the class word as the thing; the repair question stays for other acts.
3. "I am a smith." to a non-smith now gets "I see." (Trade fact kept). Nothing to add.
4. `Act::Thank`/`Act::Farewell` replies pass through the idiom already; the `welcome()` and `forgive()` plans ("You are welcome") have no idiom domain.

## Pins
`golden/profile-full.txt` moves (`full` has both switches on); see the handback. No other pin moved.
