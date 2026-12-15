# Reader gaps

Audit R4, 2026-12-15, on branch `worktree-agent-a43f917efa54aae65` from `608ebcd`. It chooses the next reader packets. No code was changed; no golden file was changed.

Sources: the bench `docs/bench/read-corpus.txt` (120 lines), `golden/town-pin-heard.txt` (the baseline section, 120 lines) and `golden/town-pin-said-corpus.txt` (120 lines). The three share ids 000 to 119 and the same text.

## Scope and method

- A corpus line is a gap when it is unread in the bench; or its heard reading is "no reading" or has unknown words; or the villagers' answer in the said pin is a Clarify. 92 of 120 lines are gaps: 61 not read, 18 read with unknown words and answered Clarify, 13 read and answered Clarify.
- The 28 other lines have a reading with no unknown word and no Clarify. Some of them are answered wrongly (for example, "How much would you pay me for a day's work?" gets "I don't know."). The criteria do not count wrong answers, so the table understates the gaps.
- The exact unknown words are the reader's own unknown spans for the 120 lines, run with `LanguageContext::everything()` (the bench's context) in a scratch build outside the repository. They agree with the heard pin's unknown counts on every line that has a reading.
- Each cause was traced in `crates/lingua/src/english` (except `b2c1_reserved.rs`, not opened), in `crates/lingua/src/concepts.rs` and in `docs/mcl-legend.tsv`.
- Cause kinds: `word` (an exact unknown word, and the table it is or is not in), `gate` (a concept the reader knows but the listener does not), `concept` (no MCL concept for the word or the question), `construction` (a clause or formula the reader does not read), `answer` (the reading is clean and the reply is Clarify), `reference` (a pronoun or "that" pointing at the last line).
- Packet: the one that must land first for the line to be read and answered. Other packets it needs follow after a semicolon.
- "5L3b MCL concepts" is the name used for concept gaps. The masterplan has no row 5L3b; its concept row is 3L5.
- Not tabled: the heard pin's 344-line section (ids 000 to 343) goes past the bench corpus. Ids 120 to 343 hold 224 lines, of which 146 fail the heard criteria (111 with no reading); the 41-line probe section has 21 failing lines (17 with no reading). The said pin does not answer them, so they need their own audit.

## Table

| id | line | what fails | cause | packet |
|---|---|---|---|---|
| 002 | Nice to meet you. | read but answered Clarify | answer: "Nice to meet you." reads cleanly as Greet with Meet, yet the villager replies Clarify; the path is not traced | none yet |
| 003 | How's it going? | read but answered Clarify | reference: "it" is lost in "How's it going?"; the answer to how one is doing is missing | 5L5 |
| 004 | Lovely weather today, isn't it? | not read | gate: `weather` is in the lexicon (`lexicon.rs`) but its concept is in `Concept::MORE`, which `everything()` does not know; tag question "isn't it" unsupported | none yet; 5L4 |
| 005 | It's been a long day. | not read | construction: perfect "It's been a long day" unsupported; `long` known only by class | 5L4 |
| 006 | I hope I'm not bothering you. | not read | gate: `hope` (`Concept::Hope` is in `MORE`); concept: `bothering` has no entry and no concept | none yet; 5L3b |
| 007 | Sorry to interrupt, do you have a minute? | read with unknown words, answered Clarify | concept: `interrupt` and `minute` have no MCL concept (`minute` sits in the quality class Small, `general.rs` 2042) | 5L3b |
| 008 | That's good to hear. | read with unknown words, answered Clarify | word: `hear` is in `entry.rs` only, which the reader does not look up | 3L vocabulary |
| 009 | You look busy. | read but answered Clarify | answer: "You look busy." reads cleanly as an assertion, yet the villager replies Clarify; the path is not traced | none yet |
| 010 | Thank you, that's very kind of you. | read but answered Clarify | construction: "that's very kind of you" unsupported (heard: unsupported); the thanks is read bare | 5L4 |
| 014 | I'm new here, I arrived this morning. | not read | word: `arrived` is in no table (Come is the nearest concept); "this morning" unsupported | 3L vocabulary; 5L4 |
| 015 | Where are you from? | not read | concept: origin ("Where are you from?") has no role and no concept (5L3 notes) | 5L3b |
| 016 | What do you do for a living? | not read | construction: "for a living" unsupported; the trade answer exists | 5L4 (fixed 5L4: read now) |
| 017 | How long have you lived in this town? | not read | concept: duration ("How long have you lived here") has no role; `long` known only by class | 5L3b |
| 018 | Do you have a family? | read with unknown words, answered Clarify | concept: `family` has no MCL concept (`entry.rs` 623 concept None; no Family in `concepts.rs`) | 5L3b |
| 019 | I come from a village in the north. | read with unknown words, answered Clarify | concept: `north` has no compass concept (`entry.rs` 733 concept None) | 5L3b |
| 020 | I used to be a carpenter before I came here. | not read | construction: "used to be" and the clause with "before" unsupported; `used`, `before` in no table | 5L4 |
| 021 | Do you remember my name? | read, answered "I don't know." (5L3d: `Remember` is understood now; the name asked of is not read as a thing, `lost [role]`) | answer: the answer needs the player's memory | 4S7 |
| 022 | Who is the man in red? | read with unknown words, answered Clarify | word: `red` is in `entry.rs` only | 3L vocabulary |
| 025 | What is this place called? | read with unknown words, answered Clarify | construction: "is called" (a name given) unsupported; `called` in no table | 5L4 | | fixed by 5L3c, 2026-12-15: "called" is the `Name` of the place (the thing asked, the place its owner); "The place is <name>."
| 026 | Where can I find the smith? | read but answered Clarify | construction: "find" with a person ("the smith") gets no Thing role (heard: missing Thing) | 5L4 |
| 027 | How do I get to the well? | not read | concept: route question "How do I get to" and direction: no compass or distance concept (4S2 notes) | 5L3b |
| 028 | Is there a shop nearby? | read with unknown words, answered Clarify | concept: `nearby` (`entry.rs` 997, concept None): no distance concept | 5L3b | | fixed by 5L3c, 2026-12-15: "nearby" is the quality `Near`; "Is there a shop nearby?" -> "The shop is a short walk." (near up to 10 tiles of the asker)
| 030 | Could you tell me where the nearest farm is? | not read | concept: `nearest` is in no table; distance concept missing | 5L3b |
| 031 | Who runs this inn? | not read | word: `runs` (run a place): no entry for `run`; `Keeper` is the nearest concept, in `MORE` | 3L vocabulary |
| 033 | What is there to do around here? | not read | construction: "there to do around here" unsupported; the answer on what there is to do is 4S6 | 5L4; 4S6 |
| 034 | Is the forest far from here? | not read | word: `far` is in `entry.rs` (concept 224) only; "from here" unsupported; no distance concept | 3L vocabulary; 5L3b |
| 035 | Which way is the river? | read but answered Clarify | concept: "Which way is the river?" reads as where; no direction concept to answer with | 5L3b |
| 040 | I'd like to buy two loaves, please. | not read | construction: "I'd like to buy ..., please" (want, polite request) unsupported | 5L4 (fixed 5L4: read now) |
| 041 | What else do you sell? | not read | construction: "What else do you sell?" ("else" in a question) unsupported | 5L4 |
| 042 | I only have ten coins on me. | not read | construction: "only have ... on me" unsupported | 5L4 (fixed 5L4: read now) |
| 043 | Can I pay you tomorrow? | read but answered Clarify | answer: "Can I pay you tomorrow?" is read as a request with the thing missing; no answer on credit | none yet |
| 044 | I have some hides, would you buy them? | not read | gate: `hides` (`Concept::Hide` is in `MORE`); "would you buy them" unsupported | none yet; 5L4 |
| 045 | How much would you give me for a hide? | read clean (5L3d), answered "I don't know." | answer: no price of a hide in the town | none yet |
| 046 | Never mind, I'll take just one loaf. | not read | construction: formula "Never mind, I'll" not read (5L8 is wired by 5L4) | 5L4 (fixed 5L4: read now) |
| 049 | Is there anything I could help you with? | not read | construction: "could help you with" unsupported | 5L4 (fixed 5L4: read now) |
| 050 | Do you know anyone who needs a hand? | not read | word: `hand` ("needs a hand") is in `entry.rs` only; "who needs" relative clause unsupported | 3L vocabulary; 5L4 | fixed by vocabulary, 2026-12-15 in part: `hand` is the sense of help (the line stays unread until 5L4: "who needs") | | fixed by 5L3c, 2026-12-15: read as "Who needs help?" (`AskWh(Who)` of `Need`); answered from the needs held
| 051 | I can chop wood if you need some. | not read | construction: "if you need some" (conditional) unsupported | 5L4 (fixed 5L4: read now) |
| 054 | I'll bring it back tomorrow, I promise. | not read | construction: phrasal "bring ... back" and "I promise" unsupported | 5L4 |
| 055 | What needs to be done in this town? | not read | construction: passive "needs to be done" unsupported | 5L4 |
| 056 | I've finished the job. | not read | construction: perfect "I've finished the job" unsupported | 5L4 |
| 057 | Could you do me a favour? | read but answered Clarify | word: `favour` is class-only (`general.rs`); the reading is a guess and is asked about (`reply.rs` 600 to 605) | 3L vocabulary |
| 058 | I need a place to stay and something to eat. | not read | construction: "a place to stay" (infinitive after a noun) unsupported | 5L4 |
| 059 | Would you mind lending me a few coins? | not read | concept: `mind` ("would you mind") has no concept; "lending me" unsupported | 5L3b; 5L4 |
| 061 | Has anything interesting happened lately? | not read | word: `happened` is in no table, `interesting` in `entry.rs` only; the news answer is 4S6 | 3L vocabulary; 4S6 | | in part, 5L3c, 2026-12-15: "What happened?" and "Has anything happened lately?" are read and answered as the news; "interesting" has no quality in the legend, so this line stays unread
| 062 | What do you think about the mayor? | not read | construction: "think about the mayor" (opinion with "about") unsupported; the opinion answer is 4S3, in part | 5L4 |
| 063 | Who is in charge here? | read with unknown words, answered Clarify | word: `charge` ("in charge") is in no table; `Keeper` or `Mayor` the nearest concept | 3L vocabulary |
| 064 | Is it safe here at night? | not read | construction: "safe here at night" (quality with place and time) unsupported; `safe` is a quality the reader has | 5L4 |
| 065 | I heard there was some trouble at the farm. | read clean (5L3d), answered Clarify "Say that again?" | answer: the reply does not take a heard trouble | none yet |
| 066 | Do people here get along with each other? | not read | word: `along`, `each` read by no table; "get along with each other" unsupported | 3L vocabulary; 5L4 |
| 067 | What are people talking about these days? | read with unknown words, answered Clarify | word: `talking`: `talk` is in `entry.rs` only, with no concept | 3L vocabulary | | fixed by 5L3c, 2026-12-15: `Talk` (speech with a topic), time "these days" = now; answered as the news
| 068 | Is winter hard here? | read with unknown words, answered Clarify | read with `winter` known since 5L3d; `hard` is in `entry.rs` only, with no concept | none yet; 3L vocabulary |
| 069 | Do you like living here? | not read | concept: the verb `like` has no concept (5L3 notes); "like living here" | 5L3b |
| 070 | Who should I talk to if I want to settle here? | not read | word: `talk` (`entry.rs` only), `settle` (class-only); "if I want to" unsupported | 3L vocabulary; 5L4 |
| 071 | What is on the notice board? | read with unknown words, answered Clarify | answer: `notice` is unknown in "notice board"; the reading is What-is-on-the-board, and the board news is not answered (4S6) | 4S6 | | fixed by 5L3c, 2026-12-15: "notice board" is one entry (`NoticeBoard`); answered by the board read
| 072 | I have been walking since dawn. | not read | construction: "have been walking since dawn" (perfect progressive) unsupported; `walking`, `since`, `dawn` unread | 5L4 |
| 073 | I was told that the inn serves hot meals. | not read | construction: reported speech "I was told that" unsupported; `serves` in no table | 5L4 |
| 074 | If I had more money, I would rent a room. | not read | construction: conditional "If I had more money, I would rent a room"; `rent` is in `entry.rs` only | 5L4 |
| 075 | If it rains tomorrow, I will stay here. | not read | construction: conditional "If it rains tomorrow" gives no reading at all; `rains` class-only | 5L4 (fixed 5L4: read now) |
| 076 | The man who sold me this bread said you could help me. | not read | construction: relative clause "who sold me this bread" not read (`segment.rs` has it, not wired) | 5L4 (fixed 5L4: read now) |
| 077 | I wonder whether the shop is still open. | not read | construction: "wonder whether" clause unsupported | 5L4 |
| 078 | Do you know if the smith is working today? | not read | construction: "if" clause inside a question unsupported | 5L4 (fixed 5L4: read now) |
| 079 | I should have come earlier. | not read | word: `earlier` is listed as an adverb with no concept (`general.rs` 2410); "should have come" unsupported | 3L vocabulary; 5L4 |
| 080 | The bridge was built last year, wasn't it? | not read | concept: "last year" has no time concept; tag "wasn't it" unsupported | 5L3b; 5L4 |
| 082 | She told me that you were looking for a helper. | read with unknown words, answered Clarify | concept: `helper` has no person concept | 5L3b |
| 083 | I haven't eaten anything since yesterday. | not read | word: `since` (a time preposition) is in no table | 3L vocabulary |
| 084 | I was wondering if you could possibly spare some bread. | not read | construction: indirect request "I was wondering if you could possibly" unsupported; `wondering`, `spare` unread | 5L4 (fixed 5L4: read now) |
| 085 | Had I known the prices, I would have brought more coins. | not read | construction: inverted conditional "Had I known" not read | 5L4 |
| 086 | To be honest, I'm not quite sure what I'm looking for. | not read | construction: "To be honest" formula; `quite` is in `entry.rs` only | 5L4 |
| 087 | As far as I can tell, nobody here trusts strangers. | not read | gate: `trusts` (`Concept::Trust` is in `MORE`; the lexicon has the word); "as far as I can tell" formula | none yet |
| 088 | I'd rather not talk about it, if you don't mind. | not read | construction: "I'd rather not" and "if you don't mind" unsupported; `rather` closed class unread | 5L4 (fixed 5L4: read now) |
| 089 | It goes without saying that I'll pay you back. | not read | construction: formula "It goes without saying" unsupported; `without` is unknown to the reader | 5L4 |
| 090 | Not only am I hungry, but I'm also exhausted. | not read | construction: inversion "Not only am I hungry, but" unsupported; `exhausted` in no table | 5L4 |
| 091 | What I really need is a warm bed and a decent meal. | not read | construction: cleft "What I really need is" unsupported; `decent` in no table | 5L4 |
| 092 | I can't help thinking that I've made a mistake coming here. | not read | gate: `mistake` (`Concept::Mistake` is in `MORE`); `thinking` in no table | none yet; 3L vocabulary |
| 093 | Would it be all right if I waited here until the rain stops? | not read | gate: `rain` (`Concept::Rain` is in `MORE`); "until" clause unsupported; `waited` in no table | none yet; 5L4 |
| 094 | I gather you've been running this place for quite a while. | not read | construction: progressive perfect "you've been running" unsupported; `running` unread; `quite` is in `entry.rs` only | 5L4 |
| 095 | Let's cut to the chase: what's your best price? | not read | word: the superlative `best` and `chase` are read by no table | 3L vocabulary |
| 100 | What do you mean? | read but answered Clarify | reference: "What do you mean?" asks what the villager's last line meant; no answer to it | 5L5 |
| 101 | Can you say that again? | read but answered Clarify | reference: "that" in "Can you say that again?" is not resolved to the last line | 5L5 |
| 104 | No, thank you. | read but answered Clarify | answer: a refusal ("No, thank you") has no reply arm, so it falls through to Clarify (`reply.rs` 748 to 753) | none yet |
| 105 | Maybe later. | read but answered Clarify | answer: a proposal ("Maybe later") has no reply arm, so it falls through to Clarify (`reply.rs` 748 to 753) | none yet |
| 107 | Never mind. | read with unknown words, answered Clarify | construction: formula "Never mind" read as an exclamation, with `mind` unknown | 5L4 |
| 108 | I'm hungry. | read with unknown words, answered Clarify | word: `hungry` is in `entry.rs` only; `Concept::Hunger` is in `MORE` | 3L vocabulary; none yet |
| 109 | I'm tired and I need to rest. | not read | gate: `rest` (`Concept::Rest` is in `MORE`); "I need to rest" with `rest` unknown | none yet |
| 110 | I lost my axe in the forest. | read (5L3d: `Lose`), answered Accept "Yes of course." | answer: a loss is not answered as news | none yet |
| 112 | I'm afraid I can't pay you right now. | not read | construction: formula "I'm afraid I can't pay you" unsupported | 5L4 (fixed 5L4: read now) |
| 113 | I think I'm lost. | read with unknown words, answered Clarify | word: `lost` (as an adjective) is in no table | 3L vocabulary |
| 114 | I like this place. | read (5L3d: `Like`), answered Accept "Yes of course." | answer: a liking is not answered as an opinion | none yet |
| 115 | I don't like the way he looked at me. | not read | concept: the verb `like` has no concept; `way` is in `entry.rs` only; "looked at me" unsupported | 5L3b; 5L4 |
| 116 | I'm sorry, I didn't mean to be rude. | read with unknown words, answered Clarify | word: `rude` is in `entry.rs` only | 3L vocabulary |
| 118 | I disagree. | read but answered Clarify | word: `disagree` is class-only (`general.rs`); the reply asks "What do you mean, disagree?" (`reply.rs` 600 to 605) | 3L vocabulary |
| 119 | That's not what I meant. | not read | word: `meant` is in no table; "what I meant" is a reference | 3L vocabulary; 5L5 |

## Summary

Failures, 92 lines: not read 61; read with unknown words and answered Clarify 18; read and answered Clarify 13.

Counts per cause kind (primary cause of each line):

| cause kind | lines |
|---|---|
| construction | 36 |
| word | 22 |
| concept | 15 |
| gate | 10 |
| answer | 6 |
| reference | 3 |

Counts per packet (primary packet of each line), ordered by the lines each would fix:

| packet | lines | 
|---|---|
| 5L4 constructions | 36 |
| 3L vocabulary | 22 |
| 5L3b MCL concepts | 15 |
| 5L5 reference to context | 3 |
| 4S6 news | 1 |
| 4S7 memory of the player | 0 (named on 021) |
| none yet | 15 (gate 10, answer 5) |

A line can name a second packet; counting every mention gives 5L4 47, 3L vocabulary 24, 5L3b 17, none yet 16, 5L5 4, 4S6 3, 4S7 1.

The gate is the largest single block of lines that no packet covers: 004, 006, 044, 045, 065, 068, 087, 092, 093 and 109 each need a `Concept::MORE` word that the listener does not know.

### Five causes checked by hand

1. **Gate (10 lines primary).** `LanguageContext::everything()` (`crates/lingua/src/english/mod.rs` 414 to 420) takes `Concept::ALL` (115 concepts), not `Concept::every()`. The villagers' vocabulary (`start_vocab`, `crates/town/src/speech.rs` 272 to 286) also draws from `ALL` only. So the 89 `Concept::MORE` words read as unknown, though `lexicon.rs` has them: "weather", "hide", "trouble", "winter", "rain", "rest", "mistake", "hope", "trust". The comment at `lexicon.rs` 177 says the reader understands them. Fixing it is a decision on the context, not a packet.
2. **Entry table not read (word lines).** `english/entry.rs` holds 974 entries, many with a concept (`far` at line 823 with concept 224, `remember` at 254 with concept 52). Only `morph.rs` and `constructions/simple.rs` read it. The reader's `lookup` (`lexicon.rs` 309) and `general::after` (`general.rs` 2580) do not, so "far", "hear", "red", "rude", "hand", "quite", "talk" and "hungry" are unknown to it.
3. **No concept for family (concept lines).** `entry.rs` 623 sets `concept: None` for "family", and `concepts.rs` has no Family. So "Do you have a family?" reads with "family" unknown, and the answer on kin cannot be given (the 4S3 note says kin is not modelled). The same holds for "north" (`entry.rs` 733), "nearby" (997), and "minute", which `general.rs` 2042 files under the quality class Small.
4. **Tag questions not wired (construction lines).** `segment::segment` (`english/segment.rs` 1235) reads ", isn't it?" and ", wasn't it?", but it is called only from the tests in `mod tests` (line 1407). `analyze.rs` and `read.rs` never call it, so the tag lines 004 and 080 stay unread. 5L4 wires it.
5. **Reply fall-through (answer lines).** In `crates/town/src/reply.rs` 747 to 753, a refusal or a proposal has no arm, so the line is answered Clarify once it has 25 or more weight. "No, thank you." (104) and "Maybe later." (105) read cleanly and get Clarify. Lines 002 and 009 also read cleanly and get Clarify, but their path is not traced. Separately, `reply.rs` 600 to 605 makes a reading that rests on a class-only word ask instead of commit: 057 and 118.


## Status after packet 5L4

Packet 5L4 (`english/constructions/read/`, wired in `english/read.rs`) makes 12 of the 36 construction lines give a reading: 016, 040, 042, 046, 049, 051, 075, 076, 078, 084, 088, 112. The bench reads 74 of 120 lines (59 before). Tag questions are read when the clause before the tag is ("It's cold today, isn't it?" is `AskIf`); 004 has no verb and 080 has an unknown word. Lines 073, 074 and 077 are cut into parts but a part has a word the reader lacks ("serves", "rent", "open"): they wait for the vocabulary. The other lines are still unread, for a part that is not a construction of this packet: a perfect or progressive aspect with a verb the lexicon lacks or with a duration (005, 056, 072, 094), a phrasal verb (054), a passive infinitive (055), "a place to stay" (058), "called" (025), "else" (041), "about the mayor" (062), "safe here at night" (064), "Had I known" with "more coins" (085), a formula with a clause after it (010, 086, 089), inversion with an unknown word (090), a cleft with an unknown word (091), and "Never mind" alone (107: MCL's `Cancel` has no act in the reader's `Act`).

## Vocabulary packet (3L vocabulary), 2026-12-15

Added: `hand` as a sense of `Help` (`lexicon.rs`), with the test `help_has_its_senses`. Corpus 120: read 59 before and after; no line changed. Pins (`pin_heard`, `pin_said`): one line changed, heard 138 ("Do you need a hand with the harvest?"): unknown words 2 to 1, confidence 56 to 74, judged better; said pins unchanged.

Tried and withdrawn: `favour` as a sense of `Help`. The line "Could you do me a favour?" was answered "What is a favour?" (asked about, 5L7) and became "No thanks." (a refusal): worse. The reader's answer to a request for help is not a vocabulary matter.

Not added, the concept is missing from the English `Concept` enum (`concepts.rs`, owned by the MCL work), so no word can carry it: arrive (`Arrive`), remember (`Remember`), lose and lost (`Lose`), happen and happened (`Happen`), far (`Far`, a quality). The entry table names these concepts (`entry.rs`: arrive 58, remember 52, lose 232, happen 233, far 224).

Not added, no MCL concept for the word: hear (008), red (022), run (031, "Keeper" would be a wrong sense), interesting (061), charge (063), talk and talking (067, 070), hard (068), earlier (079), since (083), best and chase (095), rude (116), disagree (118), mean in "meant" (119; the entry is a verb with no concept). Hungry (108) has no quality in the legend.

Not wired: the entry table (`entry.rs`) read by `lookup` and `general::after`. A scan finds no entry whose concept the English enum has and whose word `LEX` lacks, so wiring the table adds no meaning to any word; it would only make words known with no concept, the class-only risk of 5L7. Not done. The note of 5L7 that says a wiring dropped the corpus to 147 could not be found in the repository (LOG.md, the commit messages, docs).

Notice board (071): the reader has no multi-word entry; `board` reads as a plank. "news" is already in `LEX` (`News`). Still unread after this packet: all 21 lines other than 050, which waits for 5L4.

## 5L3c, 2026-12-15: concepts and multi-word entries

Added: the MCL rows `Talk` (event) and `NoticeBoard` (thing), 290 concepts; the English concepts `Happen`, `Talk`, `NoticeBoard`, `Arrive`, `Remember`, `Lose` (the last three rows existed, `lingua.md` 15.9 note 10); the multi-word entries "notice board" and "notice boards" (one entry of `LEX`, joined by the tokenizer before any word is read, so "board" alone is a plank) and the time "these days" (with "lately" and "recently", all `Time::Now`); "nearby" as the quality `Near`; the reader `english/topics.rs`. Corpus 120: read 60 before, 61 after (050); unknown words in the heard pin: four lines from 1 to 0 (025, 028, 067, 071), and 050 from no reading to a reading.

Read and answered now (4S6's five questions, all of them): "What news is there?", "What happened?", "What is on the notice board?", "What are people talking about these days?", "Do you know anyone who needs a hand?"; also "Is there any news?", "Has anything happened lately?", "What is the inn called?", "What is this town called?", "What are you called?" (the old answer of "What is your name?"), "Is there an inn nearby?", "the man called Bran" as Bran.

Not done, and why:

- 014 arrived, 021 remember, 110 and 113 lost: `Arrive`, `Remember` and `Lose` are English concepts now, but the older parser knows only the 115 concepts of `Concept::ALL`; the rest of `MORE` stay unknown to it (the gate of the notes above), so no line is read by them until that decision is taken. 021 also waits for 4S7.
- 008 hear, 022 red, 031 run, 063 charge, 068 hard, 079 earlier, 083 since, 095 best, 116 rude, 118 disagree, 119 meant, 108 hungry: no MCL concept (a plain one would be a new row each; `hungry` has `Hunger` the need only, not a quality). Not added, to keep the legend to what a line asks for.
- 061 "interesting", 059 "mind", 006 "bothering", 007 "interrupt", 082 "helper", 015 origin, 019 north, 027 route, 030 "nearest", 035 direction: each needs a concept of its own that is not plain (a compass, a route, a role of origin).
- "nearby" answers a place of the kind within the near distance of the asker (10 tiles); "What is on the notice board?" is read with the asked thing as agent, so the adapter reads it back as "who"; the other readings of the file go to MCL and back unchanged.

## 5L3d, 2026-12-15: the gate of the older parser

`analyze.rs` now understands the concepts outside `Concept::ALL` always (lingua.md 15.10), except `Family`, `Happen` and `Talk`, which the reader of roles and `topics.rs` read (kin as the theme of "have", news as a topic); the repair question never asks about "thanks". Bench: read 61 to 64 of 120 (021 remember, 110 lost, 114 like). Gate rows now read clean: 045 and 065 (the answers are "I don't know." and "Say that again?"); 068 read with `winter`, its `hard` still unknown. 014 "arrived" is still unread: "I'm new here, I arrived this morning." fails on the comma clause (5L4), and `lost` after "be" ("I think I'm lost", 113) stays unknown as before, kept by a rule in `make_word`'s caller (a verb outside `ALL` in the past after "be" is not a clause the old parser has). The other gate rows (004, 006, 044, 087, 092, 093, 109) wait on constructions or words, not on the gate. 29 lines of the pins changed, none worse.
