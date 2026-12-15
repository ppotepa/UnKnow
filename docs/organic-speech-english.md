# Organic speech: English coverage matrix and review sheet

Status: packet V2 of wave O09 (language), 2026-12-14. Owner of the work: the coverage suite in `crates/lingua/src/english/coverage.rs`. Plan: [organic-speech-implementation.md](organic-speech-implementation.md), section 9.6 in the specification.

This document is generated from the test output of `coverage.rs` and is checked by the tests themselves: `matrix_report` fails when a gap starts to pass or an unmarked cell fails.

## 1. What is tested

Each cell is one line of English and the reading the analyser must give: the act, the content (predicate, polarity, agent, patient, thing, place, quantity, coins, referent, time), the certainty, whether a repair is needed, and whether a bare acceptance takes an offer. Wording of the realizer is never asserted. A cell passes when every field it asserts holds; fields it does not assert are not checked.

Rows are communicative functions. Columns are paraphrases (`p1`..`p5`), a near miss (`n1`), and in the reserved set `r1`..`r3`. The wh-question row uses one paraphrase per question word.

Two sets are kept apart:

- **Development (`dev`)**: 116 cells, the set the analyser may be read against while the work goes on.
- **Reserved (`reserved`)**: 54 cells, different wording for the same functions (about 32 % of all cells). It must not be used to tune the analyser. It is read once, at the end, and reported as it is. The rule is also written at the top of `coverage.rs`.

Expectations were written from the meaning of each line before the first run. The representation used is the one the analyser documents in `crates/lingua/src/english/mod.rs`: the subject of a clause, also of `Be`, is its agent; a sum of money is `coins`; a refusal is `Refuse` with the refused action as content. After the first run, twelve expectations were corrected to that documented representation (for example, "There is bread at the inn." takes bread as the agent, not the thing; "I have twenty-five coins." is money; "I do not know." is the certainty `DontKnow`). No expectation was changed to match a reading that the documented representation does not allow.

A cell the analyser gets wrong is marked GAP in its row below. Its test is `#[ignore = "known gap: ..."]` and the reason is written in the test. The analyser was not changed.

## 2. How to run

From the repository root, in the worker target folder:

```
$env:CARGO_TARGET_DIR = "D:\Temp\os-v2"
cargo test -p lingua                                          # 187 passed, 42 ignored (the gaps)
cargo test -p lingua coverage -- --include-ignored            # every cell, gaps included, fail where expected
cargo test -p lingua coverage::matrix_report -- --nocapture   # the matrix, one MATRIX line per cell
cargo test -p lingua coverage::review_sheet -- --nocapture    # the 50 sentences for the review sheet
```

## 3. Counts

| Set | Cells | Pass | Known gap | Share of cells |
|---|---|---|---|---|
| Development | 116 | 93 | 23 | 68 % of all cells |
| Reserved | 54 | 35 | 19 | 32 % of all cells |
| Total | 170 | 128 | 42 | 100 % |

The reserved set fails at 35 % (19 of 54), the development set at 20 % (23 of 116). Of the 19 reserved gaps, 9 are words outside the lexicon (accept "suits", desire "wish", opinion "opinion", "dislike", hearsay "mill" and "told", warning "careful", "look out", "wet", directions "head", pronoun "sale"). Of the 23 development gaps, 6 are such words. The rest are constructions. The difference is therefore mostly vocabulary, not the phrasing the analyser was shaped on, but it is a real difference and it is reported as found.

## 4. Matrix

`pass` is a cell whose test passes; `GAP` is a cell listed in section 5 with its test ignored.

### Development set

| Function | p1 | p2 | p3 | p4 | p5 | n1 | pass / gap |
|---|---|---|---|---|---|---|---|
| greeting | pass | pass | pass | pass |  | pass | 5 / 0 |
| farewell | pass | pass | pass | GAP |  | GAP | 3 / 2 |
| thanks | pass | pass | pass | GAP |  | GAP | 3 / 2 |
| apology | pass | pass | GAP | pass |  | pass | 4 / 1 |
| stock question | pass | pass | GAP | pass |  | pass | 4 / 1 |
| wh-question | pass | pass | pass | pass | pass | GAP | 5 / 1 |
| request | pass | pass | GAP | pass |  | pass | 4 / 1 |
| offer | pass | GAP | GAP | pass |  | pass | 3 / 2 |
| counter-offer | pass | pass | pass | GAP |  | pass | 4 / 1 |
| refusal | pass | pass | pass | pass |  | pass | 5 / 0 |
| acceptance | GAP | pass | pass | pass |  | GAP | 3 / 2 |
| ambiguous acceptance | pass | pass | pass | pass |  | pass | 5 / 0 |
| negation of desire | pass | pass | pass | pass |  | pass | 5 / 0 |
| statement of fact | pass | pass | pass | pass |  | pass | 5 / 0 |
| opinion | GAP | pass | GAP | GAP |  | GAP | 1 / 4 |
| hearsay | pass | pass | GAP | GAP |  | GAP | 2 / 3 |
| promise | pass | pass | pass | pass |  | pass | 5 / 0 |
| warning | GAP | GAP | pass | pass |  | GAP | 2 / 3 |
| directions | pass | pass | pass | pass |  | pass | 5 / 0 |
| unknown word | pass | pass | pass | pass |  | pass | 5 / 0 |
| unresolved pronoun | pass | pass | pass | pass |  | pass | 5 / 0 |
| follow-up after topic | pass | pass | pass | pass |  | pass | 5 / 0 |
| numbers | pass | pass | pass | pass |  | pass | 5 / 0 |

Total dev: 93 pass, 23 known gap, 116 cells.

### Reserved set

| Function | r1 | r2 | r3 | pass / gap |
|---|---|---|---|---|
| greeting | pass | pass |  | 2 / 0 |
| farewell | pass | pass |  | 2 / 0 |
| thanks | pass | pass |  | 2 / 0 |
| apology | GAP | pass |  | 1 / 1 |
| stock question | pass | pass |  | 2 / 0 |
| wh-question | pass | pass | pass | 3 / 0 |
| request | pass | pass | GAP | 2 / 1 |
| offer | pass | GAP | pass | 2 / 1 |
| counter-offer | GAP | pass |  | 1 / 1 |
| refusal | pass | pass | pass | 3 / 0 |
| acceptance | pass | GAP |  | 1 / 1 |
| ambiguous acceptance | GAP | pass |  | 1 / 1 |
| negation of desire | GAP | pass |  | 1 / 1 |
| statement of fact | pass | pass | pass | 3 / 0 |
| opinion | GAP | GAP | GAP | 0 / 3 |
| hearsay | GAP | GAP |  | 0 / 2 |
| promise | GAP | pass | pass | 2 / 1 |
| warning | GAP | GAP |  | 0 / 2 |
| directions | GAP | pass |  | 1 / 1 |
| unknown word | pass | pass |  | 2 / 0 |
| unresolved pronoun | GAP | pass |  | 1 / 1 |
| follow-up after topic | GAP | GAP |  | 0 / 2 |
| numbers | pass | pass | pass | 3 / 0 |

Total reserved: 35 pass, 19 known gap, 54 cells.

## 5. Known gaps

Each gap is one `#[ignore]` test. The reason is the one written in `coverage.rs`.

| Set | Function | Cell | Line | Known gap |
|---|---|---|---|---|
| dev | farewell | p4 | Farewell, friend. | vocative after a farewell (Farewell, friend.) gives no reading |
| dev | farewell | n1 | Goodbye, where is the river? | a farewell followed by a question gives no reading |
| dev | thanks | p4 | I thank you. | the verb thank is not in the lexicon; I thank you. gives no reading |
| dev | thanks | n1 | Thin bread. | a fragment with an unknown word gives no reading; silence is allowed by T24, but the cell asks for a reading with the unknown span |
| dev | apology | p3 | I apologize for that. | apologize is not in the lexicon (only sorry, pardon, excuse) |
| dev | stock question | p3 | Have you got bread? | have got (got is read as take) gives no reading |
| dev | wh-question | n1 | I know where the river is. | an embedded wh-clause (know where ...) gives no reading |
| dev | request | p3 | I need two measures of wheat. | I need X reads as a statement of need (Assert); the packet lists it as a request form, so the owner must decide which |
| dev | offer | p2 | I will sell you two loaves for six coins. | will sell reads as a promise (Promise), not as an offer |
| dev | offer | p3 | Do you want some bread? | a yes/no question about wanting reads as a stock question (AskIf), not as an offer |
| dev | counter-offer | p4 | Make it three coins. | make it three coins reads as a request, the unresolved it is not taken from the topic, and it is not a counter-offer |
| dev | acceptance | p1 | Yes, I will buy it. | I will buy it after yes reads as a promise, not as an acceptance |
| dev | acceptance | n1 | Yes? | a bare Yes? is read as an acceptance, not as a query |
| dev | opinion | p1 | I think the bread is good. | predicate adjectives (is good) give no reading |
| dev | opinion | p3 | I like the bread. | no concept for like; I like the bread. gives no reading |
| dev | opinion | p4 | I hate the rain. | no concept for hate and no word rain; gives no reading |
| dev | opinion | n1 | Do you think there is bread? | a question about thinking (Do you think ...?) gives no reading |
| dev | hearsay | p3 | The baker said the bread is ready. | reported speech with said gives no reading |
| dev | hearsay | p4 | They said there is bread. | reported speech with said gives no reading |
| dev | hearsay | n1 | I know the bread is at the inn. | I know plus a clause gives no reading, so the sure certainty is not reached |
| dev | warning | p1 | Be careful, the bridge is broken. | careful and broken are not in the lexicon and there is no warning act; no reading |
| dev | warning | p2 | Watch out for the river. | watch out is not in the lexicon and there is no warning act; no reading |
| dev | warning | n1 | The bridge is fine. | the predicate adjective fine gives no reading |
| reserved | apology | r1 | I'm sorry about that. | about that after sorry gives no reading |
| reserved | request | r3 | I'd like two loaves, please. | I'd like is not supported; no reading |
| reserved | offer | r2 | I'll sell you the bread for four coins. | I'll sell reads as a promise (Promise), as with I will sell |
| reserved | counter-offer | r1 | Would you take three coins for it? | would you take reads as a request, not as a counter-offer |
| reserved | acceptance | r2 | That suits me. | suits is not in the lexicon; no reading |
| reserved | ambiguous acceptance | r1 | Yes, the bread. | a bare yes with a noun drops the noun; the reading is an acceptance with no content and a which-offer repair |
| reserved | negation of desire | r1 | I have no wish for bread. | wish is not in the lexicon; read as have with the bread unknown |
| reserved | opinion | r1 | I believe the inn is good. | predicate adjective good gives no reading |
| reserved | opinion | r2 | In my opinion, bread is best. | opinion is not in the lexicon; no reading |
| reserved | opinion | r3 | I dislike the wind. | dislike and wind are not in the lexicon; no reading |
| reserved | hearsay | r1 | Someone told me the mill has flour. | told plus a clause and mill (not in the lexicon) give no reading |
| reserved | hearsay | r2 | The trader said he has no wheat. | reported speech with said gives no reading |
| reserved | promise | r1 | I'm going to bring bread. | going to reads as an assertion with time Later, not as a promise |
| reserved | warning | r1 | Look out, the road is wet. | look out, wet and road-warning words are not in the lexicon; no reading |
| reserved | warning | r2 | Careful with the fire. | careful is not in the lexicon; no reading |
| reserved | directions | r1 | Head for the forest. | head is not in the lexicon; no reading |
| reserved | unresolved pronoun | r1 | Is that for sale? | sale is unknown and takes the subject slot, so that is not left unresolved |
| reserved | follow-up after topic | r1 | And how much would it cost? | would plus cost gives no reading |
| reserved | follow-up after topic | r2 | Is it ready? | predicate adjective ready gives no reading |

### The worst gaps

1. **Offers and promises with "will" and "going to".** "I will sell you two loaves for six coins." reads as a Promise, not an Offer; so does "I'll sell you the bread for four coins." and "Yes, I will buy it." reads as a promise, not as an acceptance. "I'm going to bring bread." reads as an assertion with time `Later`. This matters for the trade slice: the trade lines that work use "can" ("I can sell you two for six coins."), and a seller who says "will" would be heard as promising.
2. **Predicate adjectives.** "I think the bread is good.", "The bridge is fine.", "Is it ready?" give no reading. Opinions and most ordinary statements about quality are lost.
3. **Reported speech.** "The baker said ...", "They said ...", "The trader said he has no wheat.", "Someone told me ..." give no reading. Only "I heard ..." reads as hearsay (certainty `Heard`), so a report by a third person is not understood.
4. **Warnings.** There is no warning act in `Act`, and no concept for danger. Warning lines give no reading or are read as plain statements. "Do not go on the ice." is read correctly as a request not to go.
5. **Requests and counter-offers that read as other acts.** "I need two measures of wheat." is a statement of need (Assert). "Do you want some bread?" is a stock question (AskIf). "Make it three coins." and "Would you take three coins for it?" are requests, and "Make it" does not take the topic for "it".
6. **Vocabulary gaps.** The lexicon has no `apologize`, `thank` as a verb, `like`, `hate`, `dislike`, `opinion`, `wish`, `watch out`, `careful`, `head`, `suits`, `sale`.
7. **Bare yes with a noun.** "Yes, the bread." drops the noun and asks which offer, rather than accepting bread. "Yes?" is read as an acceptance.

### Decisions for the owner

- "I need X": a request (as the packet lists it) or a statement of need (as the analyser reads it)? The matrix currently asks for a request.
- "Do you want X?": an offer or a question about wanting? The matrix currently asks for an offer.
- Unknown words: T24 allows silence as well as repair. Several gap cells require a reading with the unknown span; they can be relaxed to "no invented reading" if silence is the intended behaviour.
- Warnings: a new act, or a statement with a danger concept?

## 6. Review sheet

Fifty sentences from the realizer (`Engine::realize`), printed by `coverage::review_sheet`. Forty-eight are the twelve plans in four registers (plain, warm, curt, polite); two are greetings and farewells at a time of day. All fifty realize with an empty `lost` list. A reviewer grades each sentence 1 (unnatural, wrong for the speaker) to 5 (natural, as a villager would say it). The grades are not recorded here yet.

Observations for the reviewer, not tested: "flour" is realized as "wheat" (the lexicon makes flour an alias of wheat); the curt and plain wording of the offer and of the promise are identical; the warm and polite forms change the words, as intended.

| No. | Function | Register | Time | Sentence | Grade 1-5 |
|---|---|---|---|---|---|
| 1 | greeting | Plain | - | Hello. | |
| 2 | greeting | Warm | - | Hello! | |
| 3 | greeting | Curt | - | Hi. | |
| 4 | greeting | Polite | - | Good day. | |
| 5 | farewell | Plain | - | Goodbye. | |
| 6 | farewell | Warm | - | Goodbye! | |
| 7 | farewell | Curt | - | Bye. | |
| 8 | farewell | Polite | - | Farewell. | |
| 9 | thanks | Plain | - | Thank you. | |
| 10 | thanks | Warm | - | Thank you so much! | |
| 11 | thanks | Curt | - | Thanks. | |
| 12 | thanks | Polite | - | Thank you very much. | |
| 13 | stock question | Plain | - | Do you have wheat? | |
| 14 | stock question | Warm | - | Say, do you have wheat? | |
| 15 | stock question | Curt | - | Do you have wheat? | |
| 16 | stock question | Polite | - | Excuse me, do you have wheat? | |
| 17 | how much | Plain | - | How much does bread cost? | |
| 18 | how much | Warm | - | Say, how much does bread cost? | |
| 19 | how much | Curt | - | How much does bread cost? | |
| 20 | how much | Polite | - | Excuse me, how much does bread cost? | |
| 21 | request | Plain | - | Can you give me bread? | |
| 22 | request | Warm | - | Would you give me bread? | |
| 23 | request | Curt | - | Give me bread. | |
| 24 | request | Polite | - | Could you give me bread, please? | |
| 25 | offer | Plain | - | I can sell you two loaves for 6 coins. | |
| 26 | offer | Warm | - | Well, I can sell you two loaves for 6 coins. | |
| 27 | offer | Curt | - | I can sell you two loaves for 6 coins. | |
| 28 | offer | Polite | - | Shall I sell you two loaves for 6 coins? | |
| 29 | counter-offer | Plain | - | Why don't we pay 4 coins for bread? | |
| 30 | counter-offer | Warm | - | Let's pay 4 coins for bread. | |
| 31 | counter-offer | Curt | - | Let's pay 4 coins for bread. | |
| 32 | counter-offer | Polite | - | Shall we pay 4 coins for bread? | |
| 33 | refusal | Plain | - | I won't lend bread. | |
| 34 | refusal | Warm | - | I won't lend bread. | |
| 35 | refusal | Curt | - | I will not lend bread. | |
| 36 | refusal | Polite | - | I won't lend bread. | |
| 37 | acceptance | Plain | - | Yes. | |
| 38 | acceptance | Warm | - | Yes, gladly. | |
| 39 | acceptance | Curt | - | Ok. | |
| 40 | acceptance | Polite | - | Yes of course. | |
| 41 | statement, negated | Plain | - | I don't have wheat. | |
| 42 | statement, negated | Warm | - | Well, I don't have wheat. | |
| 43 | statement, negated | Curt | - | I do not have wheat. | |
| 44 | statement, negated | Polite | - | Just so you know, I don't have wheat. | |
| 45 | promise | Plain | - | I will bring you bread. | |
| 46 | promise | Warm | - | Well, I will bring you bread. | |
| 47 | promise | Curt | - | I will bring you bread. | |
| 48 | promise | Polite | - | I promise to bring you bread. | |
| 49 | greeting | Warm | morning | Good morning! | |
| 50 | farewell | Warm | night | Good night! | |

## 7. Limits

- Only the reading is asserted. The wording of the realizer is shown in the sheet and graded by a person, not tested.
- The matrix is small and written by hand: 170 cells, not an exhaustive grammar. A pass says that the listed lines are read as expected, not that the engine understands English in general.
- The matrix was run on the working tree while other workers had uncommitted changes in `analyze.rs`, `lexicon.rs` and `realize.rs`. The results describe that tree.
- Checked: `cargo test -p lingua` (187 passed, 42 ignored) and the coverage report. Not checked: the workspace, the probe, the headless driver.

## 8. Update after packet V1 (2026-12-14)

The gaps of sections 4 and 5 were closed in part. Development set: 101 pass, 15 known gap (was 93 / 23). The reserved set was run once after the work: 38 pass, 16 known gap (was 35 / 19); it was not edited, except that three gap markers of cells that started to pass were removed so that `matrix_report` stays true. The development gaps now closed: "I will sell you ..." is an offer, "Yes, I will buy it." an acceptance, predicate adjectives (`Content::quality`), reported speech (`Content::source`, certainty `Heard`), warnings (`Act::Warn`), "I need X" read as a statement of need (the owner's open question is decided: `Assert` with `Need`).

Review of the twelve expectations corrected after the first run: two had been loosened to fit the analyser and were restored. `warn_p2` accepted any act with an unknown span (the span existed only because "watch out" was not a word); it now asks for `Warn` over the river. `warn_p3` required an unknown span for "dangerous"; it now asks for the quality `Dangerous` with nothing unknown. `warn_n1` read the subject as `thing`, against the documented representation (the subject of `Be` is the agent); fixed. `follow_p3` ("I'll take it." after a topic) had its act dropped; it is restored to `Accept` and is a known gap (the analyser reads a promise). The others follow the documented representation.
