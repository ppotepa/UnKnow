# pin_said review: the said corpus after the intro wave (H10, read only)

Run: `cargo test -p town --lib pin_said::said_corpus_is_pinned -- --nocapture` (test file `crates/town/src/pin_said.rs`, baseline `docs/chat-english-baseline.tsv`). Full output: `E:\uknown-lingua-evidence\intro-2026-12-20\final\h10_corpus_run.log`. Built in `F:\Build\uknown-lingua\h10`, one run, on the shared working tree as other workers were editing it (`worldread.rs` carried H7's temporary `eprintln!("H7TMP ...")` at the time). Result: the test FAILS on 4 golden lines (see the last section); the run printed "112 of 120 replies differ from the baseline tsv".

"Before" is the reply in the baseline tsv; "now" is the reply of this run. Verdict rule: **better** = the reply now answers or acknowledges the line correctly where the baseline did not. **same** = both are non-answers, or the change is neutral. A "What do you mean?" to a line the reader cannot read counts as **same**, not better. **regression** = the reply is wrong, ungrammatical, a misfire for the line, or a new crowd of speakers.

Tally: 36 better, 61 same, 15 regression (of 112).

| # | set | line | before | now | verdict | note |
|---|---|---|---|---|---|---|
| 1 | smalltalk | Good morning! | Hello. | Greetings. | same | |
| 2 | smalltalk | Hello there, how are you doing today? | Sorry, what do you mean? | I am well. / Hey. / Greetings, Mata Nesk! / Greetings, Dad Woldham! | regression | four speakers answer one greeting; "I am well." is right. Likely `speech/engage.rs` `opens_talk` (a greeting opens a talk with each resident present) |
| 3 | smalltalk | Nice to meet you. | (silence) | What do you mean? | regression | a greeting answered as a question. Likely `opens_talk` / `route.rs` |
| 4 | smalltalk | How's it going? | (silence) | I am well. | better | |
| 5 | smalltalk | Lovely weather today, isn't it? | (silence) | What do you mean? / Greetings, Elric Vennley! | same | a second resident greets; the clarify is neutral |
| 6 | smalltalk | It's been a long day. | (silence) | Which one do you mean? | regression | a statement answered with "Which one"; the clarify wording is not one of the three suspects, not checked |
| 7 | smalltalk | I hope I'm not bothering you. | (silence) | What do you mean? | same | |
| 8 | smalltalk | Sorry to interrupt, do you have a minute? | (silence) | Hm? | same | |
| 9 | smalltalk | You look busy. | What is a busy? | Sorry? | same | the false question about a known word is gone; still no answer |
| 10 | smalltalk | Thank you, that's very kind of you. | Sorry, what do you mean? | I didn't catch that. / Hey. | regression | thanks answered with a greeting. Likely `opens_talk` |
| 11 | smalltalk | See you later! | Farewell. | Goodbye. | same | |
| 12 | intro | What's your name? | My name is Lemon Marler. | My name is Vana Dray. | same | the host's name moved (world or genesis data); the reply is unchanged in kind |
| 13 | intro | My name is Pawel. | Hello. | Nice to meet you, Pawel. I am Vana Dray. | better | the name is taken and remarked (H5) |
| 14 | intro | I'm new here, I arrived this morning. | Sorry, what do you mean? | What do you mean? | same | |
| 15 | intro | Where are you from? | (silence) | Hey. / Sorry? | regression | a question answered with a greeting. Likely `opens_talk` / `route.rs`. "Where am I from?" (H5) is a different line |
| 16 | intro | What do you do for a living? | (silence) | I am a host. | better | the host's job is "host"; not checked against the bio |
| 17 | intro | How long have you lived in this town? | (silence) | I lived in the town for 7 years. | better | |
| 18 | intro | Do you have a family? | What is a family? | I have a spouse. | better | matches the kinship record test |
| 19 | intro | I come from a village in the north. | What is a north? | I see. | better | the false word question is gone; neutral acknowledgement |
| 20 | intro | I used to be a carpenter before I came here. | Sorry, what do you mean? | What do you mean? | same | |
| 21 | intro | Do you remember my name? | (silence) | Your name is Pawel. | better | recall of line 13 in the same run |
| 22 | intro | Who is the man in red? | What is a red? | I don't know. | better | |
| 23 | intro | Do you know the baker? | I don't know. | I don't know the baker. | same | the town's baker exists (H3); not checked whether the host should know |
| 24 | place | Where am I? | (silence) | You are at The Mossy Plow. | better | assumes the visitor is in the inn |
| 25 | place | What is this place called? | (silence) | The place is The Mossy Plow. | better | |
| 26 | place | Where can I find the smith? | (silence) | What do you mean? | same | |
| 27 | place | How do I get to the well? | (silence) | The well are The Well. | regression | ungrammatical ("are") and no route. Realiser agreement; not one of the three suspects |
| 28 | place | Is there a shop nearby? | (silence) | The shop is a short walk. | better | "nearby" had no word; the distance claim is not checked |
| 29 | place | Where could I sleep tonight? | (silence) | You can sleep at Mossy Plow. | better | |
| 30 | place | Could you tell me where the nearest farm is? | (silence) | Say that again? | same | |
| 31 | place | Who runs this inn? | (silence) | I don't know. | regression | the host runs the inn; a false ignorance. Source not checked (likely the older path) |
| 32 | place | What time is it? | (silence) | It are the morning. | regression | ungrammatical ("are"); a fixed time phrase. Realiser agreement |
| 33 | place | What is there to do around here? | (silence) | What do you mean? | same | |
| 34 | place | Is the forest far from here? | (silence) | Say that again? | same | |
| 35 | place | Which way is the river? | (silence) | Sorry? | same | |
| 36 | trade | Could you sell it to me for three coins? | No thanks. | The bread costs 2 coins. | better | a counter-price, not a refusal |
| 37 | trade | I'd like to buy two loaves, please. | Sorry, what do you mean? | Two loaves cost 3 coins. | regression | wrong sum: the bread costs 2 coins (lines 39, 79, 92 say so) |
| 38 | trade | What else do you sell? | (silence) | What do you mean? | same | |
| 39 | trade | I only have ten coins on me. | (silence) | The six loaves cost 10 coins. | regression | the stock and price do not fit the other lines (7 or 8 loaves at 2 coins). Source not checked |
| 40 | trade | Can I pay you tomorrow? | (silence) | What do you mean? | same | |
| 41 | trade | I have some hides, would you buy them? | (silence) | I didn't catch that. | same | |
| 42 | trade | How much would you give me for a hide? | What is a hide? | I don't have hides. | better | |
| 43 | trade | Never mind, I'll take just one loaf. | Sorry, what do you mean? | The bread costs 2 coins. / Greetings. | better | the answer is right; the "Greetings." is a stray (opening a talk) |
| 44 | trade | Here you are. | Here you are. | Done. | same | |
| 45 | work | I'm looking for work. | (silence) | I see. Can you ask Hera Jorlley? | better | the golden line; a referral |
| 46 | work | Is there anything I could help you with? | (silence) | What do you mean? | same | |
| 47 | work | Do you know anyone who needs a hand? | (silence) | I heard that you need work. | regression | the visitor offers help; the reply says the visitor needs work. Likely `visitor::react` (Purpose), which runs first |
| 48 | work | I can chop wood if you need some. | (silence) | What do you mean? | same | |
| 49 | work | I'll bring it back tomorrow, I promise. | Sorry, what do you mean? | What do you mean? | same | |
| 50 | work | What needs to be done in this town? | (silence) | Come again? | same | |
| 51 | work | I've finished the job. | (silence) | I didn't catch that. | same | |
| 52 | work | Could you do me a favour? | What is a favour? | Greetings, Elta Tarn! / What is a favour? | same | a stray greeting; the question is unchanged |
| 53 | work | I need a place to stay and something to eat. | Sorry, what do you mean? | What do you mean? | same | |
| 54 | work | Would you mind lending me a few coins? | (silence) | I won't lend you 3 coins. | better | a refusal; "a few" is read as 3 (not checked) |
| 55 | news | What's new in town? | (silence) | Fana Dray said that Almon Vennley stole five coins from Fala Tarn at Harl Joinery earlier. | better | a real town event from the world state |
| 56 | news | Has anything interesting happened lately? | (silence) | What do you mean? | same | |
| 57 | news | What do you think about the mayor? | (silence) | Come again? | same | |
| 58 | news | Who is in charge here? | (silence) | I don't know. | same | |
| 59 | news | Is it safe here at night? | (silence) | I don't know. | same | |
| 60 | news | I heard there was some trouble at the farm. | (silence) | I don't know. | same | |
| 61 | news | Do people here get along with each other? | (silence) | What do you mean? | same | |
| 62 | news | What are people talking about these days? | (silence) | Fana Dray said that Almon Vennley stole five coins from Fala Tarn at Harl Joinery earlier. | better | the same town event as line 55 |
| 63 | news | Is winter hard here? | (silence) | I don't know. | same | |
| 64 | news | Do you like living here? | (silence) | What do you mean? | same | |
| 65 | news | Who should I talk to if I want to settle here? | (silence) | I didn't catch that. | same | |
| 66 | news | What is on the notice board? | (silence) | I don't know. | same | |
| 67 | grammarB2 | I have been walking since dawn. | (silence) | What do you mean? | same | |
| 68 | grammarB2 | I was told that the inn serves hot meals. | (silence) | I see. | better | a neutral acknowledgement of a statement |
| 69 | grammarB2 | If I had more money, I would rent a room. | (silence) | What do you mean? | same | |
| 70 | grammarB2 | If it rains tomorrow, I will stay here. | (silence) | Come again? | same | |
| 71 | grammarB2 | The man who sold me this bread said you could help me. | (silence) | What do you need? | better | a relevant question back |
| 72 | grammarB2 | I wonder whether the shop is still open. | (silence) | I didn't catch that. | same | |
| 73 | grammarB2 | Do you know if the smith is working today? | (silence) | I don't know. | same | |
| 74 | grammarB2 | I should have come earlier. | (silence) | What do you mean? | same | |
| 75 | grammarB2 | The bridge was built last year, wasn't it? | (silence) | Sorry? | same | |
| 76 | grammarB2 | I am going to look for a job tomorrow. | (silence) | I heard that you need work. | better | a relevant acknowledgement. The golden expected "I see. Can you ask Hera Jorlley?" (see below) |
| 77 | grammarB2 | She told me that you were looking for a helper. | (silence) | I see. / Greetings. | better | |
| 78 | grammarB2 | I haven't eaten anything since yesterday. | (silence) | What do you mean? | same | |
| 79 | grammarC1 | I was wondering if you could possibly spare some bread. | (silence) | The bread costs 2 coins. | better | a relevant answer on the bread |
| 80 | grammarC1 | Had I known the prices, I would have brought more coins. | (silence) | What do you mean? | same | |
| 81 | grammarC1 | To be honest, I'm not quite sure what I'm looking for. | (silence) | Say that again? | same | |
| 82 | grammarC1 | As far as I can tell, nobody here trusts strangers. | (silence) | I don't follow. | same | |
| 83 | grammarC1 | I'd rather not talk about it, if you don't mind. | (silence) | Which one do you mean? | regression | a polite refusal answered with "Which one". Clarify wording not checked |
| 84 | grammarC1 | It goes without saying that I'll pay you back. | (silence) | What do you mean? | same | |
| 85 | grammarC1 | Not only am I hungry, but I'm also exhausted. | (silence) | Say that again? | same | |
| 86 | grammarC1 | What I really need is a warm bed and a decent meal. | (silence) | Sorry? | same | |
| 87 | grammarC1 | I can't help thinking that I've made a mistake coming here. | (silence) | Say that again? | same | |
| 88 | grammarC1 | Would it be all right if I waited here until the rain stops? | (silence) | Come again? | same | |
| 89 | grammarC1 | I gather you've been running this place for quite a while. | (silence) | Sorry? | same | |
| 90 | grammarC1 | Let's cut to the chase: what's your best price? | (silence) | Hm? | same | |
| 91 | followup | Do you have any bread? | I have eight loaves. | I have seven loaves. | same | the stock moved by one during the run (earlier lines) |
| 92 | followup | And how much is it? | Sorry, what do you mean? | The bread costs 2 coins. | better | |
| 93 | followup | Really? | Sorry, what do you mean? | Just so you know, I am not sure. | regression | a non sequitur to "Really?". Source not checked (likely the older `infer` path) |
| 94 | followup | What do you mean? | (silence) | I am not sure. | regression | an answer to a request for clarification that says nothing about the word. Clarify path not checked |
| 95 | followup | Are you sure? | Sorry, what do you mean? | Yes. | better | |
| 96 | followup | Yes. | (silence) | Done. | same | |
| 97 | followup | No, thank you. | (silence) | That is all right. | better | |
| 98 | followup | Maybe later. | (silence) | What do you mean? | same | |
| 99 | followup | And you? | (silence) | I am well. | better | |
| 100 | followup | Never mind. | (silence) | Which one do you mean? | regression | "Never mind" answered with "Which one". Clarify wording not checked |
| 101 | self | I'm hungry. | (silence) | The inn is The Mossy Plow and bread cost 2 coins. | better | relevant. Its shape is H6's `visitor::react` answer ("The inn is ... and bread costs 2 coins"); "cost" should read "costs" |
| 102 | self | I'm tired and I need to rest. | (silence) | You can sleep at Mossy Plow. | better | |
| 103 | self | I lost my axe in the forest. | (silence) | I am very sorry to hear that. | better | |
| 104 | self | I don't know anyone here. | (silence) | Greetings, Pawel. | same | the name is from line 13; the greeting does not answer the line |
| 105 | self | I'm afraid I can't pay you right now. | (silence) | What do you mean? | same | |
| 106 | self | I think I'm lost. | (silence) | I see. | better | |
| 107 | self | I like this place. | (silence) | I am very glad. | better | |
| 108 | self | I don't like the way he looked at me. | (silence) | What do you mean? | same | |
| 109 | self | I'm sorry, I didn't mean to be rude. | (silence) | That is all right. | better | |
| 110 | self | You're right. | (silence) | Yes. | better | |
| 111 | self | I disagree. | (silence) | What do you mean, disagree? | better | the Clarify that `i_disagree_is_not_accepted` expects |
| 112 | self | That's not what I meant. | (silence) | What do you mean? | same | |

## The watched lines

- "Hello there, how are you doing today?" (row 2): now 4 replies from 4 speakers. The answer "I am well." is right. The fault is the crowd. Likely cause: `speech/engage.rs` `opens_talk` (a greeting opens a talk with each resident present). **regression**.
- "Nice to meet you." (row 3): now "What do you mean?". **regression**. Likely cause: `opens_talk` / `route.rs`, since the greeting is read as an opening and the clarify answers it.
- "It's been a long day." (row 6): now "Which one do you mean?". **regression**. Not one of the three suspects; the clarify path for a noun phrase was not traced.

## Causes of the regressions

- `opens_talk` / `route.rs` (`speech/engage.rs:9`: a Greet, or an Assert with the speaker as agent or owner, opens a talk): rows 2, 3, 10, 15. Row 2 is the crowd.
- `visitor::react` (`answers/visitor.rs:21`, order Trade, Origin, Arrival, State, Purpose, ...; it runs before the older path): row 47 ("I heard that you need work." to a line that offers help). Also the shape of row 101, which is a fix (H6 is the ordering fix).
- `FAR_GUESS` (`lingua/src/english/worldread.rs:96`, now 335): no line in the table shows a "Do you mean ...?" offer, so the threshold is not the cause of any row here. It only turns an offer into a question about the word. Not a cause.
- Not among the three, not traced: the clarify wording ("Which one do you mean?", rows 6, 83, 100), the realiser agreement ("The well are", "It are", rows 27, 32), the price and stock numbers (rows 37, 39), and "Who runs this inn?" → "I don't know." (row 31).

## The four golden lines (recorded in `golden/town-pin-said-corpus.txt`, not the baseline)

The test fails on these; the lead re-records with `UPDATE_GOLDEN=1`.

| corpus index | line | golden | now | verdict |
|---|---|---|---|---|
| 013 | My name is Pawel. | [Greet] Greetings, Pawel. | [Assert] Nice to meet you, Pawel. I am Vana Dray. | better (H5, the name is remarked) |
| 081 | I am going to look for a job tomorrow. | [Exclaim] I see. Can you ask Hera Jorlley? | [Assert] I heard that you need work. | regression: the referral is lost. Likely `visitor::react` (Purpose) ran first. The fix (H6: after `infer`) would restore it |
| 108 | I'm hungry. | [Exclaim] I see. | [Assert] The inn is The Mossy Plow and bread cost 2 coins. | better (see row 101) |
| 111 | I don't know anyone here. | [Exclaim] I see. | [Greet] Greetings, Pawel. | same |

The referral still comes for "I'm looking for work." (row 45); the difference is the line in golden row 081.

## Limits

- Verdicts are by reading the replies, not by a second judge. The host's facts (name, job, stock, prices) were not checked against the world data, and the sources of rows 31, 39, 93, 94 were not traced.
- One run, one build of the shared tree at the time of the run. Other workers' edits (H3 to H9) may change these rows.
