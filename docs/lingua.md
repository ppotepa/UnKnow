# Lingua: the language compiler, its intermediate language, and where the code stands

Slot repair (2026-12-20). A standalone noun that the full vocabulary projects as a Talk topic can still fill a requested noun or complement. A complete independent statement cannot. Keep the existing type and ambiguity checks on the assembled question or request.

Fixed dialogue evidence (2026-12-20). The checker records Unobserved for a required trace field that is missing or duplicated. An explicit none is observable and subject to the expected value. A missing basis cannot count as a successful disclosure check.

Conditional delivery (2026-12-20). A purchase followed by a hypothetical delivery question shares a single theme across both events. An unresolved pronoun remains unknown. The whole question is under If and cannot authorize either action.

Listener reading (2026-12-20). The English adapter builds a turn and its compatibility analysis from one listener context. Other ports supply their turn alongside a contextual English fallback while clients still require Analysis. The direct-question port, composition parser and compatibility constructions are still used in Town. No claim of complete migration is made.

Status: 2026-12-15, second version of that day. The owner's brief on the language layer, condensed; what the code has; a review of the present meaning representations; research into existing work; what MCL is here after the owner's answers and a reading of the public MCL the owner pointed to; a proposal for it; and the question of rules against a small model. The code was read on that day and nothing was run for this document. Sections 7 to 10 are a draft for the owner to accept or change: nothing in them is built.

States used: **built**, **partial**, **missing**, **differs**.

The owner's corrections to the brief, which stand over it: the layer is called **lingua** (the brief says GoLingua); it is written in **Rust** (the brief says C#); for now the work is the language alone; and **an intermediate language must exist** between text and mind. The owner's judgement that the present one is badly written is confirmed in section 4.

## 1. The brief in short

At the live listener entry, a configured port may supply a single validated meaning for the whole turn. The English composition chart is used when this reading is unavailable. The same span, gap, confidence and loss checks guard the port reading before it can enter listener binding.

When a resident asks about an unfamiliar word, dictionary entries can identify its category even when it has no concept in the resident's vocabulary. An entry known exclusively as a non-noun keeps the original word in a neutral repair question. Noun-shaped unknowns can still take an article.

An embedded polar preference can use the sentence graph over its original subject and predicate. The construction changes the assertion's act to AskIf only for a complete preference with explicit roles. Availability, opening hours and commercial intent retain their own interpretation and authority rules.

A composed turn can carry several readings for a child. Each reading needs its original range, role labels, lexical and construction costs, and any local form required for binding. A child chart uses its own costs to admit the readings at its preferred rank. The outer chart supplies the construction rank for the whole turn. Equivalent canonical meanings can share a candidate when their costs and local bindings are equivalent. The listener binds candidates before selecting a reading. In a coordinated question, each candidate for the second child inherits the site established by its own first-child candidate. The same ambiguity margin applies to different meanings at equal outer rank. The packed chart can enumerate tied minimum derivations on request. The caller needs an explicit signal when a bound prevents enumeration of the preferred rank. An unsupported or unbound child does not confer authority on the other child or on a command inside an informational wrapper.

A present clock or calendar question with a dummy subject projects from its interrogative, subject and copula. It shares the direct reader's meaning builder and keeps the original child range in either word order.

Personal detail forms map to a typed question. The name question retains its owner and requested name, and age and occupation retain their established roles. A confirmation of a corrected detail uses the same mapping. The English question text can still label the repair in diagnostics.

The reply path uses a completed surface for clarification wording, unmodelled goods and verdict questions. A typed alias must carry its meaning separately from this surface. Keep the surface when those consumers need it, and keep source ranges tied to the player's words.

The name and occupation aliases select the same typed detail as the full question. Their completion surface follows the detail's English wording, and the listener reads the detail directly.

Fixed paraphrases for the previous answer, thanks, tiredness, a person needing help, the current time and the date can carry a typed meaning with ordinary dialogue handling. The seller question also needs the ware's determiner, number and availability in the listener's vocabulary. Its labelled ware remains the source of those properties.

A local seller question asks for the agent of a sale with the labelled ware as its theme. The seller construction preserves its locality label as source evidence. The selected question has the same scope as the historical seller referral. An unmodelled ware must still follow the established clarification path.

A first-person question about where the speaker can or may sleep carries an asked place and the modal in its own clause. A polar lodging request has its own intent. The outer information request does not grant permission to carry out an action inside the question.

A compound schedule answer can contain a state, an opening or closing transition, or a refusal. Retain the delivered compound graph for quotation. A learner may project an eligible asserted component under the existing evidence rules. The refusal remains a speech act and does not become an asserted fact because it shares a reply with a schedule.

When a listener stores a schedule assertion about an exact site, the `Time` role can be a daypart or an hour of the day. Keep these values in the claim graph. They do not designate a day on the calendar.

A contextual place reference in a child question has an original range and a role to bind. An explicit site in the preceding child of the same interpretation can supply that role for route and hours questions. Otherwise the listener uses the current exchange and its attention threshold. An unresolved embedded child leads to clarification. A dummy subject in a time or lateness question asks for no referent.

A local question about a named site's opening hours uses the same typed hours form in direct and embedded order. The outer chart supplies the subject and auxiliary ranges. The hours construction checks the place and any time qualification, and Town answers from its existing hours policy. An unresolved site reference stays with the contextual reader.

For complete schedule answers, the response graph needs a clock-hour description distinct from a calendar day. Opening and closing are events at that clock hour, while a site's current state has present tense. Night answers can attach the closing hour as an endpoint on an open state or conjoin a shut state with a separate closing event. The exact place ID belongs to each site claim. A refusal to open now also needs its own proposition when the reply gives the regular opening hour. The memory projection must preserve the difference between clock time and a calendar day. The selected language port can word a complete explicit answer from its graph. When the port returns a wording with gaps or declines, the existing explicit wording supplies the text.

The English clause plan represents a clock hour as a time adjunct carrying its numeric value. The role chooses “at” or “until” at composition time. The legend row is structural, like a frequency adjunct, and uses no separate vocabulary word in the resident's lexicon.

A personal age rule chooses whether to withhold, give a relative verdict, or state the exact number of years. Town supplies the exact assertion as `Have` with the speaker as agent and a counted `Year` as theme. A short wording preference does not change that assertion. The compatibility adapter takes the same message and preference to make its English plan. A declined or lossy selected-port wording uses that fallback, including in an answer with a greeting or another question.

A greeting prepended to an answer uses the same typed wording path as the answer. It is an independent speech act with the reply's register. The configured English turn adapter supplies local names and greeting variation when the selected port has no contextual wording.

Direct and embedded occupation questions project the same `AskWh` event with the questioned person in the agent role. The embedded child keeps its source span in the original turn. Town applies its existing occupation policy once it has an unambiguous reading about the addressee.

World trades map to stable MCL concepts in one direction table shared with reverse lookup. A resident's answer to a trade check compares the concept IDs before the English compositor words the verdict.

A complete profession assertion may be worded by the selected adapter. A port without turn settings can defer to the configured English compositor so local register, vocabulary and variation remain available. A failed or partial wording leaves the existing English plan available.

A simple question about having a family or child uses the same typed relationship theme in direct and embedded form. The resident still decides what to disclose from the household's recorded kin and the existing privacy policy. A complete assertion about having a family member can be worded through the selected port from the same meaning.

Direct and embedded questions about where the addressee works, lives or sleeps keep the same open place role. The original source span of a projected child follows its graph into listener binding.

A projected child uses its original words and span throughout binding and in the `/parse` display. A child that needs the compatibility reader carries a separate surface for that reader. Question comparison uses canonical MCL, with the original utterance also compared when conversion loses a role. Distinct unresolved referents therefore remain distinct alternatives.

A stock count or price question about named goods can be projected from the local graph. The direct and embedded forms preserve the same item and question kind. Town retains responsibility for binding stock, issuing a price, and approving any subsequent sale. A complete stock or price assertion can be worded by the selected adapter, and offer authority still comes from the delivered price of the exact lot.

Named availability has its own polar Have graph. An ordinary question from the selected language port can bind without a construction-specific rule when its candidate covers the whole input, has no gaps and converts back to the same canonical MCL. A live test supplies the same question about bread preferences through English and an alternate port and checks the resident's reply and deed trace in both sessions.

The direct request to hear a previous answer uses a Say question with the addressee as agent and an open theme. A recalled answer carried as a Report preserves the original statement beneath its Says operator. The selected port may word this report, and the quoted English wording remains available. The lab records an understood report as delivered meaning without making the quoted facts current again.

A bounded multi-sentence reply reserves one main answer for each accepted sentence. Extra parts share the remaining capacity, and the resulting index of the part carrying a deed follows the selected plans.

The terminal worker can cancel a child waiting for the end of a reply. The worker reaps that process before disposing of the engine, and a fresh child can then complete a new reply.

Lingua is a compiler between natural language and meaning, working both ways. Three things are kept apart:

- **MCL represents meaning.** It is the intermediate language, independent of any natural language.
- **Lingua compiles** text into MCL and MCL into text.
- **A language is a plugin**: data and rules that describe one language (English first), with nothing of that language inside the engine.

```
text → tokens → word forms → syntax → constructions → meaning → context → MCL → mind
mind → MCL → intent → construction → words → syntax → word forms → text
```

Both directions share as much of the language's description as they can. The brief's further ideas, in its own order of ambition: word forms generated by rules with exceptions listed; verb groups composed from operators (modal, perfect, progressive, passive); **constructions** as the central unit, pairing a form with a meaning and constraints, and generated in families; hard, soft and contextual constraints in place of one stiffness number; a lexicon with valency; several readings returned for an ambiguous sentence, the mind choosing or asking; a language profile per person (level, vocabulary, accuracy) and generated errors; discovery of rules from a corpus; whole invented languages for towns.

## 2. What exists, part by part

| Part of the brief | State | In the code (`crates/lingua`, 8,600 lines, 69 tests) |
|---|---|---|
| Tokens | built | `english/token.rs`: words, numbers, contractions expanded, emoticons as cues |
| Word forms by rule | missing | every form is listed: a noun as singular and plural, a verb as five forms (`english/lexicon.rs`, `Lex`) |
| Word forms read back | partial | by lookup of the listed forms; an unknown word is reported, never guessed |
| Lexicon | partial | 115 concepts, about 326 forms, 197 function words (counted on 2026-12-15); a "more general" concept per entry; mass and person marks; a register and a level per entry (`english/entry.rs`); valency in `english/frames.rs` (3L6). The MCL legend has 288 concepts (5L3b, `docs/mcl-legend.tsv`). General vocabulary of 143 classes (5L7, `english/general.rs`), read only for a word the lexicon does not know at all |
| Syntax, reading | differs | `english/analyze.rs`, 1,960 lines: a hand-written descent with a function per sentence shape and special cases of the game's trade inside it (`too_dear`, `have_no`, `status_question`, `counter_number`). Not a grammar: "and", "if", "who", "which" end the reading. Since 5L3 the roles of a question come from the verb's valency (`english/roles.rs`, `read.rs`): time, day, season, weather, distance, duration, liking, family, activity and opinion questions are read and answered by the villagers (5L3, 5L3b). Not wired: the clause segmenter (`english/segment.rs`, 5L2), the constructions of `english/formula.rs` (5L8) |
| Syntax, writing | differs | `english/realize.rs`, 1,655 lines: a second hand-written program. It shares the lexicon with the reader and nothing else |
| Verb group from operators | missing | no tense, aspect or voice is kept by the reader or chosen by the writer, beyond what each sentence shape fixes |
| Constructions as data | missing | |
| Both directions from one description | missing | checked only by tests that every wording reads back as the same meaning |
| Meaning | differs | two representations, section 4 |
| Several readings | partial | `Analysis.readings` holds one reading per sentence of the line and at times one alternative, in one list; a sequence and a choice are not told apart |
| Uncertainty reported | built | unknown words by position, missing roles, unsupported syntax by position, an ambiguous pronoun; a question that asks for the repair |
| Speech acts | partial | 16 (greet, farewell, thank, apologize, assert, ask-wh, ask-if, request, offer, promise, propose, accept, refuse, clarify, exclaim, warn) |
| Certainty of the speaker | built | sure, think, heard, guess, don't know |
| Register | partial | plain, warm, curt, polite; twelve paraphrases per meaning; two cultural variations (greeting, a synonym) |
| A language profile per person | partial | `mcl/profile.rs`: levels of understanding and speaking, vocabulary, accuracy, wordiness, depth; `simplify` lowers a message to the speaker, the reader keeps to the listener (8.2); the concepts a person knows and says are in `town/src/speech.rs` |
| Generated errors | partial | five slips by level and accuracy, after the composition (8.2); the reader does not yet tolerate them |
| A language as a plugin | missing | a trait `LanguageEngine` with `analyze` and `realize` exists, with one implementer; but the shared types are English: `Det` is the English determiners, `Arg::Third` is he, she, it, they, we |
| Compiled language package | missing, and not needed yet | the tables are Rust constants |
| Discovery of rules, invented languages, neural ranking | missing | |

Measured on 2026-12-15: of 120 sentences a B2/C1 writer would type, 45 are read and about 10 percent are answered adequately; of 24 sentences that test B2 and C1 grammar, none.

## 3. How meaning travels today

```
typed line or a villager's plan
        │
        ▼
english::SpeechPlan ──realize──► English text ──► HeardSpeech { the words heard }
                                                        │ analyze, by each listener
                                                        ▼
                                             english::Utterance { act, Content }
                                                        │ hand-written cases in town
                                                        ▼
                  reply rules              know: StateKey + value, names, trust
```

Villagers speak to each other in English text and each listener reads the text again; a listener receives the words and nothing else (`town::organic::HeardSpeech`, guarded by a test). That is sound and is what the brief wants: meaning can be lost on the way. It also means everything a mind can take from speech must pass through the reader's output, and that output is the weak point.

## 4. Review: why the present intermediate language does not serve

There is not one. There are at least five representations of meaning, and none can be turned into another except by hand, case by case.

| Representation | Where | Used by | What it is |
|---|---|---|---|
| `Frame` | `lingua` core | memory of deeds (`know`), the older talk, decisions (`overmind::Op`), the chronicle, the board | one of 20 verbs with five fixed roles and a mode |
| `english::Content` in an `Utterance` | `lingua::english` | typed chat and organic speech (`town`) | one of 115 English concepts with seven fixed slots |
| `StateKey` and a value | `know::state` | memory of stock and state | a kind code and a subject, with a number |
| `Claim` | `town::admit` | checking that a speaker may assert | a `StateKey` and a value, **passed beside the plan by the caller**, since the plan cannot say what state it asserts |
| `talk::Act`, `Move` | `talk` | the older talk | another set of acts, apart from `english::Act` |

**The frame** was designed for rumour about deeds, and for that it is good: it is small, ordered, hashable, spells as one line, and "knowing less" is the same frame with vaguer roles. Its limits for anything else:

1. Twenty verbs, all deeds and needs (attack, steal, give, owe, dwell). No "be", "have", "cost", "know", "say", "want to".
2. Exactly five roles in fixed fields. No instrument, cause, purpose, amount (but coins), recipient apart from patient, source, topic.
3. No nesting. "Wants" and "asks" are modes of one frame; "the baker said the smith wants bread" cannot be written.
4. No joining of two frames: and, or, if, because, before, after.
5. No speech act, speaker or addressee; no property or quantity of a thing; time is a day number only, with no relation to now and no aspect.
6. A participant is a person, a kind of person, a kind of beast or the town. A loaf, a door or a price cannot be a participant.

**The content** was designed to read and write English clauses, and it is a clause, not a meaning:

1. Its concepts are the English lexicon: the enum lives in `english/lexicon.rs` beside the spellings. There is no inventory of concepts apart from English words.
2. It carries English grammar as if it were meaning: determiners (a, the, my, your), pronouns by English gender and number, names as text.
3. Nothing is resolved to the world. "The baker" stays a word; which person it is, is worked out later in the town code, case by case.
4. One clause, seven fixed slots, one optional reason, one of six qualities, no joining, no embedding but reported speech as a "source" slot.
5. Tense, aspect and number are dropped by the reader, so "I bought", "I buy" and "I will buy" are one content.
6. A line of two sentences and a sentence with two readings come back in the same list.

**Between them** stood `english::to_frame` (deleted by 3L3, 13.8), which mapped three verbs (need, give, seek) with three kinds of thing. Nothing called it outside tests. So what a person hears in typed or organic speech never becomes a frame, and what a person remembers as a frame is never said through the new speech. The two halves of the game's language do not meet.

**Consequences seen in play** (measured in the chat analysis): a statement the reader understood gets silence, because there is no general way to store it; a name said in talk is not learnt; any sentence with "and", "if" or "because" is dropped whole; replies exist only for the dozen shapes that have a hand-written case.

## 5. Research: what exists and what to take from it

None of this can be used as code: the project takes nothing from outside (decision 24) and its core is deterministic and integer-only. These are designs to learn from. The sources were read through search summaries on 2026-12-15, not in full; figures quoted for them are theirs.

| Work | What it is | What to take | What to leave |
|---|---|---|---|
| [Grammatical Framework](https://www.grammaticalframework.org/) | A grammar formalism with an **abstract syntax** (typed trees of meaning) and a **concrete syntax** per language; both reading and writing come from the one concrete syntax; grammars compile to a compact run-time format (PGF). Its resource library gives the same grammatical interface for some forty languages | The whole shape of the brief. Two levels of abstraction: a small **application** abstract syntax that is the domain's meaning, written on top of a **resource** layer that is syntax (clause, noun phrase, tense) and is shared across languages. One description serving both directions | Its own language, its type theory in full, and the hope of reading unrestricted text: its strength is exact translation inside a defined domain |
| [Abstract Wikipedia](https://meta.wikimedia.org/wiki/Abstract_Wikipedia/Natural_language_generation_system_architecture_proposal) | Encyclopedia content held as language-free **constructors** with typed slots; a **renderer** per constructor per language turns one into text through stages | The names and the split. A constructor is a complete predicate with typed slots and no grammar in it. Its open question is ours too: one constructor is not always one sentence in every language | Writing only; it does not read |
| [Grammar Matrix](https://matrix.ling.washington.edu/customize/matrix.cgi) | A questionnaire on a language's properties (word order, case, agreement, tense, questions, negation) that generates a starter grammar; the answers are validated first, since not every combination is coherent | The "DNA of a language" of the brief exists and works as **choices validated, then compiled**; libraries per phenomenon | After twenty years it gives a starter grammar, not a full one. Universality is a horizon, not a first milestone |
| [English Resource Grammar and MRS](https://github.com/delph-in/docs/wiki/MrsRFC) | A broad hand-written grammar of English, some thirty years of work, giving **Minimal Recursion Semantics**: a flat list of small predications tied by variables, with scope left open | **Flat beats nested** for storage: a meaning as a table of numbered nodes that refer to each other can be compared, hashed and kept without pointers, which suits this code base. Also the lesson of scale: broad reading of free English by hand-written grammar is decades of work | Scope of quantifiers left open; the grammar theory |
| [AMR and UMR](https://par.nsf.gov/servlets/purl/10288269) | Meaning as a rooted graph of concepts and roles; UMR adds what AMR lacked for use across languages: **aspect** on every event, **strength and polarity of modality**, and links between sentences for reference and time | Aspect, modality and polarity as attributes of an event, in a small closed set; reference across sentences as part of the representation | Annotation conventions made for corpora |
| [Discourse representation and controlled English](https://arxiv.org/pdf/0907.1245) | A controlled subset of English that maps to logic without ambiguity, through **referents and conditions** about them | The closest relative of what the game does already: a defined subset, read exactly, with a refusal when a sentence is outside it. Referents (things spoken of) as first-class, living across sentences | Logic for proof; the player is not asked to learn a controlled language |
| [VerbNet, FrameNet, PropBank](https://verbs.colorado.edu/verbnet) | Inventories of predicates and roles. VerbNet: a few dozen roles shared by all verbs, verbs grouped in classes that share **the sentence patterns they allow** | A small shared set of roles; valency and allowed constructions stated per class of predicate, not per word, which is the brief's "intelligent lexicon" | Their size |
| [Dialogue acts, ISO 24617-2](https://dit.uvt.nl) | A standard set of communicative functions, kept apart from the content they apply to, with qualifiers for certainty, condition and sentiment | Act and content as two layers; qualifiers on the act. The game's 16 acts are a subset; the brief's missing ones (order, permit, forbid, advise, comfort, complain) fit the same scheme | The many dimensions for meetings and feedback |
| [SimpleNLG](https://www.um.edu.mt/library/oar/bitstream/123456789/22372/1/enlg2009-simplenlg.pdf) | A writer of English from a **clause specification**: a verb, its arguments and features (tense, perfect, passive, negated, question) that rules turn into a correct verb group and word order | The middle layer between meaning and words, and the brief's operators for the verb group, shown to work with a small rule set | Writing only |
| [English Grammar Profile](https://www.cambridge.org/core/product/B38E07193AFBADA096CA556CE35503D5) | Over 1,200 statements of which grammar structures learners use at each level, A1 to C2 | A checklist of structures by level, to say what "B2" and "C1" must cover and to grade a person's speech | Its wording |
| [Natural Semantic Metalanguage](https://en.wikipedia.org/wiki/Natural_semantic_metalanguage) | The claim that 65 simple meanings exist in every language and suffice to define the rest | Evidence that a small closed core of predicates is workable | Defining every word through the 65 |

Three conclusions for this project:

1. **The brief's architecture is sound and has precedents**; the nearest whole is Grammatical Framework. Nothing here needs inventing from nothing.
2. **Writing is the easy direction, reading free text is the hard one.** Every system above that reads either restricts the language or took decades. The game must keep doing what it does: read a defined and growing set exactly, and say plainly what it did not understand.
3. **Two intermediate levels are needed, not one.** Every system that both reads and writes has a level of meaning and, under it, a level of syntax that is still abstract (clause, noun phrase, tense) before words. The present `Content` tries to be both and is neither. Section 8 draws the two.

## 6. What MCL is here

The owner's answers of 2026-12-15, which settle three of the earlier questions (decision 45):

1. **MCL is what a person's mind says to the composer of sentences.** The composer is either lingua's rules or a small English model of our own that puts sentences together; which is better is open, and a model would have to be trained (section 9).
2. **MCL replaces the frame everywhere.**
3. **Text is the source of truth between people**, at least for now, though it is not the optimal path: a listener gets the words and reads them again.

So the path of one line is:

```
mind ──MCL──► composer ──► English text ──► the air ──► each listener's reader ──► MCL ──► that listener's mind
```

The MCL a speaker emitted is never handed to a listener; it goes to the chronicle, for research. One consequence is strict: **whatever the composer can say, the reader must read back as the same MCL.** Otherwise villagers misunderstand each other through a fault of the software and not through distance, noise or a word they do not know. This gate decides much of section 9.

### 6.1 The public MCL the owner pointed to, and what carries over

The owner named a public repository, [model-context-language](https://github.com/clickbytes/model-context-language), as "something like" what is meant, adding that ours may look completely different. It was read on 2026-12-15: the README, the language note, the candidates, the worked examples, the codec guide and the working paper.

**What it is.** An experimental language of metaprompts: text that a pretrained language model reads directly. It has three parts. L0 is the instruction with its local legend, decision rules and answer contract. L1 is the task's data and evidence. L2 is the model's answer or handoff. The host keeps all authority: a string inside the data never grants any. It measures whether a compact notation keeps the decision, by paired cases in which one changed fact must change the answer, and it counts every token sent and returned, failures included.

**What it found** (its own paper limits these to two small local models and small synthetic tasks):

| Finding | Detail |
|---|---|
| A notation that must carry its own definition costs more than plain English | Every operator and program rendering used more total tokens than the English control; some raised the count of exact answers, differently per model |
| A reply that names a record the host already holds is cheaper and can be more accurate | Replies by record id cut tokens by 6 and 15 percent; on one model exact answers rose from 4 of 40 to 30 of 40 |
| A position is not a reference | Asked for a row number, one model always answered 1 and the other went out of range; asked for an id visible in the data, both gave valid replies |
| Retrying on rejection alone is dear | Third attempts cost 16,214 tokens for one more exact answer |

**What carries over, and what does not.**

| There | Here | Carries over? |
|---|---|---|
| The reader of MCL is a pretrained general model that must be taught each symbol in the prompt | The readers are our own rules and our own small network; a closed vocabulary is native to them and costs nothing to "teach" at run time | No. Its main cost finding does not apply, and its surface (operators in text, legends) is not needed |
| L0, L1, L2 | What is fixed for everyone; what a mind is given; what a mind returns | Yes, exactly. It is decision 28 |
| The host keeps authority; data is never a command | A mind proposes, the engine disposes; what is heard is data | Yes; already a rule here |
| Reply with the id of a known record, the host resolves it | A mind's answer points at records of its own context instead of restating them | Yes, and it is the centre of the design below |
| Ids, not positions; the answer must not change when the rows are reordered | The same, as a test | Yes |
| A dictionary has a version; a snapshot has a fingerprint | The legend has a version, written with every record and into the chronicle | Yes |
| Paired cases: change one fact, the answer must change | The test method for the composer and the reader | Yes |
| A language for models still needs a decoder people can read | One line of text per message | Yes |
| A handoff carries source, revision, uncertainty and what is unresolved | A message carries who it is from, how they know, how sure, and what was not understood | Yes |

So the answer to the owner's question is: yes, ours looks completely different on the surface, and it should, because nothing here has to be taught through a prompt. The three channels, the references, the versioned legend and the way of testing are the same.

## 7. MCL, proposed

### 7.1 Three channels

| Channel | Holds | Who makes it |
|---|---|---|
| **L0, the legend** | The closed vocabularies and their signatures: acts, concepts with the roles each takes and needs, attributes, operators. One version number | Fixed for a build of the game; in the tables of lingua and in the weights of the network |
| **L1, the context** | A numbered table of records: the person, whom they face, who and what is near, memories recalled for the moment (each with its source and sureness), what was just heard as the reader gave it (with any part not understood), open offers, promises and questions, and the person's own needs and feelings | The engine, for one decision of one mind |
| **L2, the answer** | A short list of operations (decision 28). One of them is `say`: an act, a proposition whose arguments point at records of L1 or are plain numbers, and a manner | The mind: rules today, the network as decision 41 asks |

```
L1  #1 self P12 baker         #2 facing P0 stranger        #3 thing kind:bread n:4 holder:#1
    #4 heard from:#2 ask(amount cost(theme:#3))
    #5 memory steal(agent:P15 theme:kind(flour)) via:told(P9) sure:60
L2  say to:#2 answer cost(theme:#3 amount:coins(3)) manner:curt
    say to:#2 warn about:#5 certainty:heard
```

The composer receives the `say` with the records it points at and returns text. Manner is where decision 41 enters the wording: a rattled speaker's message is the same proposition with a manner that makes it shorter or broken.

### 7.2 The proposition

A message is a small table of numbered nodes; a node refers to others by number. This keeps what makes the frame good (comparable, hashable, one line of text, no pointers) and removes its limits.

| Layer | Holds | Closed sets (first size) |
|---|---|---|
| Act | what is being done by speaking, by whom, to whom, and how firmly | the 16 acts and about 12 more (order, permit, forbid, advise, complain, praise, comfort, confirm, deny, introduce, report, correct, and "not understood"); certainty and source (saw, was told by X, inferred) |
| Proposition | events and states with their roles | concepts for predicates in one inventory for the whole game, with a signature each. Roles from a shared set of about 14: agent, patient, theme, recipient, source, goal, place, time, instrument, cause, purpose, amount, quality, topic |
| Attributes of an event | when and how it holds | time relative to the moment of speech (before, at, after) and a day if known; aspect (state, ongoing, done, habit); polarity; modality (may, can, must, should, intends) |
| Operators | propositions about propositions | not, and, or, if (open, unlikely, contrary to fact), because, so that, before, after, while; says, believes, knows, wants, asks whether, asks for a role |
| Entities | who and what | a reference to a record of the context; else a world id; else a description: a kind, a quantity, properties, and whether the hearer is expected to know it; the speaker and the addressee |
| Discourse | how it is presented | what is in focus; what was already given |
| Manner | how it is said, never what | register; brevity; broken or whole |

Rules it must keep:

1. **One meaning, one form.** Two sentences that mean the same give the same table after ordering, so memory can compare them.
2. **Less known is the same shape with vaguer parts**, as with the frame's ladders.
3. **What was said is not thereby so.** The act stands apart from the proposition; belief stays in memory with its holder and source.
4. **Text and bytes.** One line of text per message that parses back, and a compact byte form; both total and deterministic.
5. **Integers only**, no maps with unordered iteration, a small bound on the size of a message.
6. **A part may be marked "not understood"** with its span of the text, so that a half-read sentence can still be used and asked about.
7. **References are ids, never positions**, and a decision must not change when the records of the context are given in another order.

### 7.3 Replacing what exists

| Today | Becomes |
|---|---|
| `Frame`, used in dozens of files across `know`, `overmind`, `talk`, `phrase`, `chronicle`, `town` and `app-game` | MCL everywhere (the owner's answer 2). A frame is one event with up to five roles and no act, so every frame converts; the work is the callers. Done crate by crate behind a conversion, then the frame is deleted |
| `Mode::Wants`, `Asks`, `Maybe`, `Not` | operators and attributes |
| `english::Utterance` and `Content` | the clause plan of the English language module (section 8); the determiner and pronoun stay there, the referent goes to MCL |
| `StateKey` and value | a state: has(holder, kind, amount) |
| `town::admit::Claim` | read from the message; no longer passed beside it |
| `english::Act`, `talk::Act` | one set of acts |
| `overmind::Op` and its record | L2; the record of a decision is L1 and L2 with the legend's version |

### 7.4 Specification, version 1 (stage 1, 2026-12-15)

Written for packets 1L4 to 1L9 of the master plan. It is what 2L1 builds; changes after the owner reads it raise the legend's version.

**The legend: acts (1L4).** 37 acts in six groups. "Asserts" means the speaker puts the proposition forward as so; "asks" means it is put as open; "commits" means the speaker binds themself.

| Group | Acts | What the act does to its proposition |
|---|---|---|
| Social | Greet, Farewell, Thank, Apologise, Introduce, Praise, Comfort, Tease, Insult, Exclaim | none asserted; Introduce asserts a name; Praise, Tease and Insult assert a quality of the addressee or a third |
| Information | Assert, Report, Confirm, Deny, Correct, Warn, Announce, Doubt | Assert and Announce assert; Report asserts that a source said it (the proposition sits under `says`); Confirm and Deny assert or deny a proposition already in the context; Correct replaces one; Warn asserts a danger to the addressee; Doubt marks one as not believed |
| Questions | AskWh, AskIf, Clarify | AskWh asks for one role, marked `asked`; AskIf asks whether; Clarify asks what a part not understood meant |
| Directive | Request, Order, Permit, Forbid, Advise, Invite, Dismiss, Threaten, Insist | the proposition is an action of the addressee; Order and Forbid carry authority, Request and Advise do not; Threaten asserts a consequence under `if not`; Insist repeats an earlier directive |
| Commissive | Offer, Promise, Propose, Accept, Refuse, Cancel | Offer and Promise commit the speaker; Propose puts a joint action; Accept and Refuse answer an offer, request or proposal in the context; Cancel withdraws the speaker's own |
| Meta | NotUnderstood | the reader's act for a line it could not read at all |

They join the 16 acts of `english::Act` and the 28 of `talk::Act` (DontKnow becomes certainty `DontKnow` on an Assert; Gossip becomes Report; Vouch becomes Assert of trust; Console becomes Comfort; AskToJoin becomes Invite; TakeLeave becomes Farewell; Give is an operation, not an act) and the acts listed in overmind.md section 3 (Suggest is Propose, Recommend is Advise, Explain is Assert with `because`, Describe is Assert, Assign and Delegate are Order, Verify is AskIf, Recall and Retell are Report). The nine further acts of that section are placed in the table below; none needs a row of the legend, because each is one of the acts above or a meaning the legend already holds (the events Buy, Sell, Lie and Believe).

| Overmind act | Placed as | What it asserts, asks or commits | Certainty and source |
|---|---|---|---|
| Buy | Offer of the event Buy, the speaker as agent; a request for a sale is Request of Sell, the addressee as agent | commits the speaker to pay the amount for the thing; the payment is the deed `pay` | Sure; as the speaker has it |
| Sell | Offer of the event Sell, the speaker as agent | commits the speaker to give the thing for the amount; the handing over is the deed `sell` | Sure; as the speaker has it |
| Negotiate | Propose, its proposition an exchange with an amount; a counter-offer is a second Propose; Accept or Refuse ends it | puts a joint trade with a price to the addressee and asks for an answer | as the speaker has it |
| Complain | Assert of a deed or a quality of the addressee or a third person as Bad; a request for a remedy is Request | asserts a fault; the speaker's displeasure is a feeling in `feel`, not in the message | Sure; Saw or Did |
| Inform | Assert | asserts a proposition as so; the source says whether it was seen, told or inferred | Sure; as the speaker has it |
| Believe | Assert with certainty Think | asserts the proposition as held, not as sure | Think; as the speaker has it |
| Lie | Assert of a proposition the speaker holds false | asserts what the speaker holds false; the falsity is in the speaker's memory, the intent to deceive is the mind's sincerity (`town::admit::Intent::Deceive`), recorded beside the `say` and not in the message | Sure; the source claimed |
| Conceal | Deny when the proposition is asked about; `silent` with the reason unwilling when it is not | denies or withholds what the speaker holds true; sincerity Deceive, as for Lie | Sure; as the speaker has it |
| Exaggerate | Assert of an amount or a quality beyond what the speaker holds; sincerity Figurative (`town::admit::Intent::Figurative`) | asserts a larger amount or a stronger quality than held | Sure; as the speaker has it |

With these, the 42 acts of overmind.md section 3 are all placed.

Every act carries **certainty** (Sure, Think, Heard, Guess, DontKnow) and **source** (Saw, Did, Told(entity), Inferred, Rumour, None).

**The legend: concepts (1L5).** One inventory, in [mcl-legend.tsv](mcl-legend.tsv): 525 concepts in 13 classes (158 events, 139 qualities, 86 things, 29 times, 29 places, 23 kinds of person, 17 trades, 16 feelings, 7 animals, 6 skills, 6 needs, 5 materials, 4 parts of a relation; counted 2026-12-23). A village is a word of Town. Each row names the codes it joins (the English concept, the frame's verb, the kind of thing, place, trade or feeling). An event's signature lists the roles it needs and, in brackets, those it may take; a role written `a|b` needs one of the two. The English verbs "work" and "help" are the events Labour and Aid, so that the nouns Work and Help stay things. Every one of the 115 English concepts, the 20 verbs, the 22 kinds of thing, the 12 items, the 8 kinds of place, the 16 trades, the 16 feelings and the 5 needs has its row.

**Roles.** 15: agent, patient, theme, recipient, source, goal, place, time, instrument, cause, purpose, amount, quality, topic, until. `topic` holds a proposition (what is told, known, asked); `Know` may also hold an entity there, a person or a thing one knows ("Do you know the baker?", decision 55, 2026-12-17). `until` (added 2026-12-17, packet 6L8) holds a time node, as `time` does, and is allowed on every event: the time the event lasts to ("Can I borrow your axe until tomorrow?"). It is appended to the canonical order, so no older code or byte changes.

**Attributes of an event (1L6).** Tense relative to the moment of speech: Past, Present, Future, with a day when known. Aspect: State, Ongoing, Done, Habit. Polarity: yes or no. Modality: None, May, Can, Must, Should, Intend.

**Operators (1L6).** Each takes propositions and gives a proposition:

| Operator | Arguments | Worked line |
|---|---|---|
| Not | 1 | "The bakery is not open." |
| And, Or | 2 to 4 | "I need flour and salt." / "Bread or a meal?" |
| If | condition, consequence; kind Open, Unlikely or Counterfactual | "If you bring wood, I will pay." / "If I were you, I would wait." / "Had I known, I would have come." |
| Because | effect, cause | "The road is closed because the bridge fell." |
| SoThat | action, purpose | "I came so that I could buy bread." |
| Before, After, While | 2 | "Come before night." / "I will sleep after I eat bread." / "I am sleeping while the smith works." |
| Says, Believes, Knows, Wants | holder, proposition | "Mara says the smith left." / "I think he lied." / "I know the inn is shut." / "The smith wants to buy flour." |
| AsksWhether, AsksFor(role) | holder, proposition | "He asked whether you were coming." / "The smith asks where the inn is." |

**Additions decided for the B2 constructions (2026-12-17, packet 6L1 group b; built the same day, commit dcfd65a, except as noted).** Each is appended (the operators take byte codes 32 to 38, above the codes 16 to 31 that `AsksFor` and its roles keep; the aspect is code 5, after `Habit`), so older messages keep their bytes. Not built: the composer's side of `Rel` (the clause plan's `relative` field is never written), "I had the smith repair the roof.", the "However," form of `Although`. The composer and the reader gain them together, as every construction: the reader accepts a reading only when the composer says it back.

| Addition | Arguments | Worked line | Composer | Reader |
|---|---|---|---|---|
| Op `Rel` | main, relative | "The smith, who lives by the river, is away." / "This is the road that leads to the farm." / "This is the town where I was born." | the relative's event shares one node with the main clause; that node's noun group is followed by "who" (a person), "where" (a place role), else "that"; between commas when the shared node is a name or a given person | the three forms back to `Rel` |
| Op `Although` | fact, fact against it | "Even though it is late, I will work." | "even though"; two sentences joined by "However," when the message is two sentences | "even though", "although", "however" |
| Op `Result` | cause, result | "The road was so wet that we turned back." | the quality of the cause clause gets "so", the result follows "that" | "so ... that" |
| Op `InCase` | action, possible event | "Take a rope in case the road is wet." | "in case" | "in case" |
| Op `AsIf` | event, unreal comparison | "He talks as if he knew the mayor." | "as if", the second clause backshifted as an unreal condition is | "as if", "as though" |
| Op `Wishes` | holder, proposition | "I wish I had more coins." | the proposition backshifted ("had", "had come") | "wish" with a past |
| Op `Causes` | holder, proposition | "I had the roof repaired." / "I had the smith repair the roof." | "have" with the participle (the proposition's agent unknown) or the bare verb | the two forms |
| Aspect `DoneOngoing` | (an aspect) | "I have been walking since dawn." / "I had been waiting for an hour." | perfect and progressive together | "have/had been" with "-ing" |
| Act `AskIf` with certainty `Guess` (the legend has no `Likely`; `Think` already means something for `AskIf`) | (a message) | "The bridge was built last year, wasn't it?" | the statement and a tag from its verb group | a tag at the end |

**Worked lines (1L6).** Each line is written as in [mcl-examples.txt](mcl-examples.txt): the English, its message, and what was decided. Each message is valid by the grammar below and in canonical form (checked by `scripts/mcl-check.py`). An operator carries no tense, so a reported asking or wanting is given in the present. Read with these lines: the first argument of After and While is the later event, as the first argument of Because is the effect.

```
en: I will sleep after I eat bread.
mcl: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op After n1 n3 | n1 Ev Sleep agent:n2 t:fut | n2 En speaker | n3 Ev Eat agent:n2 theme:n4 t:fut | n4 En D Bread
note: After with two events of the speaker; the later event is first.

en: I am sleeping while the smith works.
mcl: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op While n1 n3 | n1 Ev Sleep agent:n2 t:now a:ong | n2 En speaker | n3 Ev Labour agent:n4 t:now a:ong | n4 En D Smith given
note: both events hold at the moment of speech; no time word is needed.

en: I know the inn is shut.
mcl: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op Knows n1 n2 | n1 En speaker | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Inn given | n4 En D Shut
note: holder first; "shut" is a quality, held as a description (section 15, amendment 3).

en: The smith wants to buy flour.
mcl: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En D Smith given | n2 Ev Buy agent:n1 theme:n3 t:fut | n3 En D Flour
note: holder first; the wanted event is future and its agent is the holder, a node reached twice.

en: The smith asks where the inn is.
mcl: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op AsksFor.place n1 n2 | n1 En D Smith given | n2 Ev Be theme:n3 place:n4 t:now a:state | n3 En D Inn given | n4 En unknown
note: holder first; the asked role is `unknown` in its proposition, as in AskWh's `asked` (which only AskWh may hold).

en: I ate bread yesterday.
mcl: mcl1 Assert sp:speaker ad:addressee c:Sure s:Did | n0 Ev Eat agent:n1 theme:n2 t:past@-1 a:done | n1 En speaker | n2 En D Bread
note: time: a day relative to today (-1); the other tenses read alike (now, fut without a day).

en: I am working now.
mcl: mcl1 Assert sp:speaker ad:addressee c:Sure s:Did | n0 Ev Labour agent:n1 t:now a:ong | n1 En speaker
note: aspect: ongoing. The other aspects are state, done and habit.

en: I did not eat the bread.
mcl: mcl1 Assert sp:speaker ad:addressee c:Sure s:Did | n0 Ev Eat agent:n1 theme:n2 t:past a:done neg | n1 En speaker | n2 En D Bread given
note: polarity: the event is negated ("neg"), not the operator Not. Attributes are written in the order t, a, m, neg.

en: You must pay the baker three coins.
mcl: mcl1 Order sp:speaker ad:addressee c:Sure s:None | n0 Ev Pay agent:n1 recipient:n2 amount:n3 t:now m:must | n1 En addressee | n2 En D Baker given | n3 Nu 3c
note: modality: must, with the act Order because the line is a command; may, can, should and intend read alike.

**Entities (1L7).** An entity is, from most to least known: a record of the context (`#n`); a world id (person `P`, place `L`, thing `T`, with a number); a description (a concept of class person, trade, thing, place or animal, with an amount, up to three qualities, a holder, and whether the hearer is expected to know it: Given or New); `speaker`; `addressee`; `unknown`; `asked` (the role a question asks for). A number is a node of its own: a count, or coins.

**Ladders of knowing less (1L7).** Each step keeps the shape and makes one part vaguer; blurring never adds:

| Part | Steps |
|---|---|
| Person | speaker, addressee, a name or a world id → description by trade or kind and sex → "a person" → unknown |
| Place | world id → description by kind of place → "a place" → unknown |
| Animal | a kind with or without an amount ("two deer", "a deer") → "some animal" → unknown |
| Thing | world id → kind with amount → kind → class (food, tool, goods) → unknown |
| Time | day and hour → day → before, now or after → unknown |
| Amount | exact → about (rounded to 5, 10, 50) → some → unknown |
| Event | concept → its class (an event, a deed against someone, a trade) → unknown |
| Source | Saw or Did → Told(person) → Told(someone) → Rumour |

**The message.** A header and a table of nodes:

- Header: act; speaker and addressee (a world id, `speaker`, `addressee`, `unknown` or a name, not a description); certainty; source; the root node is `n0`. The legend version is carried by the byte form, not spelled in the text (section 15, item 8).
- Nodes, at most 32, depth at most 6: `Ev` (an event: concept, roles to nodes, attributes), `Op` (an operator and its argument nodes), `En` (an entity), `Nu` (a number, `Nu 3` or `Nu 3c` for coins), `Nx` (a part not understood: the span of the text as start and length in bytes).
- Manner is not in the message; it rides on the `say` operation of the answer (7.1), because it is how a mind chooses to speak, not what is meant.

**Canonical form.** Nodes are numbered by a walk from the root in which an event's roles go in the order of the role list above and an operator's arguments in their order; for And and Or, arguments are first sorted by their own canonical text. A node reached twice keeps its first number. Two messages are equal when their canonical forms are equal.

**The text form (1L9).** One line, total in both directions:

```
message    = "mcl1 " act " sp:" simple " ad:" simple " c:" certainty " s:" source " | " node *(" | " node) [" | names " names]
node       = "n" num " " ( event / op / "En " entity / number / notread )
event      = "Ev " concept *(" " ( role ":n" num / attr ))
attr       = "t:" tense ["@" day] / "a:" aspect / "m:" modality / "neg"
tense      = "past" / "now" / "fut"
aspect     = "state" / "ong" / "done" / "hab"
modality   = "may" / "can" / "must" / "should" / "intend"
day        = ["-"] num
op         = "Op " opname *(" n" num)
opname     = "Not" / "And" / "Or" / "If.open" / "If.unlikely" / "If.counter" / "Because" / "SoThat" / "Before" / "After" / "While" / "Says" / "Believes" / "Knows" / "Wants" / "AsksWhether" / "AsksFor." role
entity     = simple / "D " concept *(" " desc)
desc       = "x" num / "q:" concept / "of:n" num / "given"
simple     = "speaker" / "addressee" / "unknown" / "asked" / "#" num / "name:" num / ("P" / "L" / "T") num
number     = "Nu " num ["c"]
notread    = "Nx " num "+" num
names      = name *("," name)
name       = UPPER *23( LOWER / "'" )
act        = "Greet" / "Farewell" / "Thank" / "Apologise" / "Introduce" / "Praise" / "Comfort" / "Tease" / "Insult" / "Exclaim" / "Assert" / "Report" / "Confirm" / "Deny" / "Correct" / "Warn" / "Announce" / "Doubt" / "AskWh" / "AskIf" / "Clarify" / "Request" / "Order" / "Permit" / "Forbid" / "Advise" / "Invite" / "Dismiss" / "Threaten" / "Insist" / "Offer" / "Promise" / "Propose" / "Accept" / "Refuse" / "Cancel" / "NotUnderstood"
certainty  = "Sure" / "Think" / "Heard" / "Guess" / "DontKnow"
source     = "Saw" / "Did" / "Inferred" / "Rumour" / "None" / "Told(" simple ")"
role       = "agent" / "patient" / "theme" / "recipient" / "source" / "goal" / "place" / "time" / "instrument" / "cause" / "purpose" / "amount" / "quality" / "topic"
concept    = the name in column 1 of a row of docs/mcl-legend.tsv (283 names, legend version 2)
num        = DIGIT *DIGIT
UPPER      = "A" / "B" / "C" / "D" / "E" / "F" / "G" / "H" / "I" / "J" / "K" / "L" / "M" / "N" / "O" / "P" / "Q" / "R" / "S" / "T" / "U" / "V" / "W" / "X" / "Y" / "Z"
LOWER      = "a" / "b" / "c" / "d" / "e" / "f" / "g" / "h" / "i" / "j" / "k" / "l" / "m" / "n" / "o" / "p" / "q" / "r" / "s" / "t" / "u" / "v" / "w" / "x" / "y" / "z"
DIGIT      = "0" / "1" / "2" / "3" / "4" / "5" / "6" / "7" / "8" / "9"
```

**Terminals and bounds (1L9).** `act` is the 37 names of `Act` in `crates/lingua/src/mcl/mod.rs` (the six groups of the legend above); `role` is the 14 names of `Role` (`mod.rs`); `opname` is the 16 names of `op_name` in `text.rs`, with `AsksFor.` and one of the 14 roles; `concept` is the 283 names of `docs/mcl-legend.tsv` (`legend.rs`, `table.rs`). A number is digits only, with no sign and no space. A node number, `#k`, `name:k` and an operator argument fit a byte (0 to 255); `x` and the start and length of `Nx` fit 16 bits; `Nu` fits 32 bits; a day is a signed 16-bit integer, written with `-` and never `+`. The parser reads the header as six space-separated words and refuses a description there, so `sp:`, `ad:` and `Told(...)` take a `simple` entity.

**What changed from the grammar above (1L9).** (a) The header's speaker, addressee and `Told` take `simple`, not any entity: a description has spaces, and validity also refuses `asked` there. (b) The amendments of section 15 are in: the names segment (item 4), `If.open`, `If.unlikely`, `If.counter` and `AsksFor.<role>` (item 1), and the attributes t, a, m, neg (item 7). Items 2 and 3 (time and place as adjuncts; the classes of a description) are validity rules, not spelling. (c) An event's roles and attributes, and a description's parts, are read in any order, as the parser reads them; the canonical spelling (above) puts roles in the order of the role list, then t, a, m, neg, and a description's x, q, of, given. (d) Node segments may come in any order; their numbers must run n0 to n(k-1), each once. (e) Every symbol now has a production or a terminal; `ent`, `certainty`, `source`, `concept`, `role`, `opname`, `num`, `day` and `act` had none before.

**Legend version (1L9).** The grammar is for legend version 2: the 283 rows of `docs/mcl-legend.tsv` and `VERSION = 2` in `mod.rs`. The legend had no version line, so its header line now carries it as a fifth cell, `legend version 2`. Every reader skips the first line (`tests.rs` and `scripts/mcl-check.py` both start at the second), so a line above the header would have shifted their rows. The text form does not spell the version: its tag `mcl1` names the grammar (section 15, item 8). The text form is read against version 2, and the byte form carries the version.

Node `n0` is the root. Example, "Mara says the smith took my axe yesterday", as Report by the speaker:

```
mcl1 Report sp:speaker ad:addressee c:Heard s:Told(P4) | n0 Op Says n1 n2 | n1 En P4 | n2 Ev Take agent:n3 theme:n4 source:n5 t:past@-1 a:done | n3 En D Smith given | n4 En D Axe of:n5 given | n5 En speaker
```

**The byte form (1L9).** Little-endian: version (2 bytes), act, certainty, source tag (1 byte each) and its entity, speaker and addressee, node count (1 byte), then each node as a tag byte and its fields, numbers as unsigned variable-length integers (7 bits a byte). Decoding a byte form and spelling it as text gives exactly the canonical text; a byte string that does not decode to a valid message is refused.

**Validity.** A message is valid when every node is reached from the root, every reference points forward to an existing node or back to an ancestor's sibling (no cycles), every event has the roles its signature needs (a needed role may be `unknown` or `asked`), only AskWh has an `asked` entity and has exactly one, a role holds a node of the class its signature allows, and it is within the bounds of size.

**The context (1L8).** For one decision of one person, a numbered list of records, built by the engine (overmind.md section 13.1 lists what each decision is given today; its inputs have a record here, except the two open ones named after the table):

| Record | Fields |
|---|---|
| `self` | the person: id, trade, place, what they hold, their five traits |
| `facing` | the person spoken with or the target: id or description, familiarity |
| `near` | a person within hearing: id or description, free or busy, distance |
| `thing` | a thing at hand or asked about: entity, amount, holder, price if quoted |
| `place` | the place stood in or named: entity, kind, keeper, open or shut |
| `heard` | a line just heard: from whom, the message as the reader gave it (with parts not understood), clarity, whether addressed |
| `memory` | a memory recalled for the moment: a proposition, its source, sureness 0 to 100, day |
| `relation` | to one person: liking, trust, familiarity, respect, resentment, obligation, reliability, suspicion |
| `open` | an open offer, request, question, promise, pledge or loan: its proposition, who to whom, since when |
| `need` | one of the needs and how hard it presses, 0 to 100 |
| `feeling` | one of the 16 feelings and its strength; tension's three parts |
| `now` | time of day, day, season; silence since the person's last line; cooldown left |
| `candidate` | a line the rules propose: its motive, urgency, relevance and cost, as a message |
| `drives` | the person's own weight of each of the five drives (safety, food, belonging, regard, curiosity), 0 to 100: how much each counts for this person |
| `draw` | the seeded roll of one weighing: 64 bits drawn from the seed, the person, the weighing and the moment |
| `affect` | when feelings are on: valence (-100 to 100), arousal (0 to 100), control (-100 to 100), and the two strongest of the 16 channels |
| `willing` | the person's own willingness to talk toward the speaker, 0 to 100, before the network adds its points |
| `competence` | toward the target: the thing the line is about, and whether the person believes the target has it (has, lacks, believed to know and trusted, or unknown) |
| `society` | the moment as the rules see it: the locality's mood, 0 to 100; who else heard the move and whether only overheard; the speaker's rank, 0 to 100; the town's view of the speaker, -50 to 50; whether the person has met the speaker; whether the speaker kept them waiting |
| `prompt` | the frame that prompted a weighing: the event as a message, and whether it names the person or one of their own |

The last seven records are the inputs of overmind.md 13.1 that had none (audit of stage 1, R6); their fields are in the table above, and their code today in the table below.

A context has at most 64 records. Its fingerprint hashes the records sorted by their content, so that the order they are given in changes nothing.

Where the seven come from today (1L8, 2026-12-15; each place read in the code):

| Record | From today (file:function) | Used by (file:function) |
|---|---|---|
| `drives` | `crates/town/src/drive.rs:Vector::of`, set for each person in `crates/town/src/lib.rs:Life::new` | `crates/town/src/intent.rs:Rules::score` (`w.vector.weight`), through `Weighing.vector` built in `crates/town/src/lib.rs:weigh_claim` |
| `draw` | `crates/town/src/lib.rs:weigh_claim` (`roll: draw(self.seed, stream::TALK, ...)`) | `crates/town/src/intent.rs:Rules::score` (`w.roll`) |
| `affect` | `crates/overmind/src/society.rs:affect_of` (fields of `crates/overmind/src/affect.rs:Affect`), called in `crates/town/src/lib.rs:weigh_claim` | `crates/town/src/minds.rs:feel_features` |
| `willing` | `crates/town/src/reply.rs:willing_toward` (base `reply.rs:willing`, from `crates/overmind/src/society.rs:willing_to_talk`, 60 when unknown) | `SpeakFeatures.willing` in `crates/town/src/speech.rs:engage` |
| `competence` | `crates/town/src/motive.rs:features`: `believed` (`motive.rs:believed`) for the sign, `knows_and_trusted` (`motive.rs:knows_and_trusted`) for the half step | the `COMPETENCE` feature of the candidate's head in `crates/mind/src/heads.rs` |
| `society` | `crates/overmind/src/society.rs:situation`, which builds the `Situation` (`society.rs:Situation`) | `Policy::decide` in `crates/overmind/src/lib.rs` (`rules::aftermath` for the reaction) |
| `prompt` | `crates/town/src/lib.rs:weigh_claim` (`frame: f` from `crates/know/src/claim.rs:view`; `own` from `crates/know/src/rules.rs:concerns`); as a message, `crates/lingua/src/mcl/frame_conv.rs:from_frame` | `Weighing.frame` and `Weighing.own` in `crates/town/src/intent.rs` |

Two inputs that overmind.md 13.1 does not list are read by the same decisions and have no record: the lean of each person toward each intent kind (`Vector.bias`, read by `Rules::score`), and the five drives' pressure (`crates/town/src/drive.rs:pressure`, from tension, health, trouble, stores, friends, standing and beliefs; the `need` record holds the needs, not the drives). They are open: 13.1 should name them, and a record for each is not added here, since they are not among the seven.

Recount (1L8, 2026-12-15): the 15 variants of `Op` (`crates/overmind/src/op.rs`) each have a place in the answer table above: Say, Tell and Rumour under `say`, Tense under `feel`, End under `leave` and `end`, Believe, Remember, Relate, Give, Pay, Use, Practise, Wound, Take and Store under their own names. That is 15 of 15. The inputs of 13.1 that had no record are the seven above, each now placed. Still open and not added: the five drives' pressure and the lean toward each intent kind (named above), and, in the reply row, the reader's confidence per reading and the unsupported parts of a line, which `heard` holds only as clarity and `Nx` spans (not checked field by field).

**The answer (1L8).** A list of at most 12 operations, each pointing at records by number:

| Operation | Arguments | Replaces |
|---|---|---|
| `say` | to (a record or "all near"), a message, manner (register: plain, warm, curt, polite; brevity 0 to 3; broken; cut off), delay in game seconds | speech plans, `Op::Say`, `Op::Tell`, `Op::Rumour` (a Report with source Rumour) |
| `silent` | the reason (busy, cooling, not addressed, unwilling, not understood) | silence without a reason |
| `hold` | minutes, at most 1 | the floor head's hold |
| `believe`, `doubt`, `remember` | a proposition or a record; a change of sureness | `Op::Believe`, `Op::Remember` |
| `relate` | a person, a part of the relation, a change | `Op::Relate` |
| `feel` | a feeling, a change | `Op::Tense` |
| `intend` | one of the 8 intent kinds, with a proposition | the weighing's choice |
| `give`, `pay`, `sell`, `lend`, `take`, `store`, `use`, `practise`, `wound` | records of person, thing and amount | the deeds and the other operations |
| `promise`, `pledge`, `cancel` | a proposition, to whom | the reply's deed Promise and Support, commitments |
| `leave`, `end` | | the deed Leave, `Op::End` |

The engine checks every operation as it does today: a mind proposes, the engine disposes. The record of a decision is the context's fingerprint, the answer and the legend's version.

**Worked examples (1L10).** 60 corpus lines (all 24 grammar lines of the baseline) and 20 answers with their context are in [mcl-examples.txt](mcl-examples.txt), each checked by `scripts/mcl-check.py` and in canonical form; the amendments they needed are in section 15.

## 8. Two levels, and a language as a module

```
            MCL            language-free     what is meant, tied to the context
             ▲ ▼
        clause plan        per language      who is subject, which tense, which construction
             ▲ ▼
           words           per language      forms, order, spelling
```

- **The clause plan** is the language's own abstract syntax: a predicate word with its arguments by grammatical function and the features of the verb group. It is where the brief's constructions live.
- A language is a **Rust module of constant tables** behind one trait, compiled with the game: a core crate reads no files and nothing comes from outside, so the brief's folder of YAML and binary package are not used. The trait speaks only MCL and text; `Det`, pronoun codes and every other English notion move inside the English module.
- **A second, tiny language early** is the only honest test that the engine is not an English compiler. The owner has said the language alone for now; this stays a question.

### 8.1 The English clause plan, specified (packet 1L11, 2026-12-15)

**The trait of a language.** Only MCL, the plan and text cross it:

```rust
pub trait Language {
    type Plan;
    fn plan(&self, m: &Message, cx: &Context, manner: Manner) -> Option<Self::Plan>; // MCL to a clause plan
    fn words(&self, p: &Self::Plan) -> String;                                      // the plan to text
    fn read(&self, text: &str, cx: &Context) -> Vec<(Self::Plan, Span)>;            // text to plans, one per sentence or reading
    fn meaning(&self, p: &Self::Plan, cx: &Context) -> Message;                     // a plan back to MCL
}
```

**The English plan.** A clause: a type (statement, yes-no question, wh-question with the role asked, command, exclamation); a subject and complements by grammatical function (subject, object, second object, complement, prepositional complements with their preposition); a verb group; adjuncts (time, place, manner, reason); and joined or embedded clauses (coordination with and, but, or, so; subordination with a conjunction; a relative clause on a noun group; a "that", "whether" or question-word clause as an argument). A noun group: determiner, up to three adjectives, the noun, an "of" phrase or a possessive, number, a quantity, or a pronoun chosen from the context (person, number, case). Determiners, pronouns and prepositions live here and nowhere else.

**The verb group.** From the event's attributes and modality: tense (past, present, future by "will"), perfect, progressive, passive, a modal (can, could, may, might, must, should, would), negation, and "do" where a question or negation needs it. Every combination English allows is composed; those it does not (a progressive of a stative verb such as "know") are refused by a table of verb classes.

**Word forms.** Regular forms by rule (plural, third person, past, participle, "-ing", comparative, superlative, with doubling and "y" to "i"), irregular ones listed (about 180 verbs, 40 nouns, 10 adjectives). The reader turns a form into a lemma with features, several candidates where a form is ambiguous ("read", "cut", "left").

**Constructions by stage.** The 281 rows of the catalogue (`languages/en/catalogue/`), of two kinds. The 228 rows of levels A1 to C2: A1 (31 rows) and A2 (36) are composed in 4L3 to 4L7 and read in 5L1 to 5L4; B1 (49), with its clauses, conditionals and passives, in 4L8 and 5L2 to 5L5; B2 (46) in 6L1; C1 (39) and C2 (27) in 6L2. The 53 rows of level FAM, formula families for acts, certainty and source: the 32 act families (greet, farewell, thank, apologise, accept, refuse, request, offer, each in plain, warm, curt and polite) are written in 4L9 (register) and read in 5L4 (politeness to manner); the 14 certainty families (think 2, guess 4, heard 4, dontknow 4) and the 3 tails (I think, I guess, I am not sure) are written in 4L9 (hedging) and read in 5L4 (hedges to certainty); the 4 source families (saw, told, rumour, inferred) are written in 4L9 (source) and read in 5L4 (reported speech with its source). Each packet marks its rows written and read in the table.

### 8.2 A person's language profile (6L3, 6L4)

`mcl/profile.rs` holds `Profile`: the level of understanding and of speaking (`Level` A1 to C2), the vocabulary and the accuracy in per mille, the wordiness (0 terse, 1 plain, 2 wordy), the depth of embedding (1 to 3) and the person's own seed. `Profile::default()` is the full speaker (C2 both ways, accuracy 1000, depth 3, which at C2 is no limit) and changes no line; `Profile::at(level)` is a typical speaker of a level.

**Levels.** `level_of(message)` is the highest level of what the message holds. Each level is the `level` column of the catalogue (`languages/en/catalogue/`): a past or future A2, an ongoing aspect A2 (past continuous B1), a perfect B1 (past perfect B2), `Can` A1, `Must`, `Should`, `May`, `Intend` B1, `And` and `Or` A2, `Because` A2, `Wants` A2, `If(Open)`, `SoThat`, `Before`, `After`, `While`, `Says`, `Believes`, `Knows`, `AsksWhether`, `AsksFor` B1, `If(Unlikely)` and `If(Counter)` B2, a holder operator inside another operator B2. Where the TSV and the packet differed (`Can`, `Must`, `Because`, `Wants`, the continuous), the TSV was followed. `depth_of(message)` counts the operators on the deepest path (`Not` does not count; an event is 1).

**Simplifying.** `simplify(message, profile)` returns the message when it fits (level at or below the speaking level, depth within the profile's). Otherwise, in this order: a perfect above the level is dropped (a present perfect becomes a past), an ongoing aspect above the level is dropped, a modality above the level becomes the nearest at or below it or none, `If(Counter)` becomes `If(Unlikely)` and that `If(Open)`, then a holder operator deeper than the depth gives its inner clause alone (`Believes` as `Think`), and a joining operator deeper than the depth gives its clauses as separate messages. Meaning is lost, never added; a result that is not valid gives the message itself. A past tense above the level stays. The composer (`realize.rs`, `composed`) says each result and joins the texts with one space; a terse speaker says Polite and Warm as Plain, a wordy one Plain as Warm.

**Slips (6L4).** `constructions/errors.rs`: after the composition, `slip(text, profile, key)` makes at most one slip. With accuracy 1000 it makes none; otherwise a draw of the person's seed below the accuracy leaves the line whole, and above it one slip is chosen among those whose `up_to()` is at least the speaking level and that have a place in the text: agreement (A2: "goes" to "go", "is" to "are"), a dropped article (B1), tense (B1: "took" to "take"), an irregular past made regular (B1: "taked"), a preposition (B2: at, in, on swapped). C1 and C2 make none. So the rate is one minus the accuracy of the profile: A1 30 per cent, A2 20, B1 12, B2 6, C1 2.

**In the town.** `town/src/speech.rs`: a native speaker keeps the default, except a person whose trade is "newcomer" (B1); a non-native speaker gets A2 to C1, higher the more open; every person's seed is the id mixed with the world's seed. A heard line whose message is above the listener's understanding or depth is treated as a line not understood. The reader's tolerance of the slips (reading "He goed home.") is not yet built.

## 9. Who composes the sentence: rules or a small model

The owner's open question. What was found, from sources read on 2026-12-15 (the first two in their own text, in part; the rest as search summaries):

| Source | What it shows |
|---|---|
| [TinyStories](https://arxiv.org/abs/2305.07759) | Small networks can write fluent simple English if the text they learn from is simple. Scores out of ten on grammar and consistency rise with size: about 1 million parameters, poor (grammar 4 to 6, consistency 1 to 3); about 8 million, fair; about 28 million, good (grammar 9, consistency 8 to 9). Networks of one layer struggle to follow an instruction. Training took under thirty hours on one graphics processor. **The training text was written by a large outside model**, from about 1,500 basic words |
| [The E2E challenge in generating text from a meaning record](https://arxiv.org/abs/1901.07931) (62 systems) | Systems of rules and templates say every part of the record by construction. A plain learned generator has no control over whether every part was said, so most learned systems added a checker that tests the output for each part and ranks candidates by it. Learned systems scored high on naturalness; hand-built ones could beat them on overall quality. Names were handled by copying from the input |
| [Re-scoring by reading back](https://arxiv.org/pdf/2005.09123) | A generator's candidates can be ranked by parsing each back into the meaning and comparing it with the input |
| [Decoding held to a grammar](https://arxiv.org/html/2305.13971v6) | A model made to follow a grammar always gives well-formed output; whether it is the right output is a separate matter and is where small models fail |
| [Integer-only inference](https://arxiv.org/abs/2101.01321) | A transformer can be run without any floating point |
| [Façade](https://users.soe.ucsc.edu/~michaelm/tenurereview/publications/mateas-tidse2003.pdf) | The nearest game: typed free text mapped by hand-written rules onto about thirty acts. Its authors put misunderstanding at about 30 percent, and built the drama to go on regardless |
| Small models in games, 2024 to 2026 | Those reported are pretrained outside models of 0.36 to 8 billion parameters, run on a graphics processor: a thousand times larger than anything meant here, and outside this project's rules |

Set against this project:

| | Lingua's rules | A small model of our own |
|---|---|---|
| Says exactly the MCL | by construction | must be checked on every line: the reader reads the candidate back and it is kept only if the MCL is the same |
| Naturalness and variety | as rich as the constructions written | as rich as the text it learnt from |
| Where its English comes from | written by hand | one of: lingua's own output (then at best it copies lingua); text the owner writes; lines typed in play; text from outside (against decisions 24 and 26 as they stand) |
| Deterministic | yes | needs integer inference and greedy choice; shown possible elsewhere, to be built here |
| A new word or concept | a row in a table | training again |
| Tools | none | a trainer: our own on the processor, slow; or outside tools and a graphics processor, against decisions 24 and 28 as they stand |
| Needed in any case | yes: it is the reader, the fallback, and the maker of training pairs | no |

Three conclusions:

1. **It is not a choice between the two.** With text as the source of truth, a model cannot be the composer without lingua's reader as its gate and lingua's composer as its fallback. Lingua comes first in every case; a model is a layer that can be added and measured later.
2. **A model that learns only from lingua's output cannot be more natural than lingua.** Its worth depends on the question of where its English may come from, which is the owner's.
3. **The weakest measured link is reading, not composing.** The reader takes in 38 percent of what a B2/C1 writer types; the nearest game reported about 70. A small model may give more as a helper to the reader (ranking readings, mapping an unseen wording onto the nearest MCL, its output held to MCL's grammar) than as a composer. Lines typed in play are inside the sealed world and are the natural material for it.

A first experiment, to be written down with its predictions before it is run: the same reserved MCL messages composed by (a) the rules, (b) a model taught on the rules' output, and, if the owner allows other text, (c) a model taught on that. Measured by exact reading back, by paired cases in which one changed fact must change the sentence, by the owner choosing blind between two wordings, and by time per line. Prediction: (b) is not preferred over (a) and fails the gate on some lines.

### 9.1 The experiment, written before it is run (2026-12-16)

Written by packet 7L5 before any arm is run. Arms, measures, predictions, data and stopping rule are fixed here. A change made after a held-out result is a new experiment and is labelled as one. The defaults it rests on were decided on 2026-12-16 (FOUNDATION section 4, decisions 47 to 50): OD7 a small model's English comes only from lingua's output and lines typed in play; OD3 our own trainer on the processor, integer weights in play; OD8 the experiment decides the first use; OD2 the network decides among the answers the rules propose, and the rules check and fall back.

**The question.** Does a small model of our own, held to lingua's reader and to the rules as fallback, do better than the rules alone on exact read-back, form read, paired cases, the owner's blind choice and time per line? If it does, where should it enter first: the composer, or the reader's helper?

**Precondition.** The experiment runs on lingua as merged at the time, and only once arm A0 meets the round-trip gate of packet 5L9. If A0 is below that gate, the rules are repaired first and the experiment waits: a model is not compared against a broken reference.

**Arms.** Each arm changes one thing against A0. The model in A1 to A3 is one network: a small causal transformer of at most two layers, with at most 250,000 integer weights (about 250 KB at one byte each, so the shipped size stays under the 500,000 bytes of decision 38). Its exact architecture within that cap is 8L1's to choose, before any arm is run.

- **A0, rules only.** Lingua's composer, reader and fallback as they stand at the run. No model. This is the reference for every arm.
- **A1, rules and a small model as the reader's helper.** The composer is A0's. The reader keeps its readings for a typed line; the model ranks them, choosing only among readings the rules produce. A typed line with no reading is mapped to the nearest MCL message from the rules' list of messages, by the model's integer score over a fixed candidate list; the chosen MCL must have a valid signature, or the line stays unread.
- **A2, the model as composer, free.** For a reserved MCL message the model writes the English word by word: greedy choice on integer scores, at most 40 words. The reader reads the text back. It is kept only if it reads back to the same MCL; otherwise lingua's sentence for that MCL is used (the fallback). The reader is A0's.
- **A3, the model as composer among the rules' candidates.** The rules propose their candidate sentences for the MCL (their paraphrases and register variants). The model scores each by integer likelihood. The highest-scoring candidate that reads back to the same MCL is used; if none does, the rules' first candidate is used. This is OD2's form: the model decides among what the rules propose, the rules check and fall back.

Not run: a model trained on text from outside lingua (the arm (c) of the paragraph before 9.1). OD7's default excludes it; a change would need the owner's decision and would change decisions 24 and 26.

**Measures.** Each is an integer count, turned into a figure only at the end. The baseline column gives today's figure where one exists.

| # | Measure | Definition, and how it is computed | Source | Baseline |
|---|---|---|---|---|
| M1 | Exact read-back | Reserved MCL messages whose English reads back to the same MCL, out of N. Percent = exact times 100 over N, to one decimal. For A2 this is the raw model output, before fallback | the reserved-set run of 7L1, with the round-trip check of `lingua-bench` (`docs/bench/round-trip.txt`, "same N of M composed") | 0 of 75 (development set) |
| M2 | Same in content | As M1, but the reader's content equals the composed content (same included) | `docs/bench/round-trip.txt` ("same in content") | 3 of 75 |
| M3 | Form read | Reserved sentences read at confidence 50 or more, out of N | the 7L1 reserved report in the format of `docs/bench/read-corpus.txt` ("read N of M") | 81 of 120 (67.5 percent), development set |
| M4 | Unknown tokens | Unknown tokens times 1000 over all tokens of the reserved corpus, in per mille | the unknown-token report (`docs/bench/unknown-tokens.txt`, "per mille") | 13 per mille, development set |
| M5 | Paired cases | Passed of 40: one changed fact changes the sentence, reordered records change nothing. The 40 pairs are never in training | `cargo test -p lingua pairs_report` (line "PAIRS pass N/40") | 40 of 40 |
| M6 | Owner's blind choice | 30 pairs, each a reserved MCL message rendered by the arm and by A0, shown in an order drawn with seed 2026 without labels. The owner picks the better wording or a tie. Wins W, losses L, ties T, with W + L + T = 30. The arm is not disfavoured if W is at least L | the owner's marks on the blind sheet, to be made in 8L2 | none |
| M7 | Adequate replies | Exchanges of the 60-exchange sheet of 7L2 graded 4 or 5 on the 1 to 5 scale, out of 60 | the owner's grades of 7L2 | about 10 percent (chat analysis, another sheet) |
| M8 | Fallback rate | Model outputs not used (replaced by the rules' sentence, or discarded), out of model outputs. A2: fallbacks out of reserved messages. A3: messages where no candidate passed, out of messages. A1: readings the model could not map to valid MCL, out of lines it was asked about | the run of 8L2 | not applicable |
| M9 | Time per line | Total time of compose-and-read over the reserved set, divided by the number of lines, in microseconds, on the release build on the same processor as all arms | the release bench time, to be printed per line by 8L2 | about 1,270 microseconds for A0 (0.79 s for about 620 analyses and compositions, 7L4) |
| M10 | Repeatability | Outputs that differ between two runs with the same input and seed, out of the outputs compared | the same run twice | not applicable |

**Predictions.** Written now, before any run. A figure outside its range is a miss, and is reported as one. Ranges are the margin.

| Measure | A0 rules | A1 helper | A2 composer, free | A3 composer among candidates |
|---|---|---|---|---|
| M1 exact read-back | 90 to 100 percent (point 95) | 90 to 100 (point 96) | raw 50 to 85 (point 70); final, after fallback, 90 to 100 (point 95) | 95 to 100 (point 98) |
| M2 same in content | 95 to 100 (point 97) | A0 within 3 points | raw 60 to 90 (point 75) | A0 minus 3 to A0 |
| M3 form read | 75 to 85 percent (point 80) | A0 plus 3 to 8 points (point 84) | A0 within 2 points | A0 within 2 points |
| M4 unknown tokens | under 20 per mille (point 15) | A0 minus 0 to 5 | A0 within 2 | A0 within 2 |
| M5 paired cases | 39 to 40 of 40 (point 40) | 38 to 40 | raw 24 to 36 (point 30); final 36 to 40 (point 38) | 36 to 40 (point 39) |
| M6 wins / losses of 30 | reference | not compared (it changes readings, not wording) | W 4 to 10 (point 7); L 14 to 22 (point 18) | W 6 to 13 (point 9); L 12 to 20 (point 16) |
| M7 adequate of 60 | 15 to 27 (point 21, 35 percent) | A0 within 3 | A0 within 3 | A0 within 3 |
| M8 fallback rate | not applicable | 0 to 10 percent | 25 to 50 percent (point 35) | 0 to 3 percent (point 1) |
| M9 time per line | 0.5 to 5 ms (point 1.3) | A0 plus 5 to 50 ms on lines the helper is used | 5 to 60 ms (point 15) | 10 to 80 ms (point 30) |
| M10 repeatability | 0 | 0 | 0 | 0 |

The reading of the table, in short: a free model is expected to fail its own reader often and to be less liked than the rules; a model choosing among the rules' candidates is expected to be safe and about as liked; a model as reader's helper is expected to lift form read by a few points without touching the sentences.

**Data (for 7L6).** Counts are not yet known; 7L6 reports them. Predictions are given for size.

- **Source A, the rules' output.** Each MCL message the town produces in organic speech on seeds 1 to 4 over 100 days, with the English the composer wrote for it. Seed 1 gave 8,756 lines over 100 days, 4,937 of them greetings (7S6), so messages repeat a great deal. Deduplicated per seed. Prediction: 400 to 3,000 distinct messages over seeds 1 to 4 (point 1,000).
- **Source B, typed lines in play.** The lines of the ten long plays of 7L3 (thirty lines each, two seeds): 300 lines, each with its reading, or the owner's repair from the log where the reader failed. Prediction: 150 to 300 usable pairs (point 220).
- **Split, fixed now.** Training: Source A seeds 1 to 3 and Source B plays 1 to 6. Validation: Source A seed 4 and Source B plays 7 and 8. Held out, never trained on: Source A seed 5 (the share of its messages not seen in training is reported), Source B plays 9 and 10, the reserved corpus of 7L1, and the 40 pairs of M5 (their messages are removed from Source A before training).
- **Seeds.** Town seeds 1 to 5, as in 7S6 and the gate. Training seeds for the network 101, 102 and 103, fixed now; each is trained once and all three are reported.
- **Helper data.** A1 uses the same sources, read backwards (text to MCL).

**Stopping rule.**

1. Before training, the data files are written and their hashes recorded in the 8L2 report. They are not changed afterwards.
2. Training ends at the first of: 20 passes over the training data, or three passes in a row without a gain in exact read-back on validation. Both fixed now.
3. The training seed is chosen on validation only, before the held-out run.
4. Each arm has one held-out run. An arm is not trained again after its held-out result. A bug found later is repaired, reported, and the first attempt archived (AGENTS rule 7).
5. A training run of more than 10 days of wall-clock time is stopped and reported as not finished.
6. The experiment ends after one held-out run per arm, and the outcome rules below apply. Any further run needs a new written decision.

**What each outcome makes us do.**

- **A0 below its gate when run:** no experiment. Repair the rules (5L9) first.
- **A1 lifts form read by 5 points or more over A0, with M4 not worse and M9 under 20 ms:** 8L3 (the reader's helper) first, behind a switch. The composer stays the rules.
- **A3 meets: M1 final 95 percent or more, M5 36 or more, W at least L in M6, M9 80 ms or less:** the first use of the model is the composer among the rules' candidates (8L1, OD8), behind a switch, with the reader's gate and the rules' fallback kept.
- **A2 meets: raw M1 80 percent or more, M8 20 percent or less, M5 final 36 or more, W at least L in M6:** the model may compose freely (8L1), behind a switch, with the same gate and fallback. If A3 also meets, A3 is chosen: the rules still own every wording the model can use.
- **A1 and A3 or A2 both meet:** A1 and the chosen composer are both built, in the order: helper first, then composer.
- **None meets:** the rules stay the composer and the reader. 8L1 and 8L3 are not built. OD8 is recorded as "rules, for now" with the measures that failed. The work goes to levels (L8) on the rules.

Each outcome is reported in the 8L2 record against these predictions, measure by measure.

**Out of scope.**

- Any model trained on text from outside lingua, or on text the owner did not write (OD7 default; decisions 24 and 26).
- Outside tools or a graphics processor for training (OD3 default; decision 28).
- The town's decisions made by the network (OD2 for the Overmind: packets 5S2, 7S4).
- A second language (OD9, 8L4), the levels of B2 and C1 and generated errors (L8), and the checklist's coverage.
- Speech delivery, voice and the chronicle.
- Any change of game state: the experiment changes no hash, and every model use is behind a switch that leaves the town's behaviour as it is when off.
- The weights file as shipped data (8L1).

## 10. Order of work


Each step ends with a measurement on the 120-sentence corpus and its reserved part.

| Step | Scope | Gives |
|---|---|---|
| L1 | Specify MCL in this document to the level of types: the legend, the records of a context, the answer, the text form; 60 worked examples from the corpus written by hand | A specification the owner accepts before code |
| L2 | MCL in `lingua` core: the table of nodes, ordering, text and bytes, less-known ladders, validity by signature; conversion from the frame | The intermediate language exists |
| L3 | The frame replaced, crate by crate (`know`, `overmind`, `talk`, `phrase`, `chronicle`, `town`, `app-game`), then deleted; one inventory of concepts and one set of acts, out of the English lexicon | One representation of meaning in the game |
| L4 | The clause plan for English, and a composer from it: verb group from operators, word forms by rule with listed exceptions | Tense, aspect, voice, negation and questions for every verb at once |
| L5 | A reader into the clause plan from the same tables: phrases, clauses, joining and embedding | "and", "if", "because", "who" stop ending the reading |
| L6 | Clause plan to MCL and back: constructions as data, reference to the context, valency. The gate: everything composed reads back the same | Typed text becomes MCL; MCL becomes text |
| L7 | The town on the three channels: a context per decision, an answer of operations with `say`, what is heard stored as MCL | Statements are remembered; replies no longer need a case each; decision 41's record of the speech decision exists |
| L8 | Levels: the construction checklist by level, a person's language profile, generated errors | B2 and C1 measured as coverage of listed structures |
| L9 | The experiment of section 9; then, if wanted, a model as the reader's helper or as composer | An answer to "rules or model" from measurement |
| L10 | Later, if wanted: a second language, a text format for language modules, discovery of rules, invented languages | |

This replaces waves 3 and 4 of the graph of the chat analysis of 2026-12-15. Its waves 0 to 2 (measure, quick fixes, words) stand, and can run beside L1 and L2.

## 11. Targets, and which of the brief's are kept

| Measure | The brief | Here |
|---|---|---|
| Word forms written correctly | at least 99.5 % | kept, on the game's lexicon |
| Known forms read correctly | at least 99 % | kept |
| MCL to English to MCL keeps the meaning | at least 98 % | raised to all of it: it is the gate of section 6. By itself it proves little, since it can pass while only the engine's own sentences are understood |
| Sentences people wrote, never seen before | asked for | the main measure: the reserved part of the corpus, with the three targets of the chat analysis (form, words, adequate reply) |
| Paired cases: one changed fact changes the sentence; reordered records change nothing | not in the brief | added, from the public MCL's method |
| Coverage of tested B2 and C1 structures | 95 % and 85 % | kept as coverage of a written checklist; it is not a certificate of a level |
| Time to write and to read a line | under 5 ms and 20 ms | not set; measured in L9 |
| Size of a compiled language | under 100 MB | not applicable: the tables are in the program |
| No outside model at run time, offline | required | already a rule (decisions 23 and 26) |

## 12. Questions for the owner

Answered on 2026-12-15: what MCL is (section 6), that it replaces the frame, and that text stays the source of truth for now.

| # | Question |
|---|---|
| a | Is MCL as drawn in section 7 right: three channels, a context of numbered records, an answer that points at them? |
| b | Where may a small model's English come from: lingua's own output only, text the owner writes, lines typed in play, or public text from outside? The last changes decisions 24 and 26 |
| c | May a model be trained with outside tools and a graphics processor, if what ships is only weights run by our own integer code? This changes decisions 24 and 28 for tooling |
| d | Should the first use of a small model be the composer, as the owner described, or the reader's helper, where the measured weakness is? Or does the experiment of section 9 decide? |
| e | A tiny second language early, as a test of the engine's independence from English? |
| f | Is lingua to become a project of its own outside the game, as the brief recommends, or stay a crate here? |

## 13. Maps for the migration (stage 0, 2026-12-15)

**Who uses what (packet 0L3).** Counted by a script over `crates/*/src` and `tests`: a file counts for the frame when it imports `Frame` from `world`, `lingua`, `crate` or `super`, or names `lingua::Frame` or `world::Frame`; its uses are the occurrences of `Frame`, `Verb`, `Mode`, `Ref`, `When` and `Where` in it. The English types are `Content`, `Utterance`, `SpeechPlan` and `Analysis` in files outside `lingua` that name `english::`. Crates that draw pixels (`present`, `pane`, `art`, `platform*`) have their own `Frame` and are left out. A file reached only through a glob import is missed, so the counts are a floor.

| Crate | Files with the frame | Uses | Files with English types | Uses | Files with `StateKey` or `Claim` | Uses | Files with the older talk's `Act` |
|---|---|---|---|---|---|---|---|
| `app-game` | 17 | 200 | 0 | 0 | 2 | 2 | 13 |
| `app-headless` | 2 | 13 | 0 | 0 | 0 | 0 | 0 |
| `chronicle` | 1 | 5 | 0 | 0 | 0 | 0 | 0 |
| `know` | 5 | 275 | 0 | 0 | 4 | 62 | 0 |
| `lingua` | 6 | 249 | | | 0 | 0 | 0 |
| `overmind` | 11 | 141 | 0 | 0 | 0 | 0 | 9 |
| `phrase` | 2 | 253 | 0 | 0 | 0 | 0 | 1 |
| `talk` | 1 | 7 | 0 | 0 | 0 | 0 | 0 |
| `town` | 17 | 427 | 5 | 132 | 5 | 46 | 4 |
| `world` | 2 | 97 | 0 | 0 | 0 | 0 | 0 |
| all | 64 | 1,667 | 5 | 132 | 11 | 110 | 27 |

The English types stay inside `town` (`reply.rs`, `motive.rs`, `speech.rs`, `admit.rs`, `floor.rs`): that is where the adapter of 2L9 sits. The frame is everywhere the town keeps or passes a meaning, heaviest in `town`, `know`, `phrase` and `lingua` itself.

**Every concept-like code (packet 0L4).** Enums that name kinds of meaning, by crate, with their sizes.

| Enum | Where | Size | What it names |
|---|---|---|---|
| `Verb` | `lingua/src/verb.rs` | 20 | events and states of the frame |
| `Mode` | `lingua/src/frame.rs` | 6 | fact, not, maybe, wants, asks, asks if |
| `Thing` | `lingua/src/parts.rs` | 8 | the frame's thing: item, coins, fields, stores, help, work, feeling |
| `Concept` | `lingua/src/english/lexicon.rs` | 115 | the English predicates and nouns |
| `english::Act` | `lingua/src/english/mod.rs` | 16 | acts of typed speech |
| `Wh`, `Quality`, `Certainty`, `Register`, `Daypart` | `lingua/src/english/mod.rs` | 8, 6, 5, 4, 4 | question words, qualities, certainty, register, parts of the day |
| `talk::Act` | `talk/src/lib.rs` | 28 | acts of the older talk |
| `Tone` | `talk/src/lib.rs` | 4 | manner of the older talk |
| `Op` | `overmind/src/op.rs` | 15 | operations a decision returns |
| `Channel` | `overmind/src/affect.rs` | 16 | feelings |
| `Social` | `overmind/src/affect.rs` | 10 | social events that move feelings |
| `Feeling` | `world/src/social.rs` | 4 | parts of a relation: liking, trust, contempt, fear |
| `TRADES` | `worldgraph` (generated from the `trade` lines of `world/packs/core/game.txt`) | 17 | trades in file order, each with its code and its legend word; a new `trade` line adds one; `world::social` reads the list through `trades()` |
| `PlaceKind` | `world/src/lib.rs` | 8 | kinds of place |
| `Furn` | `world/src/rooms.rs` | 9 | furniture |
| `things::Kind` | `world/src/things.rs` | 22 | kinds of object |
| `Material` | `world/src/things.rs` | 7 | materials |
| `Item`, `items::Kind` | `world/src/items.rs` | 10, 5 | items of the older inventory and their classes |
| `Skill` | `world/src/sheet.rs` | 6 | skills |
| `Season` | `kernel/src/time.rs` | 4 | seasons |
| `Drive` | `town/src/drive.rs` | 5 | needs |
| `intent::Kind` | `town/src/intent.rs` | 8 | what a person means to do |
| `admit::Intent`, `admit::Motive` | `town/src/admit.rs` | 5, 4 | sincerity and motive of an assertion |
| `motive::Motive` | `town/src/motive.rs` | 5 | why a person starts a line |
| `report::Act`, `report::What` | `town/src/report.rs` | 13, 17 | errands and what a report is about |
| `handle::Deed`, `reply::Deed` | `town/src/handle.rs`, `reply.rs` | 6, 5 | handling objects; trade deeds |
| `Recipe` | `town/src/ledger.rs` | 4 core, then the `recipe` lines | work that turns goods into goods; a `Recipe(u8)` index into the rows generated from the `recipe` lines of `game.txt`, each identified by its activity |
| `Notice` | `phrase/src/lib.rs` | 9 | kinds of notice |
| `Happening` | `sim/src/lib.rs` | 18 | events of the simulation |
| `TrustDomain`, `other::Claim` | `know/src/other.rs` | 5, 3 | what one is trusted about; what one knows of another |
| `Beast` | `overmind/src/hunt.rs`, `art/src/beasts.rs` | 2, 3 | animals, named twice and differently |

Duplicates the one inventory of 1L5 must join: the objects are named three times (`things::Kind`, `Item`, and nouns of `Concept` such as bread, axe, saw, hammer, wood, plank, notebook, bowl, cup), and the frame's `Thing` a fourth time at a coarser grain; acts are named by `english::Act` (16) and `talk::Act` (28), which overlap in greeting, thanks, apology, request, offer, acceptance, refusal, promise and warning, while `intent::Kind` and `Op` name what a decision does rather than what is said; feelings are `Channel` (16), the four parts of a relation in `Feeling`, and six `Quality` words; places are `PlaceKind` and the place nouns of `Concept`; trades are the `trade` lines of `game.txt` (generated as `TRADES`) and the trade nouns of `Concept` (baker, smith, farmer, builder, guard, trader, mayor, cook), which do not match; animals are two different enums; `Verb` overlaps `Concept` in give, offer, need, seek and feel.

### 13.1 Moving `know` onto MCL (design of 3S1)

Written 2026-12-15 for packet 3S1 of the master plan (lane S, stage 3; done when everything is the same). It is a design: no code changed with it. Read with 7.2 (one meaning, one form), the header of `mcl/frame_conv.rs` (2L8) and `mcl/compare.rs`, `mcl/ladder.rs` (2L6).

**Measured for the record (2026-12-15, `main` at 8179d18).** The command of section 13 (the occurrences of `Frame`, `Verb`, `Mode`, `Ref`, `When` and `Where`, comments included, in the files of `crates/know` that import the frame), as PowerShell from the repository root:

```
(Select-String -CaseSensitive -Path crates\know\src\*.rs,crates\know\tests\*.rs -Pattern '\b(Frame|Verb|Mode|Ref|When|Where)\b' -AllMatches).Matches.Count
```

It gives 275, as section 13 says. By file and by kind (test code is what follows `mod tests` and `tests/`):

| File | Uses | Of them in tests |
|---|---|---|
| `src/lib.rs` | 167 | 71 |
| `src/context.rs` | 52 | 31 |
| `tests/provenance.rs` | 28 | 28 |
| `src/episode.rs` | 25 | 18 |
| `src/evidence.rs` | 3 | 0 |
| `other.rs`, `standing.rs`, `state.rs`, `tests/state.rs` | 0 | 0 |
| all | 275 | 148 |

So 127 uses are in code that ships and 148 in tests. Steps report both numbers. The aim of 3S1 is at most 45 uses in shipped code, all of them in public signatures, in `claim.rs` (the view, below) and in the conversion; tests keep building frames, because the callers still pass them. Beside the count: `Belief` is named 48 times and the frame's `Role` 53 times in `know` (neither is in the command; both stay until 4L1, since the MCL roles are fourteen and the frame's five). About 48 files in `town`, `overmind`, `app-game` and `app-headless` call the belief functions (`holds`, `beliefs`, `learn`, `absorb`, `tell*`, `witness*`, `fade`, `muffled`, `fits`, `has_seen`, `account_of`, `contradicts`); none of them changes in 3S1. What is hashed: `Minds::hash` (the memories of every holder in their order, each source with its claim, confidence, evidence, hops, time, wear, teller, via, the five role confidences and the origins; then relations, kinds, kin, and states and others when used), `Episodes::digest`, `Context::digest`, and the support hash of `BeliefChange`; `Society::hash` takes `Minds::hash`. What is saved: only `Episodes::encode`, version 1, each episode's frame as the hex of `Frame::spell`; `Minds` has no save.

#### 1. What `know` holds, and what it becomes

| Type | Holds today | In 3S1 |
|---|---|---|
| `world::Belief` (not ours) | `claim: Frame` and confidence, evidence, teller, via, hops, acquired, worn | stays as it is; callers keep receiving `&Belief` |
| `Source`, `Memory` (`evidence.rs`, `lib.rs`) | a `Belief` with origins and role confidences; a view and its sources, sorted by the view's frame | each source and memory also holds a `Claim` equal to its belief's frame |
| `Minds.beliefs` | a copy of every view, for `beliefs()` | unchanged (derived) |
| `Episode.frame`, `Cue.frame` | `Frame`, `Option<Frame>` | `Claim`, `Option<Claim>` (nobody outside `know` uses `episode`) |
| `Question.frame`, `Context.topic`, `Reasons.frames`, `answers`, `reconsider` | `Frame` | `Claim` (nobody outside `know` uses them) |
| `Told`, `Witnessed.took`, `Faded`, `BeliefChange`, `Learnt` | `Belief`, `Frame` (all `Copy`) | unchanged; their MCL twins come with 3S4 |
| `state.rs`, `other.rs`, `standing.rs` | no frame | untouched (`state` is 3S5) |

**Choice: a message of one event, wrapped in a `Claim` that keeps the frame it came from as its view.** A claim is the `Message` that `from_frame` makes (act Assert, certainty Sure or Guess by the frame's mode, no source; the source stays in the `Belief`), with the original `Frame` beside it; order, equality, the hash bytes, the saved token and the `&Belief` that callers hold all come from the view, while every comparison and every lowering runs on the message through lingua and is proven equal to the frame's by differential tests. A new `Fact` type was rejected because it would be the frame under another name and 4L1 would delete nothing, and a bare `Message` was rejected because its `Eq`, `Ord` and `Hash` spell the text on every compare, its order is not the frame's (memories are sorted by the frame's derived order and that order is hashed), and `world::Belief`, which 3S1 does not own, must keep a `Frame`.

```rust
// crates/know/src/claim.rs (3S1c). Not Copy; Eq, Ord and Hash by the view alone.
pub struct Claim { msg: Message, view: Frame, exact: bool }
impl Claim {
    pub fn from_frame(f: &Frame) -> Claim;                          // total; msg = lingua::mcl::frame_conv::from_frame(f)
    pub fn try_from_message(m: &Message) -> Result<Claim, Vec<&'static str>>; // only the narrow shape, else the list of to_frame
    pub fn view(&self) -> &Frame;   pub fn message(&self) -> &Message;
    pub fn exact(&self) -> bool;                                    // to_frame(msg) == Ok(view)
    pub fn covers(&self, o: &Claim) -> bool;                        // the message's, with a fast reject on verb and mode
    pub fn merge(&self, o: &Claim) -> Option<Claim>;
    pub fn contradicts(&self, o: &Claim) -> bool;                   // lingua's contradicts_as_frame (3S1b)
    pub fn blur(&self, role: Role, kind_of: &dyn Fn(PersonId) -> u8, today: u32) -> Claim; // lingua's blur_role (3S1a)
    pub fn specificity(&self) -> u8;                                // the view's
    pub fn hash_into(&self, h: &mut Hash64);                        // the view's bytes
    pub fn encode(&self) -> String;  pub fn decode(token: &str) -> Option<Claim>;  // the frame's token, version 1
}
```

The rule that settles every doubt: **the view is read, the message is changed.** Reads (the day, the spot, who is involved, the thing's feeling, `kinds_agree`, the three game rules of contradiction, which only compare roles) go to the view; `covers`, `merge`, `contradicts`, `blur` and the ladders go to the message. A claim that is not `exact` (section 3, loss 3) falls back to the view's `Frame` method for all four, so it is equal by construction. A claim made by `from_frame` is always valid; `try_from_message` refuses what the frame cannot hold. Hash, order and saves are therefore the frame's, byte for byte.

**Which hashes move: none in 3S1.** `golden/`, `docs/ui-baseline` and every pin of 3S1p must stay as they are after every step; a step that moves one is wrong and is not merged. One move is unavoidable, and it belongs to 4L1, not here: when `Frame` is deleted the bytes of a claim in the hash, its place in the order of memory and the token of an episode must come from the message, so `Minds::hash`, `Episodes::digest` and `Context::digest` change once, `Episodes::encode` goes to version 2 (the hex of the message's text; the reader keeps version 1), and the coordinator re-records once with `UPDATE_GOLDEN=1` every golden that takes `Society::hash` (the gate says which). 3S1c prepares it: `Claim::hash_into`, `Ord` and `encode` are the only three places that read the view for those purposes, each with a test that pins it.

#### 2. The boundary

3S1 touches `know`, four new files of `lingua/src/mcl/` and one line in each `mod.rs`; no caller changes. Every public signature of `know` stays, and a `Frame` that enters is turned into a claim once, at the door (`Claim::from_frame`), and passed on inside as `&Claim`; what leaves is the belief with its frame, as before. The private functions that took `&Frame` (`held_in`, `store`, `clash`, `tell_inner`, `version`, `found_out`, `lower_one`, `aged`, `uncontested`, `with_role`, `one_role`) take `&Claim` or return one, which is the bulk of 3S1g, 3S1h and 3S1f.

| Function | In 3S1 | Later |
|---|---|---|
| `contradicts(&Frame, &Frame)` | same signature; calls `contradicts_claims` | callers move with 3S2 (`overmind`), 3S4 (`town`), 3G1 (`app-game`) |
| `Minds::{concerns, fits, holds, holds_account, account_of, has_seen}` | same | the twins below |
| `Minds::{learn, absorb, absorb_account}` (take `Belief`) | same | the twins below |
| `Minds::{lower, muffled, worn_in_telling, witness, witness_reported, witness_account_reported, tell, tell_reported, retell_reported, tell_account_reported, fade}` | same | the twins below |
| `Minds::{new, set_kin, kin_of, set_kinds, kind_of, beliefs, relation, adjust, hash, watch_changes, take_changes}` | same | `beliefs` gets its twin |
| `Episodes::{record, recall, fade}`, `Episode`, `Cue`; `Context::{ask, answer}`, `Question`, `Reasons`, `reconsider` | `frame` fields and arguments become `Claim` | none outside `know` |

Added in 3S1m, so that 3S4, 3S8 and 3G1 can move without design: `pub struct Held { pub claim: Claim, pub confidence: Unit, pub evidence: Evidence, pub teller: Option<PersonId>, pub via: Option<PersonId>, pub hops: u8, pub acquired: GameTime, pub worn: u8 }` with `From<&Belief>` and `fn belief(&self) -> Belief`; and on `Minds`: `held(&self, who, &Claim) -> Option<Held>`, `all_held(&self, who) -> Vec<Held>` (the order of `beliefs`), `learn_held(&mut self, who, Held) -> Learnt`, `absorb_held` (same), `tell_held(&mut self, teller, listener, &Claim, now) -> Told`, `witness_held(&mut self, deed: &Deed, ...)` (the arguments of `witness_reported`). Each is the frame function with the conversion removed, tested equal to it. Once the callers have moved, 4L1 deletes the frame functions, `world::Belief`, the view and the re-record above. A richer message from the reader (3S8: tense, a source, a certainty of Think) is not a claim: `try_from_message` refuses it, and 3S8 first normalises it (a relative day to an absolute one, the source to `teller`, `via` and `evidence`), a step it designs; what 3S1 gives it is a store that already takes claims.

#### 3. What `frame_conv` loses that `know` needs

From the tests of 2L6 and 2L8 (`frame_tests_hold_over_mcl`, `what_the_frame_cannot_hold_is_listed`) and from reading `ladder.rs` and `compare.rs`:

| # | Loss | Why `know` needs it | Closed by |
|---|---|---|---|
| 1 | Blurring is compared in the tests for agent, patient and time only, with one `today`. In MCL a place goes from an id to its kind to "a place", the frame's from `At` to `Near` to `InTown` to unknown (and `Wild` to `Outside`); a thing has several rungs, the frame's one (to nothing); a time ignores `today` (the frame goes from the day to "about" and then to "lately" within 30 days and "long ago" beyond); and a needed role stops at its last rung in the frame and goes to unknown in MCL (the test names this one and lets it pass). `lower_one`, `aged`, `muffled` and the episode fade lower all five roles and pick the first role whose blurring changes the frame, so any difference moves beliefs | fading, hearing at the edge, wearing in the telling, episodes | 3S1a: `blur_role`, the frame's ladders on MCL, equal to `Frame::blur` for every role |
| 2 | `Message::contradicts` has a rule the frame does not: two exact places for one person at one time (`Live`, which is `Dwell`), also `Be` and `Cost`. The frame contradicts only a fact against its denial and two killers of one victim. The test does not see it, for its frames have one exact place. In the town it would turn some `Doubted` into `Refuted` | telling, lies, `reconsider` | 3S1b: `contradicts_as_frame`, the denial case and the killers only, tested with two exact places. Whether the town should adopt the broader rule is a decision for a later packet, since it changes behaviour and every hash |
| 3 | A question about a role it also fills loses that value in the message; `About(d)` with `d` above 65,535 saturates (the count is 16 bits). Everything else round-trips: 2,000 frames and more in the tests | `Context` keeps questions and hashes them; no belief is a question | `Claim` keeps the view, so the hash is the frame's; `exact` is false for these two corners and the operations fall back to the view; 3S1b gives `round_trips(&Frame)` and the test that these are the only two |
| 4 | The frame has no source, certainty or evidence; the message's header is fixed to Assert and speaker, addressee, no source | the `Belief` carries evidence, teller, via, hops, confidence | they stay in the `Belief` and `Held`; `try_from_message` refuses a header that is not the narrow one |
| 5 | Four verbs read back from the nearest concept (Rescue as Aid, Fright as Frighten, Dwell as Live, Seek as Borrow; Look and Find also as Seek) | none: a claim made from a frame returns the same frame | only matters for the messages of 3S8 |
| 6 | A message of a frame has no order that equals the frame's, and `Message`'s `Eq`, `Ord` and `Hash` spell the text | the memory list is sorted and binary-searched by the frame's order, and hashed in it | `Claim` orders by the view; nothing in `know` compares messages with `==` or `<` |
| 7 | The three game rules of contradiction (`rival_deeds`, `rival_feelings`, `rival_incidents`) live in `know`, not lingua; they use the agent, the patient's exactness, the place and the day | `contradicts` | they stay in `know` over the view (3S1e), tested against the old function |

#### 4. The steps

The model is the smallest that can do the step with its interface and test given here. Every step finishes with `scripts/gate.ps1 -Fast` clean, the pins of 3S1p unchanged, `golden/` and `docs/ui-baseline` unchanged (the coordinator runs `-Full`, and `-Measure` for 3S1g and 3S1h), and reports the count of the command above, split as in the table. The lingua steps add new files only (and a line to `mcl/mod.rs`, which the merge settles).

| Id | What it does | Owns | Its test | Done when | Model |
|---|---|---|---|---|---|
| 3S1p | Pins the present behaviour before anything moves: a scripted scenario of 6 holders over 40 days and 3 seeds, 300 calls of every kind (witness at the reach, the edge and in the dark, tell chains, a lie found out by a witness and by two friends, corroboration, `absorb_account`, `lower`, `muffled`, `fade` for 60 days), and an episode run (record, consolidate, fade, encode) | `know/tests/pin.rs` (new) | after each day `Minds::hash`; for each holder `beliefs()` as lines of `Frame::spell` in order; every returned `Heard`, `Learnt`, `Told`, `Witnessed`; the `Episodes` digest and the hex of `encode`; the values recorded once from `main` and written into the test as constants | passes on `main`; this file never changes again unless a step says so | small |
| 3S1a | `blur_role(m: &Message, role: lingua::Role, kind_of: &dyn Fn(PersonId) -> u8, today: u32) -> Message`: the frame's ladders over the encoding of `frame_conv` (loss 1) | `lingua/src/mcl/frame_blur.rs`, `tests_c.rs` (new), one line in `mcl/mod.rs` | for every verb and every valid frame of the 2L8 set widened to all five roles at every rung (`Wild(7)`, `Outside`, `InTown`, `Near`, `At`, each `Thing`, `About`, `Lately`, `LongAgo`, needed roles), every role, `today` in {0, d, d+29, d+30, d+31, 1,000,000} and two `kind_of`: `blur_role(&from_frame(f), r, k, t) == from_frame(&f.blur(r, k, t))`, and `to_frame` of it is the blurred frame; `specificity` of the frame falls exactly when the frame changes | the test passes; `cargo test -p lingua` and `lingua-bench --check` unchanged | strong |
| 3S1b | `contradicts_as_frame(a: &Message, b: &Message) -> bool`, `round_trips(f: &Frame) -> bool` (losses 2 and 3) | `lingua/src/mcl/frame_rules.rs`, `tests_d.rs` (new), one line in `mcl/mod.rs` | the 2L8 set plus two exact places for one `Dwell` on one day, on two days, two killers, a fact against a denial that covers it and one that does not, each mode: equal to `Frame::contradicts`; `round_trips` is false exactly for a question about a filled role and for `About(65536)` | passes | small |
| 3S1c | The `Claim` of section 1, with `lingua` added to `know/Cargo.toml` and `pub mod claim;` in `lib.rs` (one line); not yet used | `know/src/claim.rs`, `know/tests/claim_diff.rs`, `know/Cargo.toml` | over the set of 3S1a: `covers`, `merge` (the merged claim's view equals `Frame::merge`, `None` where it is), `contradicts`, `blur`, the sort of claims equals the sort of frames, `hash_into` and `encode` give the frame's bytes (fed to `Hash64`), `decode` of every `encode`, `try_from_message` refuses a message with a source, a tense and a certainty of Think, each with its reason | needs 3S1a and 3S1b; all equal | strong |
| 3S1d | Splits `lib.rs` into `memory.rs` (Memory, store, held, clash, refresh), `telling.rs` (witness, tell, found out, version), `fading.rs` (lower, muffled, worn, fade, aged), `rules.rs` (contradicts and the three rival rules, concerns); function bodies byte for byte, each file an `impl Minds` block; the tests stay in `lib.rs` | `know/src/lib.rs` and the four new files | the pins and `cargo test -p know` | the moved code is identical (the worker lists each function and its new file); the count does not change | small |
| 3S1e | `rules.rs` on claims: `contradicts_claims(&Claim, &Claim)` is `Claim::contradicts` or the three rival rules read from the views; `contradicts(&Frame, &Frame)` calls it; `concerns` | `know/src/rules.rs` | the old function kept as a test oracle: equal over the set and over rival cases (two killers, two doers of one attack on one day, two places of one deed, a pleasant and an unpleasant feeling of one person toward another, two incidents at one place on one day) | needs 3S1c and 3S1d | small |
| 3S1g | Memory on claims: `Source` and `Memory` hold a `Claim` beside the `Belief` (kept equal by `Source::set_claim`, `Source::replace`, `Memory::refresh`); `store`, `held_in`, `held_index`, `clash`, `dispute`, `summarize`, `support`, `uncontested`, `with_role`, `one_role`, `role_is_stated`, `fits` and `kinds_agree` take and return claims; the door of each public function converts once | `know/src/memory.rs`, `evidence.rs` | the pins; a test that after every call of the pin scenario each source's claim equals `from_frame` of its belief's frame and the memories are sorted by it | needs 3S1c, 3S1d; `-Measure` over seeds 1 to 5 within 1.5 times the time of `main`, the same table otherwise | strong |
| 3S1h | Telling and witnessing on claims: `tell_inner`, `version`, `found_out`, `origins_for`, `carried_origins`, `corroborate`, `witness_inner` use `&Claim` and `Claim::contradicts`, `covers` and `merge` | `know/src/telling.rs` | the pins | needs 3S1g, 3S1e | strong |
| 3S1f | Knowing less on claims: `lower_one`, `lower`, `aged`, `fade`, `worn_in_telling` call `Claim::blur` with the same role orders (`Role::ALL`, and `[Time, Place, Agent, Patient, Thing]` for age) and the same draws | `know/src/fading.rs` | the pins; a test that `lower` with every draw of the pin scenario gives the frame the old code gave | needs 3S1g | strong |
| 3S1i | Episodes on claims: `Episode.frame`, `Cue.frame`, `recall` (`covers`), `fade` (`blur`), `digest` and `encode` (the view's bytes and token; version 1) | `know/src/episode.rs` | the pins (episode part); the round trip and digest tests of the file, built with `Claim::from_frame` | needs 3S1c; `decode` of a version 1 buffer written by `main` equals | small |
| 3S1j | `Context` on claims: `Question.frame`, `topic`, `Reasons.frames`, `answers`, `falls`, `reconsider`, `digest` (the view's bytes, so a question about a filled role hashes as before) | `know/src/context.rs` | the tests of the file with claims, plus one with a question about a filled role: the digest equals the frame's | needs 3S1c, 3S1e | small |
| 3S1m | `Held` and the twins of section 2 | `know/src/held.rs`, `lib.rs` (the exports) | each twin equal to its frame function over the pin scenario | needs 3S1h, 3S1f | strong |
| 3S1n | The count and the record: the command of this section in the table of section 13 with the new number (done by the coordinator when merging; not a worker's step) | `docs/lingua.md` | none | the count of shipped code at most 45 | coordinator |

Twelve steps for workers and one for the coordinator. Order: 3S1p, 3S1a, 3S1b and 3S1d at once (four branches, disjoint files); then 3S1c; then 3S1e, 3S1g and 3S1i at once; then 3S1h, 3S1f and 3S1j at once (`telling.rs`, `fading.rs` and `context.rs`, which 3S1d made separate); then 3S1m. Each step merges alone and leaves everything passing, since until 3S1g nothing reads the claims.

**Built (3S1a, 2026-12-15).** `mcl/frame_blur.rs` changes the message's nodes, but reads the verb and whether it needs the role through `to_frame`; 4L1, which deletes the frame, must read both from the legend's signature instead. Its trades list copies `world`'s sixteen and must follow it. 3S1b reads the five roles off the nodes with its own copies of the trades and animals (the decoders of `frame_conv` are private): one table for all three files is a small cleanup. 3S1c: over the 7,121 frames of the differential set, 2,869 are not exact (a question about a filled role) and fall back to the frame; 4L1 needs a form in MCL for them before the frame can go. 3S3e found that 198 of them (all questions about a filled role) say a different text when the frame is rebuilt from the message, so the view is the only source of their wording until then; the test of `phrase/tests/claim_diff.rs` counts them.

**The count after 3S1m (2026-12-15).** Every step but 3S1n merged; the state hashes of `-Measure` stayed the same on five seeds after each, and the pins never moved. Shipped code of `know` names the frame's types 93 times (127 before 3S1; the aim was 45): `rules.rs` 22, `memory.rs` 17, `telling.rs` 13, `lib.rs` 11, `context.rs` 11, `claim.rs` 7, `fading.rs` 6, `episode.rs` 4, `evidence.rs` 2. Most are reads of the view (`Where::At`, `Ref::Person`, `Mode::Fact`, `Verb::Steal` in the rival rules, `When::Day`) and the public doors. One more step was to close the gap (below); its worker found, before changing anything, that the public signatures and fields that stay until 4L1 already hold 36 of the names and the readers themselves need about 20 more, so the aim of 45 was wrong. Decided 2026-12-15: 3S1 is done by its own measure (everything the same: the pins and the state hashes of five seeds unchanged after every step), at 93; 3S1o is dropped, and the reads of the view move with 4L1, which deletes the frame and must rewrite them anyway. The row is kept for the record:

| Id | What it does | Owns | Its test | Done when | Model |
|---|---|---|---|---|---|
| 3S1o | Readers on `Claim` for what `know` reads off the view: `day() -> Option<u32>`, `spot() -> Option<PlaceId>`, `person(role) -> Option<PersonId>`, `is_fact()`, `is_denial()`, `is_question()`, `verb_is(&[Verb])` (the one place a verb is named), and the like; every read of the view in `rules.rs`, `memory.rs`, `telling.rs`, `context.rs`, `fading.rs` and `episode.rs` goes through them | `know/src/claim.rs` and those files | the pins; each reader equal to the view's field over the differential set of 3S1c | shipped count at most 45, the rest in `claim.rs`, the doors and `held.rs` | small |

#### 5. The risks

| Risk | Where | Guard |
|---|---|---|
| The order of memory changes | `refresh` sorts by `(claim, account, id)` and `held_in` binary-searches by the frame's derived order; `beliefs()` and the hash walk it | `Claim` orders by its view only; a message is never compared with `<`; 3S1c tests that the sort of claims equals the sort of frames; the pins show every `beliefs()` in order |
| A sort key that differs between frame and MCL | `Message::cmp` spells the text; role order in a message is not the frame's | no code in `know` uses it; lowering loops walk the frame's `Role::ALL` and pass the role to `Claim::blur`, never the roles of a message |
| A blur that differs by one role | `lower_one` takes the first role whose blurring changes | 3S1a's test is for every role, every rung, every `today`, both ladders of kind; 3S1f compares `lower` with the old result |
| A broader contradiction | `Live`, `Be`, `Cost` in `Message::contradicts` | 3S1b; `Claim::contradicts` never calls `Message::contradicts` directly |
| A merge that does not convert back | the merged message could carry a node `to_frame` refuses | 3S1c tests that the merged claim's view equals the frame's merge; `Claim::merge` returns `None` and is a failing test, never a repair |
| A hash that reads the message | `hash_into`, `encode` | read the view only; 3S1p pins them |
| Slowness: every comparison allocates | `held_in`, `clash` and `tell_inner` compare often | a claim rejects on verb and mode before touching the message, and on equal views accepts without it; `-Measure` for 3S1g and 3S1h within 1.5 times; if over, the fix is more fast paths in `Claim`, never a cache with a hash map |
| A frame that does not round-trip is stored | questions, `About(65536)` | `exact` and the fallback; the guard of 3S1b |
| Two steps edit one file | `lib.rs` of `know` | 3S1d moves the code first; the steps after it own different files |
| Saves | `Episodes::encode` | version 1, the frame's token; decoding a buffer from `main` is a test of 3S1i |

### 13.2 Moving `overmind` onto MCL (design of 3S2)

Written 2026-12-15 for packet 3S2 of the master plan (lane S, stage 3; done when everything is the same). It is a design: no code changed with it. Read with 13.1 (the claim, which this reuses), 7.2, and `mcl/frame_conv.rs` and `mcl/frame_rules.rs`. 3S2 needs 3S1c (`Claim`) and 3S1e (`contradicts_claims`), and for one step 3S1m (`Held`); it changes `overmind` only.

**Measured for the record (2026-12-15, `main` at 998b5c7).** The command of 13.1 over `overmind`, comments included, case-sensitive, as PowerShell from the repository root:

```
(Select-String -Path crates\overmind\src\*.rs -Pattern '\b(Frame|Verb|Mode|Ref|When|Where)\b' -CaseSensitive -AllMatches).Matches.Count
```

It gives 142; section 13 says 141 because its script counts only files that import the frame, and the one use in `affect.rs` is the word "Where" in a heading. `overmind` has no `tests/` folder. By file and by kind (test code is `tests.rs`, `affect_tests.rs` and what follows `#[cfg(test)]`):

| File | Uses | Of them in tests |
|---|---|---|
| `op.rs` | 43 | 0 |
| `past.rs` | 23 | 0 |
| `rules.rs` | 16 | 0 |
| `group.rs` | 23 | 11 |
| `tests.rs` | 12 | 12 |
| `society.rs` | 10 | 0 |
| `town.rs` | 5 | 0 |
| `apply.rs` | 3 | 0 |
| `replay.rs` | 3 | 0 |
| `record.rs` | 2 | 0 |
| `hunt.rs`, `affect.rs` | 1 each | 0 |
| all | 142 | 23 |

So 119 uses are in code that ships and 23 in tests. Steps report both numbers. The aim of 3S2 is at most 95 in shipped code. It is higher than the aim of 3S1 on purpose: 43 of the 119 are in `op.rs`, where the public operations and the spelling of a frame stay on the frame (below), and 21 in `past.rs`, which names verbs only to call the builders of `world::social`. The count is a floor for the work, not the measure of it; the measure is the list of boundary places at the end of section 2, which is exactly what 3S4, 3S3, 3S7 and 4L1 must still do for `overmind`. Beside the count: the older talk's `Act` is named 8 times in `society.rs`, 62 in `rules.rs` and 47 in `tests.rs` (9 files). What is hashed: `Town::hash` (each rumour's frame by `Frame::hash_into`, then its strength) and `Society::hash` (which takes `Minds::hash`, `Town::hash`, the stores and the affect model). What is saved: nothing in a save file; but a recorded run holds the text of `record_phase`: the readable `SIT` and operation lines (a frame spelled with names by `spell_frame`) and the `P1|` line, in which every frame is `Frame::encode`'s token and every act and tone is the number of the older talk's enum. `app-headless` verifies those lines through `replay_record_phase`, which decodes them and runs `Rules` again; a line written by an older build must still verify.

#### 1. What `overmind` holds, and what each becomes

| Type or function | Holds today | In 3S2 |
|---|---|---|
| `Op` (`op.rs`), 5 of 15 variants | `Say.topic`, `Tell.claim`, `Believe.claim`, `Rumour.claim`, `Remember.claim`: `Frame`; the type is `Copy`, `Eq`, matched and built by `town` and `app-game` (`Op::Remember`, `Op::Tell`, `Op::Say` patterns in `jot.rs`, constructors in `request.rs`) | unchanged: still `Copy`, still frames; new constructors and readers on `Claim` (below) |
| `Rumour`, `Town` (`town.rs`) | `claim: Frame` sorted by the frame's order, hashed by `Frame::hash_into` | storage unchanged; twins that take and give claims |
| `Situation.bears: Vec<Belief>`, `.heard: Option<Frame>`; `Move.topic` (the older talk's) | frames of `world::Belief` and of `talk::Move` | unchanged; every function that reads them converts once at the door (`Claim::from_frame`) |
| `Exchange::reply`, `Done`, `Told` | `Option<Frame>`, `Op` | unchanged; `reply_claim` twin |
| `group_catch`, `group_hear`, `group_correction`, `thanks` | `Frame` in and out | unchanged; claim twins |
| `rules.rs` (`says`, `own_wrong`, `deed_about`, `place_day`, `answer`, `hear`, `judge`) | `&Frame`, `Frame` | `&Claim`, `Claim` inside; the policy still returns `Vec<Op>` |
| `society.rs` (`bears`, `about`, `known_false`, `caught`, `situation`) | the same | the same, on claims inside |
| `apply.rs` (`may_state`, `party`, `carry`) | `&Frame` | `&Claim` inside |
| `record.rs`, `replay.rs` | `spell_frame`; `Frame::encode` and `decode` | `spell_claim`; `Claim::encode` and `decode` (the frame's token, version 1) |
| `past.rs` (`past`, `web`) | builds frames with `world::social::{deed, owes}`, writes `Belief`s with `Minds::learn` | builders unchanged; the writing goes through `Held` (3S1m) |
| `affect.rs`, `taste.rs`, `standing.rs`, `trade.rs`, `affect_tests.rs` | no frame | untouched |

**Choice: no new type. `overmind` uses the `Claim` of 3S1c as it is, and the public operations stay frames.** The reasons are three. First, `Op` is `Copy` and `Eq`, and the callers copy it, compare it and match its fields (`ops.iter().position(|op| *op == give)` in `apply`, `d.op` by value in `jot.rs`); a `Claim` holds a message and is not `Copy`, so an `Op` of claims would change every caller at once and could not merge alone. Second, `overmind` computes little on meaning: about a dozen sites compare two claims (`says`, `contradicts`, the filter of `bears`, `group_correction`); everything else reads a role of one claim, or carries it from one place to another. The reads go to the view and the comparisons to the message, which is the rule of 13.1. Third, the claim already gives the frame's order, hash bytes and token, which is what `Town`, the record and the replay need; a second type would be the frame under another name. So the frame stays in the signatures that callers hold until they move (3S4 for `town`, 3G1 for `app-game`, 3S3 for `talk` and `chronicle`, 3S7 for `Say`) and 4L1 deletes it; what 3S2 does is make every function inside `overmind` take and return claims, and add twins at each public place so that those callers can move without design.

What is added to `Op` (3S2b), all in `op.rs`:

```rust
impl Op {
    pub fn say(act: Act, tone: Tone, topic: Option<&Claim>) -> Op;          // topic.map(|c| *c.view())
    pub fn tell(from: PersonId, to: PersonId, claim: &Claim) -> Op;
    pub fn believe(who: PersonId, claim: &Claim, by: i8) -> Op;
    pub fn rumour(claim: &Claim, by: i8) -> Op;
    pub fn remember(who: PersonId, claim: &Claim) -> Op;
    pub fn claim(&self) -> Option<Claim>;          // the claim of Tell, Believe, Rumour, Remember; the topic of Say
}
pub fn spell_claim(c: &Claim, n: &dyn Names) -> String;   // = spell_frame(c.view(), n)
```

Each constructor builds the same `Op` as the struct expression does (it stores the view). `spell_claim` reads the view and gives the same text as `spell_frame`; spelling from the message is not done in 3S2, because the text of the log and of the `SIT` lines is what the chronicle and the recorded runs keep ("the chronicle's lines stay the same text", 3S3) and moving its source buys nothing until the frame is deleted; 4L1 writes it from the message and the differential test of 3S2b is then the oracle.

The small shared helpers (3S2a, `crates/overmind/src/said.rs`, private to the crate except the three marked `pub`):

```rust
pub fn claim_of(f: &Frame) -> Claim;                       // Claim::from_frame; the one door
pub(crate) fn says(held: &Claim, asked: &Claim) -> bool;   // held == asked || held.covers(asked)   (rules.rs `says`)
pub(crate) fn belies(seen: &Claim, said: &Claim) -> bool;  // seen.view().belies(said.view())      (a game rule over roles, like the three rival rules of know)
pub(crate) fn own_wrong(me: PersonId, c: &Claim) -> bool;
pub(crate) fn clashes(a: &Claim, b: &Claim) -> bool;       // know::contradicts_claims
pub(crate) fn bears_on(minds: &Minds, held: &Claim, topic: &Claim, about: Option<PersonId>) -> bool; // the filter of Society::bears
```

Reads go through the view as `c.view().doer()`, `.is_deed()`, `.wrong()`, `.gravity()`, `.involves(p)`, `.spot()`, `.day()`. A line `impl About for Claim` in `know/src/claim.rs` would shorten these to `c.doer()`; it cannot be written in `overmind` (neither the trait nor the type is its own), so it is not assumed; the coordinator may ask 3S1c's owner for it, and the steps below are the same either way.

**Which hashes move: none in 3S2.** `Town::hash`, `Society::hash`, the `SIT` and operation lines, the `P1|` line and `replay_record_phase` give the same bytes and the same result after every step; `golden/` and `docs/ui-baseline` stay; every pin of 3S2p stays. A step that moves one is wrong and is not merged. The one move belongs to 4L1: when the frame is deleted `Town::hash` and `Society::hash` take their claim bytes from the message (as 13.1 says for `Minds::hash`), the record's token is written in a new line tag `P2|` from the message's text, and the reader keeps `P1|` through a legacy reader of the frame's token that lingua keeps for that one purpose, so that an older recorded run still verifies; the coordinator re-records once. 3S2h prepares it: `Claim::encode` and `decode` are the only places in `overmind` that read a token, each with a test that pins it.

#### 2. The boundary

3S2 touches `overmind` only (and one `Cargo.toml` line if a step needs it; none does: every message operation goes through `know::Claim`, so `overmind` takes no dependency on `lingua`). No caller changes. Every public signature stays. Twins, added so that callers can move later:

| Function | In 3S2 | Later |
|---|---|---|
| `spell_frame(&Frame, &dyn Names)`; `Op::spell`; `Situation::spell`; `record`; `record_phase` | same; call `spell_claim` | callers (`town/intent.rs`, `report.rs`, `app-game/scribe.rs`, `jot.rs`, `game.rs`) move with 3S4 and 3G1 |
| `group_catch`, `group_hear`, `group_correction` (`Frame`) | same; each calls its twin `group_catch_claim`, `group_hear_claim`, `group_correction_claim` (`&Claim`, `Option<Claim>`) | `town/conversation.rs` moves with 3S4 |
| `thanks(me, giver, Frame, to_me)` | same; calls `thanks_claim(.., &Claim, ..)` | `app-game/wild.rs` moves with 3G1 |
| `Town::{strength, add}`; `Rumour.claim` | same; twins `strength_of(&Claim)`, `add_claim(&Claim, by)`, `Rumour::claim() -> Claim` | `town/board.rs`, `talk.rs` with 3S4 |
| `Society::known_false(&Frame)`; `Exchange::reply` | same; `known_false_claim`, `reply_claim` | 3S4 and 3G1 |
| `Op` and its variants | same; the constructors and `Op::claim` above | 3S7 changes `Say`; 4L1 changes the rest |
| `Policy::react(.., Option<talk::Act>)`, `Op::Say.act`, `Situation.mv` | same | 3S3 and 3S7 |

The places where a frame, a verb or an act must still be touched after 3S2, and who does it: `Op`'s five fields (3S4 and 3G1 move the callers to the constructors, 4L1 changes the fields to `Claim` and drops `Copy`, which the two callers' patterns then follow); `Rumour.claim` and the order of `Town` (4L1); the three `spell_*` helpers of `op.rs` (4L1, from the message); `Situation.bears` (`Belief`, with 4L1; `Held` is the replacement) and `Situation.heard`; `Move.topic` and `talk::Act` (3S3: when `Move.topic` becomes a claim, the `claim_of(&topic)` at each door of `society.rs`, `rules.rs`, `apply.rs` and `record.rs` is deleted; each is one line, listed in the report of 3S2d); the builders of `world::social` that `past.rs`, `rules.rs` and `hunt.rs` call (`deed`, `feels`, `owes`: they return frames, and the wrapped result is `claim_of(&deed(..))`; 3L3 gives them MCL builders and the `Verb` and `Ref` names in `past.rs` go then).

**The older talk's `Act` is part of 3S3, not 3S2.** The owns column of the master plan gives `talk` to 3S3, and the type is `talk`'s: `talk::Act` has 28 values that overlap `english::Act` (section 13), and what it becomes (the acts of 7.1 and the table of 3L2, with `Give` an operation and not an act) is a decision about `talk`, `phrase` and the chronicle's lines, not about `overmind`. In `overmind` the `Act` is read as a label in a match (`rules.rs`), stored in `Op::Say` (3S7 moves that) and written as its index in `P1|` (`act as u8`, decoded by `Act::ALL.get(v)`), which pins the order of `talk::Act::ALL` until 3S3 either keeps it or versions the line. Moving it in 3S2 would force 3S3's decision first and change a recorded token for no gain in meaning. The two packets are independent: either can merge first; the only common place is `Move.topic`, described above.

#### 3. What the conversion loses that `overmind` needs

The losses of 13.1 section 3 are closed by 3S1a to 3S1c and apply here as they are. Those that `overmind` meets, and the ones that are new:

| # | Loss or gap | Why `overmind` needs it | Closed by |
|---|---|---|---|
| 1 | `Frame::belies` (a beast seen ruining the fields on or after the day of a claimed kill) has no message form; it is a game rule over roles, like the three rival rules of `know` | `Rules::hear` (a witnessed belief can show a told one false), `Society::bears` | `said::belies` reads the views; it is not lowered to a message and its test is the old method over a set with a beast, a ruin before, on and after the kill day, a non-beast agent, and every mode |
| 2 | `contradicts` of a message is broader than the frame's (13.1, loss 2) | `rules.rs` (answer, hear), `society.rs` (the `contradicts` flag, `bears`), `group.rs` (`group_correction`) | `said::clashes` calls `know::contradicts_claims` (3S1e), never `Message::contradicts`; 3S2a tests it equal to the old function over the set of 3S1b |
| 3 | A claim is not `Copy`, and `from_frame` builds a message | `Society::bears` runs over every belief of a person at every exchange, and `group_correction` over a listener's beliefs: one conversion per belief per call | the filter first rejects on the views, with the same test `Claim::covers` starts with (verb, mode), and converts only the beliefs that pass; `-Measure` for 3S2d over seeds 1 to 5 within 1.5 times the time of `main`; if over, the fix is a cheaper pre-filter, never a cache keyed by frames |
| 4 | `know` has no claim-taking `muffled`, `fits`, `holds_account`, `account_of`, `has_seen` or `retell_reported` (13.1 section 2 adds twins for `held`, `learn`, `tell` and `witness` only) | `group.rs`, `society.rs` (`caught`, `bears`), `apply.rs` (`may_state`) | `overmind` calls them with `c.view()` and converts the frame that comes back with `claim_of`. This is the rule "the view is read": the answer is the frame's by construction. The coordinator may add the twins to 3S1m if they want the calls to be on claims; the steps below do not wait for it, and 4L1 deletes the frame functions once the callers use the twins |
| 5 | A frame that does not round-trip (a question about a filled role, `About(65536)`) | `Move.topic` can be a question (`ask(...)`) | `claim_of` is total; `exact` is false for the two corners and every operation falls back to the view, so `says` and `clashes` equal the frame's; 3S2a includes a topic of each corner |
| 6 | The order of claims and of frames | `Town` keeps rumours sorted by the frame's order and binary-searches it; `bears` and `group_correction` break ties by it | `Claim` orders by its view (13.1); `Town` keeps its frames, so nothing there compares messages; the sorts of `bears` and `group_correction` compare claims, tested equal to the sort of frames |
| 7 | The older talk's `Move.topic` is a `Frame`, an `Act` a number in `P1|` | `Society::situation`, `record_phase`, `replay` | doors, not a loss: `claim_of` at each; the token and the number stay as they are |

#### 4. The steps

The model is the smallest that can do the step with its interface and test given here. Every step finishes with `scripts/gate.ps1 -Fast` clean, the pins of 3S2p unchanged, `golden/` and `docs/ui-baseline` unchanged (the coordinator runs `-Full`, and `-Measure` for 3S2d and 3S2e), and reports the count of the command above, split as in the table. Every function moved keeps its old frame form as a test oracle until the end of its step.

| Id | What it does | Owns | Its test | Done when | Model |
|---|---|---|---|---|---|
| 3S2p | Pins the present behaviour before anything moves: a scenario of 6 personas over 40 days and 3 seeds with `Society::new` and `Society::from_world` (a world from `genesis` for each seed, which runs `past` and `web`); every `talk::Act` of `Act::ALL` with no topic, a deed, a feeling, a question, a denial, a topic the listener holds, one it contradicts, one only partly covered; `Rules::decide` and `react`, `apply`, `Society::exchange` and `alone`; overheard moves at the edge of earshot; `group_catch`, `group_hear` and `group_correction` over held beliefs with and without an account; `thanks`; `Town::gather`, `add`, `view`; `hunt::strike` | `overmind/tests/pin.rs` (new), `overmind/Cargo.toml` only if `genesis` is not yet a dev-dependency (it is) | after each move `Society::hash` and `Town::hash`; for every exchange `record_phase` text whole (the `SIT` lines, the operations and the `P1|` line), `Exchange::reply`, every `Done`; every returned `Told`; the minds after `from_world` as `Minds::hash` and the deeds of `past` spelled; `replay_record_phase` of each `P1|` line equals the recorded operations; the values recorded once from `main` and written into the test as constants | passes on `main`; this file never changes again unless a step says so | small |
| 3S2a | `said.rs`: the helpers of section 1, with `lib.rs` getting `mod said;` and `pub use said::claim_of;` (two lines) | `overmind/src/said.rs`, `overmind/tests/said_diff.rs` (new) | over the 2L8 set of frames and the frames `past` and `web` make: `says` equals the old `held == asked \|\| held.covers(asked)`; `belies` equals `Frame::belies` (the cases of loss 1); `clashes` equals `know::contradicts` including the rival cases of 13.1 (two killers, two doers of one attack on one day, two places of one deed, a pleasant and an unpleasant feeling, two incidents at one place on one day); `own_wrong` equal; `bears_on` equal to the filter of `Society::bears` for each belief of a minds set; `claim_of` of a question about a filled role and of `About(65536)` gives `exact() == false` and the same answers | needs 3S1c, 3S1e; all equal | strong |
| 3S2b | The constructors, `Op::claim` and `spell_claim` of section 1; `spell_frame` and `Op::spell` call it | `overmind/src/op.rs`, `overmind/tests/op_diff.rs` (new) | for every variant that carries a frame and each of 200 frames: the constructor equals the struct expression; `Op::claim` gives `Some` for exactly those five variants and its view equals the field; `spell_claim(c, n) == spell_frame(c.view(), n)` for every frame of the set and a `Names` that names places, beasts and kinds; `Op` is still `Copy` and the size of the enum is unchanged (`size_of`) | needs 3S1c | small |
| 3S2c | `rules.rs` on claims: `says`, `own_wrong`, `deed_about`, `place_day`, `reveal`, `answer`, `hear`, `judge` take and return `&Claim` and `Claim`; the topic and each `b.claim` are converted once at the top of `decide` and `answer`; operations are built with the constructors; the bodies keep their order, constants and draws | `overmind/src/rules.rs` | the pins; a test that `Rules::decide` and `react` give the same `Vec<Op>` as the old code over the pin scenario (the old file kept as `rules_old` in the test) | needs 3S2a, 3S2b; shipped count in `rules.rs` at most 6 | small |
| 3S2d | `society.rs` on claims: `bears` (the filter by `bears_on`, the sort by confidence and then claim, `truncate(6)`), `about`, `known_false` (plus `known_false_claim`), `caught`, `situation` (the topic and `heard` converted once), `exchange_kept`, `Exchange::reply_claim` | `overmind/src/society.rs` | the pins; `bears` of every person at every exchange of the pin scenario equals the old function's list and order | needs 3S2a; `-Measure` over seeds 1 to 5 within 1.5 times the time of `main`, the same table otherwise | strong |
| 3S2e | `group.rs` on claims: the twins of section 2 hold the code; the frame functions convert and call them; `group_correction_claim` sorts by `(contradiction, Reverse(evidence), Reverse(confidence), claim)` with `Claim`'s order | `overmind/src/group.rs` | the pins and the four tests of the file, each also run on the twin; for each belief set of the pin scenario the frame function and the twin give the same result | needs 3S2a | small |
| 3S2f | `apply.rs` (`party`, `may_state`, the `Tell`, `Believe`, `Remember` and `Rumour` arms read `Op::claim`), `hunt.rs` (`thanks_claim`), `town.rs` (`strength_of`, `add_claim`, `Rumour::claim`); the storage of `Town` stays | `overmind/src/apply.rs`, `hunt.rs`, `town.rs` | the pins; each twin equal to its frame function, the order of `rumours()` after 400 random `add` calls the same through both | needs 3S2a, 3S2b | small |
| 3S2g | `past.rs` on `Held`: `spread` and `learn_deed` write with `Minds::learn_held`, `tell_held` and read with `held`; the builders and the draws stay | `overmind/src/past.rs` | the pins (`from_world`'s `Minds::hash` and the deeds of `past` over 3 seeds) | needs 3S1m; the hash of the minds after `past` and `web` the same | small |
| 3S2h | `record.rs` and `replay.rs`: `spell_claim`, and `Claim::encode` and `Claim::decode` for the token; the `P1|` line and the readable line the same | `overmind/src/record.rs`, `replay.rs` | the pins; a `P1|` line written by `main` (a constant in the test) decodes and replays to the recorded operations; a question about a filled role and `About(65536)` survive `encode` then `decode`; `decode` refuses what the frame's decoder refuses (a test over 50 malformed tokens, equal) | needs 3S2b | small |
| 3S2n | The count and the record: the command of this section in the table of section 13 with the new number (done by the coordinator when merging; not a worker's step) | `docs/lingua.md` | none | the count of shipped code at most 95 | coordinator |

**3S2 after its steps (2026-12-15).** All nine steps merged; the state hashes of five seeds, the pins of `overmind` and `know` and `gate -Full` unchanged after each. Shipped code of `overmind` now names the frame's types 130 times, not at most 95: the twins added doors that take a `Frame` (`group_*`, `known_false`, `Situation.heard`, `Move.topic`, `Op`) while the old ones stay for their callers, so the count rose from 119. It falls when 3S4 and 3G1 move the callers and 4L1 deletes the frame; the measure of 3S2 is that everything stayed the same, and it did. A 30-day run of seed 4 took 2.9 s after 3S2d against 3.2 to 4.3 s before (the filter on the views in `Society::bears`).

Nine steps for workers and one for the coordinator. Order: 3S2p first. Then 3S2a and 3S2b at once (two branches, disjoint files; they need 3S1c and 3S1e, which the merge of 3S1 settles). Then 3S2c, 3S2d, 3S2e, 3S2f and 3S2h at once (five branches, five disjoint sets of files; only the lines of `lib.rs` for the twins can meet, and the merge settles them). 3S2g runs when 3S1m has merged and is independent of the rest. Each step merges alone and leaves everything passing, since until 3S2c nothing in the policy reads a claim, and every twin is called by no one outside `overmind` until 3S4 and 3G1 move. 3S4 needs 3S2 done as the master plan says, and also uses the constructors and `Op::claim` of 3S2b and the twins, which is why they are in 3S2 and not left to it.

#### 5. The risks

| Risk | Where | Guard |
|---|---|---|
| An operation list that changes by one element | `Rules::decide`, `react`; `apply` compares `Op` by `==` and counts them (`MAX_OPS`, the bargain's `position`) | `Op` keeps its fields and `Copy`; 3S2c runs the old policy beside the new over the pin scenario; the record text of every exchange is pinned whole |
| The record or the replay moves | `P1|` token and `Act` index; the `SIT` text | `Claim::encode` is the frame's token; `spell_claim` calls the frame's spelling; a line written by `main` is a constant of 3S2h; `talk::Act::ALL` is not reordered (3S3 must keep it or version the line) |
| `bears` is slower | one conversion per belief per exchange | pre-filter on the views; `-Measure` for 3S2d within 1.5 times |
| A broader contradiction | `contradicts_as_frame` is the one that must be used | `said::clashes` is the only caller of `contradicts_claims`; no code in `overmind` calls `Message::contradicts` |
| A claim with a different order | `group_correction`'s tie by claim; `bears`' sort | `Claim` orders by its view; both sorts tested against the frame's |
| `town` and `app-game` pattern-match on `Op` | `jot.rs`, `request.rs` | `Op` unchanged; any variant change is 4L1's, with the callers in the same packet |
| Two steps edit one file | `lib.rs` (the twin exports) | each step adds only its own `pub use` lines; the merge settles them; every other file has one owner |
| 3S3 changes `Move.topic` or `Act::ALL` while 3S2 is open | the doors of `society.rs`, `rules.rs`, `apply.rs`, `record.rs`; `P1|` | 3S2d lists each door in its report; a `Move.topic` that is a claim deletes one line per door; `P1|` is pinned and 3S3's own packet must keep it equal |
| The aim of 95 is missed | the verbs of `past.rs`, the spelling in `op.rs` | they are named above as staying; a count over 95 is reported with the places, not hidden by moving names into a type alias |
| `world::Belief` still carries a frame | `Situation.bears`, `Minds::beliefs` | out of 3S2; `Held` replaces it for callers that move, and 4L1 deletes the rest |

### 13.3 Moving `talk`, `phrase` and `chronicle` onto MCL (design of 3S3)

Written 2026-12-15 for packet 3S3 of the master plan (lane S, stage 3; done when everything is the same: the chronicle's lines stay the same text). It is a design: no code changed with it. Read with 13.1 (the claim, which this reuses), 13.2 (the same method on `overmind`), 7.1 to 7.3 and `mcl/frame_conv.rs`. 3S3 needs 3S1c (`Claim`) and nothing of 3S2: it changes `talk`, `phrase`, `chronicle` and adds one test file to `app-headless`; no file of `overmind`, `town` or `app-game`.

**Measured for the record (2026-12-15, `main` at 2bb73a8).** The command of 13.1 over the three crates, comments included, case-sensitive, as PowerShell from the repository root:

```
(Select-String -Path crates\talk\src\*.rs,crates\phrase\src\*.rs,crates\chronicle\src\*.rs -Pattern '\b(Frame|Verb|Mode|Ref|When|Where)\b' -CaseSensitive -AllMatches).Matches.Count
```

It gives 265, which is section 13's 7 + 253 + 5. None of the three has a `tests/` folder. By file and by kind (test code is what follows `#[cfg(test)]`):

| File | Uses | Of them in tests |
|---|---|---|
| `phrase/src/sentence.rs` | 115 | 0 |
| `phrase/src/lib.rs` | 138 | 124 |
| `talk/src/lib.rs` | 7 | 2 |
| `chronicle/src/lib.rs` | 5 | 0 |
| `chronicle/src/complete.rs` | 0 | 0 |
| all | 265 | 126 |

So 139 uses are in code that ships and 126 in tests. Steps report both numbers. Unlike 3S1 and 3S2 this packet sets **no aim for the count**, and the reason is measured, not guessed: 115 of the 139 are in `sentence.rs`, which is the rule table of the older composer (the verb forms, the roles in their places, the mode as statement, denial, wish or question), and it reads the fields of the frame to make text. "Everything the same" means that text, so those reads stay until 4L11 puts the composer behind the adapter and 6S1 retires `phrase` (the master plan says "the old one behind a switch"). The count will rise a little (a few new doors name `Frame`); it is reported with the places. The measure of 3S3 is the list of boundary places at the end of section 2. Beside the count: the older talk's `Act` is named in 27 files (section 13), and `Act::name()` is part of the chronicle's text (`MOVE you vad greet plain -`, and `app-trace`'s check `[from, to, "tell", "plain"]` reads it back). What is hashed: `Talk::hash_into` (`asked` and `topics`, each topic by `Frame::hash_into`) and `Circle::hash_into` (members, then each turn with its topic's bytes); both are taken by the state hash of `app-game` (`Game::hash`, the conversation's `c.talk`) and by the digest of the town's group conversations (`town/conversation.rs`). `phrase` hashes and saves nothing; its output is text. `chronicle` hashes and saves nothing: its `sources` is private, binary-searched and never walked or written. What is recorded: the lines (`Chronicle::push` of text built by the callers: `app-game/jot.rs` and `scribe.rs` spell moves with `Act::name()` and `overmind::spell_frame`, the `SIT` and operation lines by `record_phase`), and the `P1|` line of 13.2, in which every act is `act as u8`, the index in `talk::Act::ALL`.

#### 1. What the three crates hold, and what each becomes

| Type or function | Holds today | In 3S3 |
|---|---|---|
| `Move` (`talk`) | actor, target, act, tone, `topic: Option<Frame>`; `Copy`, `Eq`; built by struct literal in 26 places (5 in `town`, 6 in `app-game`, 15 in `overmind`) and matched or copied in about 90 more mentions of `topic` | unchanged: still `Copy`, still a frame; `Move::new` and `Move::claim` (below) |
| `Circle` | members and `turns: Vec<Move>`, handed out by `turns()`; `admits` compares topics by `==`; `hash_into` writes each topic's frame bytes | unchanged (it stores and returns moves; equality and bytes are the view's) |
| `Talk` | `asked: Vec<(Act, Option<Frame>)>`, `topics: Vec<Option<Frame>>`, both private | both hold `Option<Claim>`; `pushed_claim` twin; the hash is the claims' `hash_into`, the same bytes |
| `read`, `weigh`, `contest`, `Reading`, `Standing`, `Weight`, `Outcome` | the topic's `specificity()` and nothing else of meaning | unchanged: a read of the view |
| `Act`, `Tone`, `Group`, `Lever` | 28 acts in a fixed order, 4 tones, the menu rows and the lever of each act | unchanged, same order, same names; `Act::mcl` (below) |
| `phrase::Utterance` | `claim: Option<Frame>`, `evidence`, `source`, `confidence`, `about`; no `Copy`; a struct literal in 3 callers of `app-game` | unchanged; `with_claim` and `claim_of` |
| `phrase::Notice` | `Copy`, `Eq`; `Fact(Frame)` and `Talk(Frame)`; kept in the town's board state (`Source::Town(n)`) | unchanged; `Notice::fact`, `Notice::talk`, `Notice::claim` |
| `plain`, `say`, `say_trade`, `notice`, `heed`, `greet_up`, `Cx`, `sentence.rs` | frames in, text out | unchanged text; `plain_claim`; one reader `face` |
| `chronicle::Chronicle.sources` | `Vec<((PersonId, Frame), EventId)>`, sorted, first source kept | `((PersonId, Claim), EventId)`; twins `source_claim`, `set_source_claim` |
| `Event`, `Kind` (19 words), `spell`, `parse`, `Log`, `Complete`, `Fault`, `Chronicle::{push, len, lines_from, discard_through}` | text only | untouched |
| `app-trace` | reads lines | untouched (its reads are text) |

**Choice: no new type; the `Claim` of 3S1c as it is; the frame stays in every signature a caller holds; and these crates never change a message.** Three reasons. First, `talk`, `phrase` and `chronicle` do no operation on meaning. Over the whole of them the only things done with a frame are: compare two for equality (`Circle::admits`, `Talk::admits`, `Talk::pushed`), hash one, read its specificity, use one as a sort key (`sources`), and read its fields to make English (`sentence.rs`). `covers`, `merge`, `contradicts` and `blur` are not called anywhere in them. By the rule of 13.1 ("the view is read, the message is changed") all of this goes to the view; no message is built or read in these crates, so none of the four losses of 13.1 can bite here. What 3S3 gives is the storage type and the doors, so that 4L1 changes one field and one function per crate. Second, `Move` and `Notice` are `Copy` and `Eq` and sit in 26 literals and in the board's state; a `Claim` holds a message and is not `Copy`, so a `Move` of claims would change `town`, `app-game` and `overmind` at once and could not merge alone. This is the reasoning of 13.2 for `Op`, and it **amends one sentence of 13.2**: there the `claim_of(&topic)` at each door of `overmind` was to be deleted by 3S3 when `Move.topic` becomes a claim; it becomes a claim in 4L1, together with the callers, and the doors stay until then (3S2d lists them). What 3S3 adds is `Move::new` and `Move::claim`, so that the callers can move first, as they do for `Op`. Third, the older composer is the one that is kept "behind a switch" (4L11) and retired with the older talk (6S1); building a message reader inside it would be work that is thrown away, while the oracle that 4L1 will need (below) costs one test.

```rust
// crates/talk/src/moves.rs (3S3b)
impl Move {
    pub fn new(actor: PersonId, target: PersonId, act: Act, tone: Tone, topic: Option<&Claim>) -> Move; // topic.map(|c| *c.view())
    pub fn claim(&self) -> Option<Claim>;                                  // self.topic.as_ref().map(Claim::from_frame)
}
// crates/talk/src/talking.rs (3S3c)
impl Talk { pub fn pushed_claim(&self, topic: Option<&Claim>) -> u8; }      // pushed(), on a claim
// crates/talk/src/mclact.rs (3S3d)
impl Act { pub fn mcl(self, topic: Option<&Claim>) -> Option<(lingua::mcl::Act, lingua::mcl::Certainty)>; }
// crates/phrase/src/face.rs (3S3e)
pub(crate) fn face(c: &Claim) -> &Frame;                                    // the one place a claim is read as a frame: c.view()
impl Utterance { pub fn with_claim(self, c: &Claim) -> Utterance; pub fn claim_of(&self) -> Option<Claim>; }
impl Notice    { pub fn fact(c: &Claim) -> Notice; pub fn talk(c: &Claim) -> Notice; pub fn claim(&self) -> Option<Claim>; }
pub fn plain_claim(c: &Claim, today: u32, names: &dyn Names) -> String;     // plain(face(c), today, names)
// crates/chronicle/src/lib.rs (3S3f)
impl Chronicle {
    pub fn source_claim(&self, who: PersonId, claim: &Claim) -> Option<EventId>;
    pub fn set_source_claim(&mut self, who: PersonId, claim: &Claim, event: EventId);
}
```

Each constructor builds the same value as the struct expression; each reader gives a claim whose view equals the field. The direction of the twins is the reverse of 13.2 on purpose: in `phrase` and `chronicle` the code is written on the frame, the twin reads the view and calls it, so a frame function never builds a message (the book, the board and the bubbles call `plain` and `say` at every redraw, and the chronicle's `source` at every learnt line). `Talk` is the one place where the stored form changes, and there too a lookup by frame compares through `Claim::view()` and builds nothing; a message is built once per `note` (once per exchange) and once per `set_source` that inserts.

The map of acts (3S3d), by the sentence of 7.1 and `lingua::mcl::Act`; the certainty is Sure unless said:

| `talk::Act` | `mcl::Act` | Note |
|---|---|---|
| Greet, Introduce, Thank, Praise, Tease, Insult, Warn, Confirm, Deny, Request, Offer, Accept, Refuse, Promise, Insist, Threaten, Invite, Dismiss | the act of the same name | |
| Apologise | Apologise | |
| TakeLeave | Farewell | |
| Tell, Vouch | Assert | Vouch asserts trust: the content is the caller's, the map gives the act only |
| DontKnow | Assert | certainty `DontKnow` |
| Gossip | Report | |
| Console | Comfort | |
| AskToJoin | Invite | with Invite, the one place two acts map to one |
| Ask | AskIf, or AskWh | AskWh when there is no topic or the topic's mode is `Asks(_)`; AskIf otherwise (a statement, or `AsksIf`) |
| Give | none | an operation, not an act (7.1) |

**Which hashes move: none in 3S3.** `Game::hash`, the town's digests, the `P1|` line, the lines of the chronicle (every word and every number) and `golden/` stay as they are after every step; a step that moves one is wrong and is not merged. The one move belongs to 4L1: when `Frame` is deleted `Talk::hash_into` and `Circle::hash_into` take their topic bytes from the message, so `Game::hash` and the group digest change once, the coordinator re-records them with `UPDATE_GOLDEN=1` together with the ones of 13.1 and 13.2, and `Move.topic` becomes `Option<Claim>` (so `Move` drops `Copy`, and the 26 literals and the doors of `overmind` follow in that packet). 3S3c prepares it: `Talk::hash_into` is the only place in these crates that reads a claim for its bytes, with a test that pins it.

#### 2. The boundary

3S3 touches `talk`, `phrase`, `chronicle` and their `Cargo.toml`, plus the pins. Each of `talk`, `phrase` and `chronicle` gains the dependency `know` (acyclic: `know` depends on `kernel`, `world` and `lingua` only), and `talk` also `lingua` (for the map of acts). `app-trace` takes `know` and `lingua` through `chronicle` without a line of its own changing; if the build weight of the trace tool matters, moving `Claim` below `know` is a cleanup for later and changes nothing here. No caller changes. Every public signature stays. Twins, added so that callers can move later:

| Function | In 3S3 | Later |
|---|---|---|
| `Move { .. }` literals; `mv.topic` | same; `Move::new`, `Move::claim` | `town`, `app-game`, `overmind` (and its doors) move to them with 3S4, 3G1 and 3S7; `Move.topic` becomes a claim in 4L1 |
| `Talk::pushed(Option<Frame>)`; `Talk::{admits, note}` (take `&Move`) | same; `pushed_claim` | `overmind/society.rs` with 3S7 or 4L1 |
| `Circle::{admits, note, hash_into}` | same | 4L1 (bytes from the message) |
| `read`, `weigh`, `contest` | same | none; they read `specificity` |
| `Act::{name, group, ALL}`, `Tone` | same; `Act::mcl` | 3S7 (the `say` operation takes an MCL act through the map), 6S1 (the older talk retired) |
| `phrase::plain(&Frame, ..)`, `say(&Utterance, ..)`, `notice(&Notice, ..)` | same; `plain_claim`, `Utterance::with_claim`, `Notice::fact` and `talk` | `app-game` (`book.rs`, `request.rs`, `converse.rs`, `bubbles.rs`, `game.rs`) with 3G1, `town` (`board.rs`, `request.rs`) with 3S4; the composer behind the adapter with 4L11 |
| `Chronicle::{source, set_source}` (`&Frame`) | same; `source_claim`, `set_source_claim` | `app-game/journal.rs`, `scribe.rs`, `jot.rs` with 3G1 |

The places where a frame, a verb or an act must still be touched after 3S3, and who does it: `Move.topic`, `Notice::{Fact, Talk}`, `Utterance.claim` (4L1, with their callers); `face` and every read of the frame's fields in `sentence.rs` (4L11 replaces the composer; if 4L1 comes first, `face` becomes `to_frame(c.message())` through the legacy reader that lingua keeps, and the oracle test of 3S3e is what says that this is safe); `Talk::hash_into` and `Circle::hash_into` (4L1); the `sources` order (4L1; it is not walked, so nothing else follows); `talk::Act` (below).

**The older talk's `Act` stays, and gets a map: 3S3 decides, and does not replace it.** `talk::Act` is 28 values that give the menu its rows (`group`), the player its words (`name`), and the contest its lever (`lever`): a game type of the older talk, not a language type. It cannot be replaced by `mcl::Act` without losing the lever and the menu, and it cannot be re-ordered or re-numbered without moving `act as u8` in the `P1|` line, in `Talk::hash_into`, in `Circle::hash_into` and in `Game::hash`, and `Act::name()` in the text of the chronicle and the check of `app-trace`. So in 3S3: the type, its order, its names and its numbers are pinned and unchanged; `Act::mcl` is added as the total map above (one `None`, for `Give`); 7.3's "one set of acts" is reached when the callers speak `mcl::Act` (3S7 for `Op::Say`, 6S1 for the older talk), after which the type is deleted with the talk. The `Act` that `overmind` uses (in `rules.rs`, `society.rs`, `Op::Say`, `P1|`) is therefore part of 3S3 for the decision and of 3S7 and 6S1 for the move; it is not part of 3S2, because 3S2 would have forced this decision first and changed a recorded token for no gain in meaning (13.2 says the same), and 3S2 did not touch it.

#### 3. What the conversion loses that the three crates need

The losses of 13.1 section 3 apply as they are. Those the three crates meet, and the ones that are new:

| # | Loss or gap | Why these crates need it | Closed by |
|---|---|---|---|
| 1 | A question about a role it also fills loses that value in the message (13.1, loss 3); `About(65536)` saturates | `Talk.asked` and `topics` count and compare questions (`pushed`, the repeat of an `Ask`); two questions that differ only in the filled role are two frames and one message. `plain` says questions | `Claim` equality is the view's, so `pushed` and the repeat rule count as the frame does; `phrase` never says the asked role (`ask_role` skips it), so the text is the same from the view and would be from a message; the oracle of 3S3e counts the inexact claims and asserts the number of 13.1 (2,869 of 7,121 for that set) so that a drift is seen |
| 2 | `Message`'s `Eq`, `Ord` and `Hash` spell the text and its order is not the frame's | `sources` is sorted and binary-searched; `Circle::admits` and `Talk::admits` compare | `Claim` orders and compares by its view; no message is compared with `==` or `<` in these crates |
| 3 | A claim hashes by the view's bytes only after 3S1c; a message has none that equal the frame's | `Talk::hash_into`, `Circle::hash_into` | `Claim::hash_into` (the frame's bytes, pinned by 3S1c); the hash of `Talk` is pinned by 3S3p and 3S3c |
| 4 | The message has no source, sureness or evidence in a `Claim` | `Utterance.evidence`, `source`, `confidence` choose the hedge and the "I heard from" lead | they stay in `Utterance` beside the claim, as `Belief` does in 13.1; `Act::mcl` gives the certainty `DontKnow` for that one act and Sure for the rest |
| 5 | `talk::Act` has no MCL twin for `Give`, and `Ask` and `Vouch` depend on content | `Act::mcl` | the map above, tested total with one `None`; `Vouch`'s content is the caller's; `Ask` is told by the topic |
| 6 | The English wording is not in the message | `sentence.rs` | it stays in `phrase` over the view until 4L11; the lines are pinned as text, so a change that is not meant shows at once |
| 7 | An act is a number in three places | `P1|`, `Talk::hash_into`, `Circle::hash_into` | `Act::ALL` is not reordered or extended in 3S3; a test pins the order and the 28 names |

#### 4. The steps

The model is the smallest that can do the step with its interface and test given here; every step in this packet is small because the interface is exact, and the risk is in the pins, which is why they come first. Every step finishes with `scripts/gate.ps1 -Fast` clean, the pins of 3S3p and 3S3q unchanged, `golden/` and `docs/ui-baseline` unchanged (the coordinator runs `-Full`, and `-Measure` for 3S3c and 3S3f), and reports the count of the command above, split as in the table. Every function moved keeps its old frame form as a test oracle until the end of its step. The differential set of frames is the one of `know/tests/claim_diff.rs` (the generator is copied into each test file that needs it; one shared copy is a cleanup).

| Id | What it does | Owns | Its test | Done when | Model |
|---|---|---|---|---|---|
| 3S3p | Pins the present behaviour of the three crates before anything moves. `talk`: the 28 acts (name, group, lever through `read`, index in `ALL`) and 4 tones; `read`, `weigh` and `contest` over every act, tone, a topic of each kind (none, a deed, a feeling, a question, a question about a filled role, a denial) and 3 seeds of draws; `Talk` (`admits`, `note`, `pushed`, `wall`, `over`, `hash_into`) over 300 scripted moves; `Circle` (`join`, `leave`, `admits`, `note`, `hash_into`) over 300. `phrase`: `say` over every act, tone, wits in {0, 5, 8}, a tense and a calm speaker, evidence in {none and the four kinds}, confidence in {10, 40, 90}, a claim in {none and 60 frames covering every verb and every mode}, 3 seeds; `say_trade`, `notice` (all nine kinds), `plain` (every verb in every mode), `heed`, `greet_up`. `chronicle`: `spell` and `parse` of every kind in every shape, `Log::check` and `check_complete` on good and bad logs, `Chronicle` with `discard_through` and 400 random `set_source` calls against a reference map (first source kept) | `talk/tests/pin.rs`, `phrase/tests/pin.rs`, `chronicle/tests/pin.rs` (new), `golden/talk-pin-*.txt`, `phrase-pin-*.txt`, `chronicle-pin-*.txt`, and `golden` as a dev-dependency in the three `Cargo.toml` | per group one `Hash64` digest line and, beside it, a readable sample (every 50th line of the grid, so a diff shows what changed); `phrase` also writes every distinct line of the 60 frames at wits 5, calm, seed 1; values recorded once from `main` into the golden files with `golden::check` | passes on `main`; these files never change again unless a step says so | small |
| 3S3q | Pins the lines of a real run: `Town::new(&Params { seed, .. }, Journal::on(..), None)` and `run_days(6)` for seeds 1 to 3 (the options as `main` passes them for `--log`), then the lines of `town.journal.lines_from(0)` | `app-headless/src/lines_pin.rs` (new; a test only, `#[cfg(test)] mod lines_pin;` is the one line added to `main.rs`), `golden/chronicle-pin-lines.txt` | the count of lines per `Kind` (in `Kind::ALL` order); the digest of all the lines; the first line of every kind present, whole; the first `MOVE`, `HEARD`, `LEARNT`, `OP` and `SIT` lines whole; `Log::read(..).check()` empty; the state hash of the run | passes on `main`; unchanged by every later step. It is a deviation from the owns column (`app-headless` is not 3S3's); it adds a test file only | small |
| 3S3a | Splits `talk/src/lib.rs` into `act.rs` (`Group`, `Act`, `Tone`, `Lever`), `moves.rs` (`Move`, `Circle`), `contest.rs` (`Reading`, `Standing`, `Weight`, `Outcome`, `read`, `weigh`, `contest`, `scaled`) and `talking.rs` (`Talk`); `lib.rs` keeps the docs, `pub use` of every public name, and the tests; bodies byte for byte; adds `know` and `lingua` to `talk/Cargo.toml` (unused yet) | `talk/src/*.rs`, `talk/Cargo.toml` | the pins and `cargo test -p talk`; every public path (`talk::Act`, `talk::Move`, `talk::Talk`, `talk::read`, ...) still resolves, shown by `overmind`, `town`, `app-game` and `phrase` building untouched | the moved code is identical (the worker lists each item and its new file); the count does not change | small |
| 3S3b | `Move::new` and `Move::claim` | `talk/src/moves.rs`, `talk/tests/move_diff.rs` (new) | over the set: `Move::new(.., Some(&c))` equals the struct expression, `Move::claim` is `Claim::from_frame` of the topic and `None` for none; `Move` is still `Copy` (a function that needs `T: Copy`) and `size_of::<Move>()` is unchanged | needs 3S3a, 3S1c; all equal | small |
| 3S3c | `Talk` on claims: `asked` and `topics` hold `Option<Claim>`, built once in `note` (a lookup by frame compares through `Claim::view()` and builds nothing); `pushed_claim`; `hash_into` through `Claim::hash_into` | `talk/src/talking.rs`, `talk/tests/talk_diff.rs` (new) | over 400 scripted moves with topics from the set: the old `Talk` kept in the test as a copy (`TalkOld`) and the new give the same `admits`, `pushed`, `pushed_claim`, `wall`, `over`, `exchanges` and `hash_into` bytes after every move | the pins; needs 3S3a; `-Measure` over seeds 1 to 5 within 1.5 times the time of `main`, the same table otherwise | small |
| 3S3d | `Act::mcl` | `talk/src/mclact.rs` (new), `talk/src/lib.rs` (`mod mclact;`, one line) | the table of section 1: total over `Act::ALL`; exactly one `None` (Give); every `Some` act is in `mcl::Act::ALL`; each row as written, `Ask` with no topic, a statement, `AsksIf` and `Asks(Role::Agent)`; `Act::ALL` order and the 28 names are those of the golden file of 3S3p | needs 3S3a | small |
| 3S3e | `phrase` on claims: `face.rs` with `face`; `Utterance::{with_claim, claim_of}`, `Notice::{fact, talk, claim}`, `plain_claim`; `know` in `phrase/Cargo.toml`; `lib.rs` and `sentence.rs` read through `face` where they take a claim and are otherwise unchanged | `phrase/src/face.rs` (new), `phrase/src/lib.rs`, `phrase/Cargo.toml`, `phrase/tests/claim_diff.rs` (new) | over the set and every mode: `plain_claim(&from_frame(f))` equals `plain(f)`; `Utterance::with_claim` then `say` equals `say` of the literal over the grid of 3S3p; `Notice::fact(c)` equals `Notice::Fact(*c.view())`; **the oracle for 4L1**: for every exact claim `to_frame(c.message())` equals `face(c)`, and `plain` of it gives the same text; the count of inexact claims is asserted | the pins; needs 3S1c; the lines of 3S3p the same | small |
| 3S3f | `chronicle` on claims: `sources` keyed by `(PersonId, Claim)`; `source_claim`, `set_source_claim`; `source` looks up by comparing views (no message built), `set_source` converts only when it inserts; `know` in `chronicle/Cargo.toml` | `chronicle/src/lib.rs`, `chronicle/Cargo.toml`, `chronicle/tests/claim_diff.rs` (new) | 400 random calls through the frame functions and through the twins against the reference map of 3S3p: the same answers, first source kept; `discard_through` keeps sources; `Chronicle` and every line spelled by `spell` unchanged | the pins, including the lines of 3S3q; needs 3S1c; `-Measure --log` within 1.5 times | small |
| 3S3n | The count and the record: the command of this section in the table of section 13 with the new number (done by the coordinator when merging; not a worker's step) | `docs/lingua.md` | none | the count reported with its places; the list of boundary places at the end of section 2 is the measure | coordinator |

**3S3 after its steps (2026-12-15).** All eight steps merged; the pins of the three crates, the lines of a real run (`golden/chronicle-pin-lines.txt`), the state hashes of five seeds and `gate -Full` unchanged. Shipped code names the frame's types 142 times (139 before): `phrase` 131 (the old composer's rules), `talk` 6, `chronicle` 5. Found: 198 questions about a filled role word differently from the message than from the view (counted in `phrase/tests/claim_diff.rs`), for 4L1.

Eight steps for workers and one for the coordinator. Order: 3S3p and 3S3q at once (two branches, disjoint files; 3S3q does not need 3S3p). Then 3S3a, 3S3e and 3S3f at once (three branches in three crates; 3S3e and 3S3f need only the pin of their own crate and 3S1c). Then 3S3b, 3S3c and 3S3d at once (three branches, three files of `talk`, which 3S3a made separate; only the `mod` line of `lib.rs` is shared and the merge settles it). `Cargo.lock` changes in three places and the merge regenerates it. Each step merges alone and leaves everything passing: until a caller moves, nothing outside the three crates reads a twin, and every twin is a reader of the view. 3S4, 3G1 and 3S7 may use the constructors and twins as soon as they merge, which is why they are here and not left to those packets.

#### 5. The risks

| Risk | Where | Guard |
|---|---|---|
| The chronicle's text changes by a word | `Act::name()`, `Kind::word()`, `spell_frame`, `act_word`, the tone names | 3S3p pins the 28 act names, the 19 kind words and the format; 3S3q pins the lines of three real runs; no step touches `app-game` or `overmind` |
| A hash moves | `Talk::hash_into`, `Circle::hash_into`, therefore `Game::hash` | 3S3c compares the bytes with the old `Talk` after every move and 3S3q pins the state hash of the run; `Claim::hash_into` is the frame's bytes (3S1c) |
| The act numbers change | `P1|`, the two hashes | `Act::ALL` is pinned in order and in names; `Act` is not touched except by `mcl` (a new file) |
| A recorded line stops verifying | `P1|` through `overmind::replay` | 3S3 changes nothing `overmind` reads except through unchanged signatures; the pins of 3S2p are run in the gate of each step |
| The map of acts is taken for the whole of the move | `Act::mcl` | it gives the act and the certainty only; `Vouch`'s trust, `Gossip`'s source and `Give`'s operation are the content of 3S7; the note in the table says so |
| A text that reads the message differs by one word | `face` at 4L1 | the oracle of 3S3e now, over every exact claim; the inexact ones (a question about a filled role) are counted; `ask_role` does not say the asked role, so the text is the same either way |
| Slowness: a message built per call | `Talk::note`, `set_source`; `plain` at every redraw | frame functions compare through the view and build nothing; a message is built once per exchange and once per new source; `-Measure` for 3S3c and 3S3f (with `--log`) within 1.5 times |
| `Move` copied across crates stops being `Copy` | the 26 literals | `Move` is not changed; 3S3b tests `Copy` and the size |
| `app-trace` reads a word that moved | `semantic.rs` (`tell`, `plain`) | the words come from `Act::name` and the tone names, pinned |
| The build of the three crates gets heavy | `talk`, `phrase`, `chronicle` now compile `know` and `lingua`; so does `app-trace` | accepted; no cycle; moving `Claim` lower is a later cleanup, not a step here |
| Two steps edit one file | `talk/src/lib.rs` | 3S3a moves the code first; the steps after it own different files; only the `mod` line meets |
| The count is read as the measure | 139 shipped, 126 in tests | stated above: no aim; a rise is reported with the places, and 115 of the uses are the old composer's rules |

### 13.4 Moving `town` onto MCL (design of 3S4)

Written 2026-12-15 for packet 3S4 of the master plan (lane S, stage 3; done when everything is the same). It is a design: no code changed with it. Read with 13.1 (the claim and `Held`, which this reuses), 13.2 (the same method on `overmind`, whose twins `town` now calls), 13.3 (`Move::new`, the notice and chronicle twins), 7.2, and `mcl/frame_conv.rs`. 3S4 needs 3S1 and 3S2 (the master plan says so) and uses 3S3b and 3S3e; all five are merged. It changes `town` only (and `Cargo.toml` of no crate: `know`, `lingua`, `overmind`, `talk` and `phrase` are already dependencies of `town`).

**Measured for the record (2026-12-15, `main` at 9eeae25).** The command of 13.1 over `town`, comments included, case-sensitive, as PowerShell from the repository root (`town` has no `tests/` folder; test code is `tests.rs` and what follows the first `#[cfg(test)]` module of a file):

```
(Select-String -Path crates\town\src\*.rs -Pattern '\b(Frame|Verb|Mode|Ref|When|Where)\b' -CaseSensitive -AllMatches).Matches.Count
```

It gives 493: **371 in code that ships and 122 in tests**. Section 13 says 427, which is its script's count over the 17 files that import the frame; the other 66 hits are in 11 files that never name the frame (`motive.rs` 22, `speech.rs` 21, `fixtures.rs` 6 for a struct of its own called `Where`, `floor.rs` 4, `commitment.rs` 3, `wait.rs` 3, `admit.rs` 2, `project.rs` 2, and one each in `handle.rs`, `organic.rs`, `scheduler.rs`) and are other words: doc comments that start "When" or "Where", `minds::Mode`, words in strings. By file (shipped / in tests):

| File | Uses | Of them in tests | What the file does with meaning |
|---|---|---|---|
| `weigh.rs` | 61 | 0 | reads: threat, nearness, vagueness, what a person could fill; builds the intents that fit |
| `request.rs` | 59 | 0 | builds wishes and deeds, compares them (`does`, `same_wish`, its own `belies`) |
| `minds.rs` | 44 | 23 | none: the 21 shipped hits are `minds::Mode` (rules, net, compare), not the frame's |
| `board.rs` | 39 | 0 | stores a claim on every note; builds 5 frames; one `covers`; sorts deeds |
| `tests.rs` | 33 | 33 | tests |
| `approach.rs` | 30 | 7 | reads a need; stores one frame; hashes it |
| `intent.rs` | 25 | 0 | the intent's frames; `question`; spelling |
| `register.rs`, `record.rs` | 22, 22 | 0, 11 | one dispute's frames; the recorded decision line |
| `talk.rs` | 18 | 6 | which belief to tell; one `covers` |
| `report.rs` | 16 | 0 | frames in every `What`; spelling |
| `lib.rs`, `happen.rs`, `hunt.rs`, `act.rs`, `conversation.rs`, `review.rs` | 13, 12, 11, 10, 6, 6 | 0 | doors, one builder each, one `merge`, two `covers` and two `contradicts`, the group telling |
| 11 files that never name the frame | 66 | 42 | other words (above) |
| all | 493 | 122 | |

Of the 347 shipped hits in the 17 files, 21 are `minds::Mode` and about 25 are in comments, so the frame is named about 300 times in code that ships. For the record, the same command over `overmind` now gives 160 in `src` (118 shipped, 42 in tests; 13.2 gave 142 before its steps), and 318 more in its new `tests/` folder.

What is hashed, saved and recorded. **Hashed**, every frame by `Frame::hash_into`, in `Life::hash` (`intent_hash` of every plan, each posted warning, each request's `want` and `by`), `Approaches::hash_into` (the pending belief), `Conversations::hash_into` (the circle's turns, the pending move's topic), `Dispute::hash_into`, `hash_reasons`, and `domain_hash` (every note's claim and the board's `Notice::Fact` and `Talk`); `domain_hash` takes `Society::hash` and so `Minds::hash` of 13.1. **Saved:** nothing of `town` holds a frame in a save (`Living`, `Ledger`, `Projects`, `Things` do not). **Recorded:** the line `TOWN-CHOICE-1|...` of `ChoiceRecord::encode`, in which the weighed frame, every option and every choice carry `Frame::encode`'s token and which `app-headless` checks through `ChoiceRecord::decode` and `Will::choose`; and the chronicle's text, spelled by `Intent::spell` and `report::Act::spell` through `overmind::spell_frame` and written by `app-game/scribe.rs`. A recorded line from an older build must still verify. `recall.rs` (the stories), `living.rs`, `ledger.rs`, `household.rs`, `project.rs`, `culture.rs`, `wait.rs`, `shift.rs` and the rest of "the living world" of the master plan's row hold no frame at all: 3S4 has nothing to move in them (the two purses are 3S10's, and are no meaning).

#### 1. What `town` holds, and what each becomes

The frame enters `town` in six ways, and only the last two compute on meaning: it is *carried* (a field that is kept, compared, hashed and passed on), *built* (a `Frame::new(..)` or a builder of `world::social`), *read* (a role, a verb or a mode decides a rule), *written* (a `Belief { .. }` literal given to `Minds::learn`), *recorded* (hashed, encoded or spelled), and *compared by meaning* (`covers`, `merge`, `contradicts`, and the belief functions of `know` and the group functions of `overmind`). The last is about eleven sites in all of `town`: `board.rs` (`o.covers(d)` over the deeds), `weigh.rs` (`p.covers(f) || f.covers(p)` over the posted frames), `talk.rs` (`keeps_for_own`: a warning in a plan covers the frame), `act.rs` (`merge` and `specificity`, to find a fuller account to ask for), `review.rs` (two `covers`, two `know::contradicts`), `conversation.rs` (`group_catch`, `group_correction`, `group_hear`), and the calls of `minds.holds`, `holds_account`, `account_of`, `has_seen`, `concerns` and `worn_in_telling` (about 50 places).

| Type or function | Holds today | In 3S4 |
|---|---|---|
| `Intent` (`Tell`, `Warn`, `Ask`, `Post`, `Request`), `Plan`, `Weighing.frame`, `ChoiceRecord` | `Frame`; `Intent` is `Copy` and `Eq`, built and matched by `weigh.rs`, `act.rs`, `talk.rs`, `record.rs` and matched by `app-headless/verify.rs`; `Weighing` is compared in `ChoiceRecord`'s round trip | unchanged, still frames; constructors and `Intent::claim`, `Weighing::claim` (below) |
| `Note.claim`, `Posted.claim`, `Draft.claim`, `Request.want`, `Request.by`, `Step.told`, `Appeal.subject`, `Dispute.missing` | `Frame` or `Option<Frame>`; `Copy` where they are; read by `app-game` (`r.want.verb`, `same_wish`, `phrase::plain(&r.want)`) and by `ending.rs` (`Dispute` by value) | unchanged; `Note::claim_of`, `Request::want_claim`, `Step::told_claim` |
| `What` (`Learnt`, `Seen`, `Told`, `Paper`, `Rumour`, `Faded`, `Entry`, `Deed`, `GroupTold`), `Cause::{Source, Claim}`, `report::Act::Asked.got` | `Frame`; matched by `app-game/scribe.rs`, `Cause::Source` resolved by `Chronicle::source` | unchanged; `What::claim`, `Cause::claim`, `Report::claim` |
| `Reason.claim` (`review.rs`), `Pending.belief` (`approach.rs`) | private `Frame` and `Belief`, copied by value | `Reason` holds a `Claim` (the only private field that `covers` and `contradicts` read); `Pending` stays |
| `Life::weigh(who, Frame, cx)`, `start`, `stay_away`, `tellable`, `tell`, `keeps_for_own`, `post`, `post_request`, `done`, `found_out`, `asked`, `warn`, `posted_up`, `killed`, `begin_public_telling`, `group_turn` | `Frame` in and out, all crate-private or called by `app-game` through `Life` | the code moves into twins that take `&Claim` (`weigh_claim`, `stay_away_claim`, `tellable_claim`, ...); the frame function converts once at the door and calls it |
| `weigh.rs`: `threat`, `nearness`, `vague`, `could_fill`, `press`, `Scene::options`, `request` | `&Frame`, read-only | the twins `threat_claim`, `nearness_claim`, `could_fill_claim`, `press_claim`, `Scene::options_claim` hold the code; they read the view |
| `Frame::new(..)` and `world::social::{incident, feels, deed}` (about 20 sites) | frames built in `board.rs`, `request.rs`, `register.rs`, `weigh.rs`, `happen.rs`, `hunt.rs` | `claims.rs` (3S4a): one builder per kind of claim; the builders of `world::social` are wrapped (3L3 gives MCL builders later) |
| `Belief { .. }` literals given to `minds.learn` (7 shipped: `board.rs` 2, `hunt.rs` 1, `register.rs` 2, `request.rs` 2) | `world::Belief` | `Held` and `Minds::learn_held` (3S1m) |
| `minds.holds`, `beliefs`, `learn`, `tell_account_reported`, `witness_reported` | frames | `held`, `all_held`, `learn_held`, `tell_account_held`, `witness_held`; the rest below |
| `Move { .. }` literals (`conversation.rs` 2; `motive.rs` and `tests.rs` in tests) | `talk::Move` | `Move::new` (3S3b) |
| `Society::town.strength`, `.add`, `.rumours()` | `Frame`, `Rumour.claim` | `strength_of`, `add_claim`, `Rumour::claim()` (3S2f) |
| `spell_frame` in `Intent::spell` and `report::Act::spell` | the frame | `spell_claim` (3S2b), the same text |
| `recall.rs`, `living.rs`, `ledger.rs`, `household.rs`, `project.rs`, `culture.rs`, `wait.rs`, `shift.rs`, `minds.rs`, `snapshot.rs`, `state.rs` (no frame of its own: it hashes `Notice` and the notes' claims, which stay frames) | no frame | untouched |

**Choice: no new type. `town` uses the `Claim` of 3S1c and the `Held` of 3S1m as they are, and every type a caller holds keeps its frame.** The reasons are those of 13.2 and 13.3 and they are stronger here. First, the types that carry a frame are `Copy` and `Eq` and are matched or read in `app-game` and `app-headless` (`What`, `Cause`, `Intent`, `Request`, `Note`, `Step`, `Dispute`); a `Claim` holds a message and is not `Copy`, so a `What` of claims would change `app-game/scribe.rs` and every pattern at once and could not merge alone. Second, `town` computes little on meaning (about eleven sites above): the greater part of its 300 uses is rules over the view, that is, a verb, a mode or a role deciding a number (`threat`, `need_remains`, `nearness`, `belies`, `does`, `same_wish`), and by the rule of 13.1 ("the view is read, the message is changed") those reads stay on the view. A rule that is written over `claim.view().verb` is not on MCL in any sense that matters; it is a door that 4L1 rewrites once the frame is gone, and the design does not pretend otherwise. Third, the hashes, the order of notes and deeds, and the recorded token are all the frame's, and `Claim` gives them byte for byte. So what 3S4 does is, in order of size: make every function that compares by meaning take claims; put every builder in one file so that 4L1 changes one place; write beliefs through `Held`; call the twins of `overmind`, `talk` and `phrase` that 3S2 and 3S3 made for this packet; and add twins at each public place so that `app-game` (3G1) can move without design. An option, which the coordinator may take and the steps do not wait for: restore the readers that 3S1o would have added to `Claim` (`day()`, `spot()`, `person(role)`, `is_fact()`, `verb_is(&[Verb])`), which would turn the reads of `weigh.rs` and `board.rs` into `c.day()` and shorten them; the steps are the same either way.

```rust
// crates/town/src/claims.rs (3S4a). pub(crate) except where marked; the one file of town that names a verb to build a claim.
use know::claim::Claim;  use overmind::claim_of;
pub(crate) fn needs_help(by: Option<PersonId>, place: PlaceId) -> Claim;                 // board: Need, agent person or Town, Help, At(place)
pub(crate) fn offers_help(who: PersonId, to: PersonId) -> Claim;                           // board: Offer who to Help
pub(crate) fn offers_stores(who: PersonId, place: PlaceId) -> Claim;                       // board: Offer, Stores, At(place)
pub(crate) fn needs_item(who: PersonId, item: u8, place: PlaceId) -> Claim;                // board: Need, Item, At(place)
pub(crate) fn killed_beast(beast: u8) -> Claim;                                            // board: Cause::Claim(Kill patient Beast)
pub(crate) fn offered_on(taker: PersonId, with: PersonId, thing: Thing, day: u32) -> Claim; // request: Offer ... on(Day)
pub(crate) fn lie_of(liar: PersonId, victim: PersonId, day: u32) -> Claim;                 // request: Lie ... on(Day)
pub(crate) fn wish_to_kill(beast: u8, by: PersonId) -> Claim;                              // weigh: Kill Someone Beast Wants(Person)
pub(crate) fn wish_of(r: &Request, backer: PersonId) -> Claim;                             // lib::on_board: want with Wants(backer)
pub(crate) fn gives_help(guest: PersonId, worker: PersonId) -> Claim;                      // register
pub(crate) fn missing_bread(worker: PersonId, work: PlaceId, day: u32) -> Claim;          // register: Steal Someone ... At(work) on(Day)
pub(crate) fn gives(thing: Thing) -> Claim;                                                // record, hash: Give thing
pub(crate) fn kills(who: PersonId, beast: u8, place: PlaceId, day: u32) -> Claim;          // hunt
pub fn attack_claim(sim: &Sim, beast: u8, who: PersonId, at: Pos, day: u32) -> Claim;     // happen; attack_frame returns its view
pub(crate) fn incident_claim(kind: u8, place: PlaceId, day: u32) -> Claim;                 // wraps world::social::incident
pub(crate) fn feeling_claim(a: PersonId, f: Feeling, b: PersonId) -> Claim;                // wraps world::social::feels
pub(crate) fn deed_by_claim(want: &Claim, doer: PersonId) -> Claim;                        // Request::deed_by
pub(crate) fn does(held: &Claim, deed: &Claim) -> bool;                                    // request: same verb, victim, exact doer, a fact
pub(crate) fn belies_kill(seen: &Claim, claim: &Claim) -> bool;                            // request's own rule, below
pub fn same_wish_claim(a: &Claim, b: &Claim) -> bool;                                      // same_wish(&Frame, &Frame) calls it
pub fn question_of(c: &Claim) -> Claim;                                                    // intent::question on the view, wrapped
```

Each builder gives the claim of the frame the old expression gave (`Claim::from_frame` of it), so its view `==` the old frame. Nothing here builds a message by hand: until 4L1 deletes the frame, a builder is the frame expression plus the one door `claim_of`, and 4L1 turns each into an MCL builder with the old expression as its test. `does`, `belies_kill`, `same_wish_claim`, `question_of` and `deed_by_claim` edit or compare roles (`Frame { agent: .., mode: Fact, place: Unknown, time: Unknown, ..want }`); they read and rebuild on the view, since MCL has no edit-a-role operation yet; that is the one gap 4L1 closes (loss 1 below). The twins at the public places, all `pub`:

```rust
impl Intent    { pub fn tell(to: PersonId, c: &Claim) -> Intent; pub fn warn(c: &Claim) -> Intent; pub fn ask(of: PersonId, c: &Claim) -> Intent;
                 pub fn post(c: &Claim) -> Intent; pub fn request(want: &Claim, reward: u16) -> Intent; pub fn claim(&self) -> Option<Claim>; }   // 3S4b
impl Weighing  { pub fn claim(&self) -> Claim; }                                                                                              // 3S4b
impl Note      { pub fn claim_of(&self) -> Option<Claim>; }   impl Posted { pub fn claim_of(&self) -> Claim; }                                // 3S4f
impl Request   { pub fn want_claim(&self) -> Claim; pub fn deed_by_claim(&self, doer: PersonId) -> Claim; pub fn by_claim(&self) -> Option<(PersonId, Claim)>; } // 3S4g
impl What      { pub fn claim(&self) -> Option<Claim>; pub fn whole(&self) -> Option<Claim>; }  impl Cause { pub fn claim(&self) -> Option<Claim>; }   // 3S4j
impl Step      { pub fn told_claim(&self) -> Option<Claim>; }                                                                                  // 3S4j
pub fn holders_claim(soc: &Society, c: &Claim) -> usize;   pub fn threat_claim(c: &Claim) -> u32;   pub fn same_wish_claim(a: &Claim, b: &Claim) -> bool;
```

Each constructor builds the same value as the struct expression (it stores the view); each reader gives a claim whose view equals the field. As in 13.2 and 13.3 the direction is: the frame function converts once at its door and calls the twin that holds the code; the twin never builds a frame it was not given. `What::claim` gives the frame of `Learnt`, `Told`, `Paper`, `Rumour`, `GroupTold`, `Entry`, `Deed` (the `claim` field), of `Seen` (`took`) and of `Faded` (`was`); `whole` gives `Learnt.whole`, `Told.whole` and `Faded.now`.

**Which hashes move: none in 3S4.** `Life::hash`, `domain_hash`, `Approaches`, `Conversations`, `Dispute`, the reasons' hash, the `TOWN-CHOICE-1` lines, every chronicle line of `golden/chronicle-pin-lines.txt`, `golden/town-eight-lines.txt`, `town-minds.txt`, `headless-probe.txt` and `docs/ui-baseline` stay as they are after every step; a step that moves one is wrong and is not merged. Every stored frame keeps `Frame::hash_into` (a hash site never builds a message: `Life::hash` is called at every state hash and a conversion per note would cost for nothing); a stored claim (`Reason`) hashes through `Claim::hash_into`, the same bytes. The one move belongs to 4L1: when the frame is deleted `Life::hash`, `domain_hash` and the others take their claim bytes from the message (as 13.1 and 13.2 say), `Intent`, `Weighing`, `Note`, `Request`, `What` and `Cause` hold claims and lose `Copy` with their patterns in `app-game` and `app-headless`, `TOWN-CHOICE-1` becomes `TOWN-CHOICE-2` (the message's text) and the reader keeps version 1 through the legacy reader of the frame's token that 13.2 asks lingua to keep, and the coordinator re-records once, together with the moves of 13.1, 13.2 and 13.3. 3S4b prepares it: `Claim::encode` and `Claim::decode` are the only places in `record.rs` that read a token, each pinned by a test.

#### 2. The boundary

3S4 touches `town` only; no caller changes (`app-game`, `app-headless`); every public signature stays. Twins, added so that callers can move later:

| Function | In 3S4 | Later |
|---|---|---|
| `town::attack_frame`, `same_wish`, `question`, `holders`, `threat`, `nearness`, `could_fill`, `press`, `Scene::options` | same; call `attack_claim`, `same_wish_claim`, `question_of`, `holders_claim`, `threat_claim`, ... | `app-game/game.rs`, `request.rs` move with 3G1 |
| `Life::{weigh, post_request, ...}` crate-private frame forms | same; call the twins (`weigh_claim`, `stay_away_claim`, ...) | the coordinator deletes a frame form that nothing calls at 3S4n |
| `Intent`, `Weighing`, `Note`, `Posted`, `Request`, `What`, `Cause`, `Step` | same; the constructors and readers of section 1 | 3G1 moves `scribe.rs` and `request.rs` to the readers; 4L1 changes the fields |
| `ChoiceRecord::{encode, decode}` | same bytes, written and read through `Claim::encode` and `decode` | 4L1 (version 2) |
| `Intent::spell`, `report::Act::spell` | same text, through `spell_claim` | 4L1 (from the message) |

The places where a frame, a verb or an act must still be touched after 3S4, and who does it: the fields of the first four rows of section 1 and their `Copy` (4L1, with the patterns of `app-game/scribe.rs`, `request.rs`, `jot.rs` and `app-headless/verify.rs`); the hash sites (4L1); `Notice::Fact` and `Talk` in the board's state (4L1; the builders use `Notice::fact` and `Notice::talk` of 3S3e); the builders of `world::social` that `claims.rs` wraps (3L3); the reads of the view in `weigh.rs`, `approach.rs`, `request.rs`, `board.rs` (4L1, or the readers of the option above); `minds.concerns`, `account_of`, `has_seen`, `worn_in_telling` and `absorb_account` (13.1 gave no twins for them: `town` calls them with `c.view()` and converts what comes back with `claim_of`, the rule "the view is read"; the coordinator may add the twins to `know/src/held.rs` and the steps do not wait); `minds.fade`, whose `Faded` carries frames into `What::Faded` (unchanged, 4L1).

**The older talk's `Act` is not part of 3S4.** `town` names it in `conversation.rs` (`Act::Tell` and `Act::Confirm` in the group's turns, beside `use talk::{Act, Move, Tone}`; note that `crate::Act` of `report.rs` is another type with the same name), in `snapshot.rs` (`Policy::react(.., Option<talk::Act>)`, a test policy) and in two tests. 13.3 decided that the type, its order, its names and its numbers stay until the callers speak `mcl::Act` (3S7 for `Op::Say`, 6S1 for the older talk), and that the `Act` which `overmind` uses is part of 3S3 for the decision and of 3S7 and 6S1 for the move, not of 3S2; the same holds one layer up: 3S4 does not touch `Act`, and the only thing it changes in these files is that the two `Move { .. }` literals of `conversation.rs` become `Move::new` (3S4h), which keeps the act as it is.

**Which of `town`'s English types belong to 3S4: none; and where they go.** The five files that name `lingua::english` (`reply.rs`, `motive.rs`, `speech.rs`, `admit.rs`, `floor.rs`; 132 uses in section 13) hold no frame: a grep of `Frame` in them gives nothing, and the hits of the command in them are other words (above). Their types, `Content`, `Utterance`, `SpeechPlan` and `Analysis`, are the adapter of 2L9 (section 13: "that is where the adapter sits"); `frame_conv` converts frames and does not touch them. They cannot move in 3S4 for a second reason: what they should become is a message that the plan carries, and that needs the `say` operation (3S7) and the reader's output (3S8), neither of which exists; moving them first would force those two designs into this packet and break "done when everything is the same". The split:

| File | English types and state claims | Belongs to | Why |
|---|---|---|---|
| `reply.rs` (61 K) | `SpeechPlan`, `Content`, `Utterance` built as the answer; `Deed::Promise { what: Content }`; `open_offers`; one `admit` call with a `Claim` | 3S7 | the answer is "a reply returns operations with `say` in MCL, worded through the adapter"; the row owns `reply.rs` |
| `motive.rs` (157 K) | `Candidate.plan: SpeechPlan`, `Candidate.claim: Option<admit::Claim>`, the words of a mutter, an ask, a tell; `note_heard(&Analysis)` | 3S7 for the plans (a self-started line); 3S5 second half for `Candidate.claim`; 3S8 for `note_heard` | three different things in one file: what is said, the state it asserts, what is heard |
| `admit.rs` | `admit(plan, Option<Claim>, view, intent)`, `Claim { key, value }`, `Truth`, `audit` | 3S5 second half | the state a plan asserts is "passed beside the plan"; to read it from the message the plan must carry its message, which 3S7 makes; hence 3S5's second half follows 3S7 (the master plan says so) |
| `speech.rs` (160 K) | `Analysis`, `HeardSpeech`, `Engine::analyse`, `repair`, `Chat` | 3S8 | the reader's output enters memory as MCL with its source and sureness; the row owns `speech.rs` |
| `floor.rs` | `Act` (a warning may break the floor) and `Concept` (a topic that makes a bystander join); in no hash | 3S7 for the act; 3S8 for the topic | it reads a candidate's act and a heard line's topic and nothing else; it has no frame and no hash |

None of the five is in 3S4's step list, so 3S4 and 3S5b, 3S7 and 3S8 can run in any order without a shared file except `lib.rs`.

**Known faults, recorded and not fixed here.** (1) A mutter's claim differs from its words (master plan, row 3S5): `motive.rs` builds "I need wheat" (or, by `pick`, "nobody brings me wheat") for `Candidate.plan`, while `Candidate.claim` is the state key of the work place's stock with the value the cook believes (`Claim { key, value: Some(own) }`); `admit` therefore tests a claim the plan does not say. The side-passed claim cannot be read from the message until the plan carries one and the mutter says what it claims: 3S5b and 3S7, not 3S4. (2) `request.rs`'s `belies` is not `Frame::belies` of `world`, nor the `said::belies` of 13.2: it counts an attack as harm as well as a ruin, and it does not ask that the claimed kill be a fact (`world`'s asks both). The rules give different answers for an attack by the beast and for a claim that is a denial; the town's is the broader. 3S4a keeps the town's rule as `belies_kill`, with a test that names the cases in which the two differ; making them one is a change of behaviour and a decision for a later packet. (3) The records of a speech decision that do not replay (row 3S9) are `overmind`'s and are not met here.

#### 3. What the conversion loses that `town` needs

The losses of 13.1 section 3 and 13.2 section 3 are closed by 3S1a to 3S1m and 3S2a to 3S2h and apply as they are. Those that `town` meets, and the new ones:

| # | Loss or gap | Why `town` needs it | Closed by |
|---|---|---|---|
| 1 | MCL has no operation that edits one role of a message (`Frame { agent: .., mode: Fact, place: Unknown, ..want }`; `question` blanks the agent or the place and sets `Asks`; `.mode(Mode::Not)`; `.on(..)`, `.at(..)`) | `Request::deed_by`, `same_wish`, `intent::question`, `Dispute::count`, `weigh::request`, `lib::on_board`, and every builder that adds a place or a day to a frame | these edit the frame and wrap it (`claims.rs`); each is tested equal to the old expression over the set and on the vague references (`Unknown`, `SomeBeast`, `Unspecified`, `Someone`); 4L1 needs `set_role` and `drop_role` on messages in `lingua::mcl` or a rewrite of each site, and the old expression is its oracle |
| 2 | `Message::contradicts` is broader than the frame's (13.1, loss 2) | `review.rs` (`know::contradicts` twice) | `know::contradicts_claims` of 3S1e, never `Message::contradicts` |
| 3 | `Frame::belies` and town's own `belies` have no message form and differ | `request::find_out` | `claims::belies_kill` reads the views (known fault 2) |
| 4 | `know` has no claim-taking `concerns`, `account_of`, `has_seen`, `worn_in_telling`, `absorb_account` (13.2, loss 4) | `weigh.rs` (`concerns`), `review.rs`, `talk.rs`, `conversation.rs`, `register.rs` | the view, with the answer converted back by `claim_of`; the answer is the frame's by construction |
| 5 | A claim is not `Copy`, and `from_frame` builds a message | `Life::weigh` runs for every belief a person newly holds, over every posted frame; `board.rs` runs `notices` each morning over every belief of every person | the filter first rejects on the views with the test `Claim::covers` starts with (verb and mode), and converts only what passes; `-Measure` for 3S4c, 3S4d and 3S4f within 1.5 times the time of `main`; if over, the fix is a cheaper pre-filter, never a cache keyed by frames |
| 6 | The order of frames and of claims; `Message`'s `Eq` and `Ord` spell the text | `deeds.sort()` and `contains`; `talk.sort_by(.. a.claim.cmp(&b.claim))`; `posted.contains(&want)`; `r.claim == claim`; `turn.topic == Some(claim)`; `Plan.intent ==` | the fields stay frames, so these compare frames; where a claim is compared (`Reason`) it orders and equals by its view; no message is compared with `==` or `<` |
| 7 | The question about a filled role and `About(65536)` do not round-trip (13.1, loss 3) | `question` builds `Asks(Agent)` with the agent blanked and `Asks(Place)` with the place blanked, so the role is never also filled; `Thing::Coins` is 16 bits | `exact` and the fallback; 3S4a tests that every `question_of` and every builder is `exact()` |
| 8 | A `Belief` has no account, and `Held` has none | `register.rs` writes into accounts (`absorb_account`, `holds_account`, `tell_account_reported`) | `held_account`, `tell_account_held` and `absorb_held` exist; `absorb_account` has no twin and is called with `held.belief()` (item 4) |
| 9 | The line `TOWN-CHOICE-1` has the frame's token in four places | `app-headless/verify.rs`, `ChoiceRecord::replay` | `Claim::encode` is the frame's token; a line written by `main` is a constant of 3S4b and decodes and replays |

#### 4. The steps

The model is the smallest that can do the step with its interface and test given here. Every step finishes with `scripts/gate.ps1 -Fast` clean, the pins of 3S4p unchanged, `golden/` and `docs/ui-baseline` unchanged (the coordinator runs `-Full`, and `-Measure` for 3S4c, 3S4d and 3S4f), and reports the count of the command above, split as in the table. Every function moved keeps its old frame form as a test oracle until the end of its step; a frame form that nothing calls afterwards stays until 3S4n deletes it, so that each step merges alone. The differential set of frames is the one of `know/tests/claim_diff.rs` (the generator is copied into each test that needs it) widened by the vague references of loss 1. A step that finds a `Belief { .. }` literal in its files writes it through `Held` and `learn_held` and says so.

| Id | What it does | Owns | Its test | Done when | Model |
|---|---|---|---|---|---|
| 3S4p | Pins the present behaviour before anything moves. A run: seeds 1 to 3, a generated world of 44 and 16 people, `Life::new`, `enable_group_conversations`, `record_choices(true)`, the old speech mode, 8 days driven by a `Timeline` copied from `app-headless` (`minute` is `Life::tick`, `morning` is `Life::morning`, `resolve` drains the happenings into `Life::happening`). Scripted scenes through the crate-private calls, which is why the file is in the crate and not in `tests/`: the request through `post_request`, `back`, `take_up`, the answer, `done`, and `find_out` with a false kill claim; `open_dispute` and `read` with and without submit; `stay_away` then `review` after a belief that covers, one that contradicts and one that is gone; `begin_public_telling` and `group_turn` in a group of four with a private turn; `weigh` of 30 frames (each of the 20 verbs in each mode at three places, a deed, a feeling, a need, a wish); `question` of 20 vague frames | `town/src/pin.rs` (new, `#[cfg(test)] mod pin;` one line in `lib.rs`), `golden/town-pin-run.txt`, `town-pin-scenes.txt`, `town-pin-records.txt` | per day `domain_hash`, `Life::hash`, the count of reports per `What` kind, a digest of `{:?}` of the day's reports, of the board's notes, of `requests()` and of every `plans(who)`; the first day whole; `take_records()` as lines (the first 40 whole, the rest by digest); each scene's `{:?}` and hash after every call; `Intent::spell` and `Act::spell` of every variant, with a `Names`; the values recorded once from `main` with `golden::check`; and the existing pins named in section 1 run unchanged | passes on `main`; this file never changes again unless a step says so | small |
| 3S4a | `claims.rs`: the builders and helpers of section 1, `mod claims;` (one line in `lib.rs`), not yet used by the town | `town/src/claims.rs` (new, with its tests), `lib.rs` (one line) | over the set and the vague references: each builder's view equals the frame the old expression gave; every result is `exact()`; `does`, `same_wish_claim`, `deed_by_claim` and `question_of` equal the old functions; `belies_kill` equals the old `belies` of `request.rs` and the test lists the cases in which it differs from `Frame::belies` (an attack by the beast; a claim that is a denial); `attack_claim`'s view equals `attack_frame`'s result for 3 seeds | all equal; needs 3S1c | strong |
| 3S4b | `Intent` and its record: the constructors and `claim`, `Weighing::claim`, `question_of`; `record.rs` through `Claim::encode`/`decode` (a frame is wrapped once at the door of `encode`); `Intent::spell` through `spell_claim` | `town/src/intent.rs`, `record.rs` | each constructor equals the literal; `claim()` is `Some` for exactly the five variants and its view equals the field; `Intent` is still `Copy` and `size_of` the same; a `TOWN-CHOICE-1` line written by `main` (a constant) decodes, re-encodes to the same bytes and replays; 50 malformed lines refused as before; `spell` text equal | the pins; needs 3S1c, 3S2b | small |
| 3S4c | `weigh.rs` on claims: `threat_claim`, `nearness_claim`, `vague`, `could_fill_claim`, `to_people`, `wish`, `press_claim`, `Scene::options_claim`, `request`; `options` converts `f` once and filters `posted` on the views before `covers`; the intents are built with the constructors of 3S4b and the wish with `wish_to_kill` | `town/src/weigh.rs` | the pins; for every frame of the set and 3 seeds' worlds `options_claim` equals `options` in list and order, `press_claim` equals `press`, `threat_claim` equals `threat` | needs 3S4a, 3S4b; `-Measure` over seeds 1 to 5 within 1.5 times the time of `main`, the same table otherwise | small |
| 3S4d | Reasons and telling: `review.rs` (`Reason.claim: Claim`, `supported`, `review` through `Claim::covers` and `contradicts_claims`, `stay_away_claim`, `hash_reasons` through `Claim::hash_into`) and `talk.rs` (`tellable_claim`, `keeps_for_own_claim`, `tell_claim`, `pass_on_inner`; the rumour through `strength_of` and `add_claim`; the belief through `learn_held`) | `town/src/review.rs`, `talk.rs` | the pins; the hash of the reasons equal to the old over 400 scripted changes; `tellable` and `tell` equal over the pin scenario; the tests of `talk.rs` also on the twins | needs 3S4b; `-Measure` the same | strong |
| 3S4e | Acting on an intent: `act.rs` (`warn`, `asked` with `Claim::merge` and `specificity`, `posted_up`, `own_attack_today`), `approach.rs` (`need_remains` on a claim; `Appeal` and `Pending` stay frames), `hunt.rs` (`killed`, the claim through `kills`, the belief through `learn_held`), `happen.rs` (`attack_claim`; `attack_frame` returns its view) | `town/src/act.rs`, `approach.rs`, `hunt.rs`, `happen.rs` | the pins; `asked` gives the same fuller frame over the beliefs of the pin scenario; `need_remains` equal over the set and 3 worlds; the hash of `Approaches` unchanged | needs 3S4a, 3S4b | small |
| 3S4f | The board: `Note::claim_of`, `Posted::claim_of`, `holders_claim`, `notices` (deeds compared and sorted as frames, `covers` on claims behind the same pre-filter; the claims built by the builders; `Notice::fact` and `Notice::talk`), `sightings` and `wear` (beliefs through `learn_held`), `post`, `beast_of` | `town/src/board.rs` | the pins; the notes of 40 mornings of 3 seeds equal in text, claim, order and id; `domain_hash` unchanged | needs 3S4a; `-Measure` the same | strong |
| 3S4g | Requests and the dispute: `Request::{want_claim, deed_by_claim, by_claim}`, `post_request`, `known_done`, `done`, `find_out` (through `belies_kill`), `found_out` (through `lie_of` and `Op::remember`), `same_wish`; `register.rs` (`Dispute` stays a frame inside; the builders; `stay_away_claim`; the account functions with `held.belief()` where item 4 says) | `town/src/request.rs`, `register.rs` | the pins; the lifecycle scene of 3S4p equal at every call; the `Op` of `found_out` equals the old; `Dispute::hash_into` unchanged | needs 3S4a, 3S4d | small |
| 3S4h | The group telling: `conversation.rs` converts the frame once, calls `group_catch_claim`, `group_hear_claim` and `group_correction_claim`, compares `topics_overlap` on the view, builds its two moves with `Move::new`, keeps `Conversations::hash_into` | `town/src/conversation.rs` | the pins; the group scene of 3S4p turn by turn: the same reports, the same pending move, the same hash; `Move::new` equals the literal | needs 3S4d | small |
| 3S4j | The door and the reports: `Life::weigh_claim` (the frame form converts and calls it; `start` and `on_board` through the twins and the wish builder), `Step::told_claim`, `What::{claim, whole}`, `Cause::claim`, `Report::claim`, `Act::spell` and `Intent::spell` through `spell_claim`, `holders`; `state.rs` and `intent_hash` stay frames | `town/src/lib.rs`, `report.rs`, `state.rs` | the pins; every report of the pin run has `claim()` equal to its field's `Claim::from_frame`, and `None` exactly where the field is `None` or absent; the text of every `spell` equal | needs 3S4b, 3S4c, 3S4d | small |
| 3S4n | The count and the record: the command of this section in the table of section 13 with the new number; delete the crate-private frame forms that nothing calls (the compiler names them) (done by the coordinator when merging; not a worker's step) | `docs/lingua.md` | none | the count reported with its places; the list of boundary places at the end of section 2 is the measure | coordinator |

Ten steps for workers and one for the coordinator. Order: 3S4p first. Then 3S4a and 3S4b at once (two branches, disjoint files). Then 3S4c, 3S4d, 3S4e and 3S4f at once (four branches, four sets of files: `weigh.rs`; `review.rs` and `talk.rs`; `act.rs`, `approach.rs`, `hunt.rs` and `happen.rs`; `board.rs`). Then 3S4g, 3S4h and 3S4j at once (`request.rs` and `register.rs` need `stay_away_claim` of 3S4d; `conversation.rs` needs `keeps_for_own_claim` and `tellable` of 3S4d; `lib.rs`, `report.rs` and `state.rs` need 3S4b, 3S4c and 3S4d). The only shared file is `lib.rs`: 3S4p adds `mod pin;`, 3S4a adds `mod claims;`, 3S4j owns the rest, and the merge settles the lines. Each step merges alone and leaves everything passing, since until 3S4j nothing outside a file reads a twin and every twin reads the view. 3S6, 3S7, 3S8, 3S5b and 3G1 may use the constructors and twins as soon as they merge, which is why they are here and not left to those packets.

**What the count will do.** No aim is set for the count, for the reason 13.3 gives and for one measured here: 61 of the shipped uses are in `weigh.rs` and 59 in `request.rs`, rules that read the view, and the builders that move into `claims.rs` are still in the crate. The count will not fall in 3S4; it is expected to stay within about 15 percent of 371 shipped (a few new doors name `Frame`, the builders move but stay). It is reported with the places. The measure of 3S4 is that everything stayed the same, and the list of boundary places at the end of section 2.

#### 5. The risks

| Risk | Where | Guard |
|---|---|---|
| A hash moves | `Life::hash` (intents, posted, requests), `domain_hash` (notes), `Approaches`, `Conversations`, `Dispute`, reasons | no hash site builds a message; every stored frame keeps `Frame::hash_into`; a stored claim hashes through `Claim::hash_into`; 3S4p pins the per-day hashes of 3 seeds and the scenes; the existing goldens run in every gate |
| The recorded decision stops verifying | `TOWN-CHOICE-1`, `ChoiceRecord::replay`, `app-headless/verify.rs` | `Claim::encode` and `decode` are the frame's token; a line written by `main` is a constant of 3S4b and must decode, re-encode to the same bytes and replay; 4L1 versions it |
| An intent list changes by one element or one place in the order | `Scene::options`, the weighing, `ChoiceRecord` equality | `Intent` keeps its fields and `Copy`; 3S4c compares `options_claim` with `options` over the set and the worlds of 3 seeds; the records of the run are pinned whole |
| The chronicle's text changes by a word | `Intent::spell`, `Act::spell`, `scribe.rs` through `What` | `spell_claim` calls the frame's spelling; `What` and `Cause` are not changed; `golden/chronicle-pin-lines.txt` runs in every gate |
| The order of the board or the deeds changes | `deeds.sort()`, `contains`, `retain(.. covers ..)`, the rumours' tie by `claim.cmp` | the fields stay frames, so they sort as frames; a claim compared orders by its view; 3S4f compares the notes of 40 mornings in order |
| A broader contradiction, or a different `belies` | `review.rs`, `request::find_out` | `contradicts_claims` only; `belies_kill` is the town's own rule with a test that lists where it differs from `world`'s (known fault 2); nothing in `town` calls `Message::contradicts` |
| Slowness: a message built per call | `Life::weigh` (once per learnt belief, over the whole board), `notices` each morning, `review` per change, `asked` over a listener's beliefs | the filter on the views first, then the conversion of what passes; frames that are only stored are never converted; `-Measure` for 3S4c, 3S4d, 3S4f within 1.5 times |
| A belief written with a different field | the 7 `Belief { .. }` literals through `Held` | `learn_held` equals `learn` (3S1m); every belief of the pin run is compared by `Minds::hash` after each day |
| A caller's pattern breaks | `app-game/scribe.rs`, `request.rs`, `jot.rs`, `app-headless/verify.rs` match `What`, `Cause`, `Intent`, `Request` | none of these types changes; every addition is a method or a function; no step edits `app-game` or `app-headless` |
| `Claim` meets `admit::Claim`, `report::Act` meets `talk::Act` | `motive.rs`, `reply.rs`; `conversation.rs` | no file of 3S4 imports `admit::Claim`; `know::claim::Claim` is named by its path in the files that also name another `Claim`; 3S5b renames `admit::Claim` before the two meet in one file; `conversation.rs` keeps `use talk::Act` and `crate::Act` apart as it does |
| The reads of the view are taken for the move | the 300 uses | stated above: the count is not the measure; the boundary list is, and it names what 4L1 must still do |
| A twin for `know` is wanted while 3S4 runs | `concerns`, `account_of`, `has_seen`, `worn_in_telling`, `absorb_account` | the steps call them with the view and do not wait; if the coordinator adds the twins to `know/src/held.rs`, each call is one line to change in its step |
| Two steps edit one file | `lib.rs` | `mod pin;` and `mod claims;` are one line each; 3S4j owns the rest; every other file has one owner |
| 3S5b, 3S7 or 3S8 change a file of 3S4 while it is open | `lib.rs` (`Life::say`), `motive.rs`, `reply.rs` | the five English files are in no step of 3S4; the only shared file is `lib.rs`, and the merge settles it |

**3S4 after its steps (2026-12-15).** All ten worker steps merged (3S4p, a, b, c, d, e, f, g, h, j); after each the town pins, the golden files and the state hashes of five seeds over ten days were unchanged. The same command, split the same way (`tests.rs`, `pin.rs` and what follows the first `#[cfg(test)]` module are tests), now gives 853: **329 in code that ships** (371 before) and 524 in tests (122 before; the pins, the old forms kept as oracles and the tests over the set). The shipped count falls less than in 13.1 because the twins sit beside their doors and `claims.rs` names the frame 38 times in the conversions it wraps; what remains is the list of boundary places at the end of section 2, for 4L1. The coordinator's cleanup: `question_of` was written twice (3S4a in `claims.rs`, 3S4b in `intent.rs`) and is now one function in `claims.rs`; `Life::keeps_for_own` lost its last caller and was deleted (3S4j); `Life::stay_away` and the old `fit` of `context.rs` are kept for tests only; town's own `belies` is the one rule `claims::belies_kill` (3S4g). `attack_frame` still builds the frame and `attack_claim` converts it: the reverse, which 3S4e was asked for, would recurse while `claims.rs` wraps it, so it waits for 4L1.

### 13.5 Moving `app-game` onto MCL (design of 3G1)

Written 2026-12-15 for packet 3G1 of the master plan (lane G, stage 3: "what the player knows, the journal, the board's windows, bubbles, the older demo"; done when everything is the same and the pictures are unchanged). It is a design: no code changed with it. Read with 13.1 (the claim and `Held`, which this reuses), 13.2 (`claim_of`, the constructors of `Op`, `spell_claim`, the twins of `Town`), 13.3 (`Move::new`, `plain_claim`, `Utterance::with_claim`, `Chronicle::source_claim`), 13.4 (the builders and readers of `town`, which `app-game` now calls), 7.2 and `mcl/frame_conv.rs`. 3G1 needs 3S1, 3S2 and 3S3, all merged, and uses the twins of 3S4 as the table at the end of section 4 says; it changes `app-game` only and no `Cargo.toml` (`know`, `overmind`, `phrase`, `talk`, `chronicle` and `town` are already dependencies; `lingua` is not needed, since no message is read or built here).

**Measured for the record (2026-12-15, `main` at 216ec40).** The command of 13.1 over every file of `app-game`, comments included, case-sensitive, as PowerShell from the repository root (`app-game` is a binary crate and has no `tests/` folder; its test code is the modules `*_tests.rs`, `stage*.rs`, `qa_tests.rs`, `demo_tests.rs`, `organic_tests.rs`, `probe/tests.rs`, `side/tests.rs`, and what follows `#[cfg(test)] mod tests {` in a file):

```
(Select-String -CaseSensitive -Path (Get-ChildItem crates\app-game\src -Recurse -Filter *.rs).FullName -Pattern '\b(Frame|Verb|Mode|Ref|When|Where)\b' -AllMatches).Matches.Count
```

It gives 292: **170 in code that ships and 122 in tests**. Section 13 says 200, which is its script's count over the 17 files that import the frame; the other 92 hits are words. Sorted by line (a script, so a floor for the next count and not a proof): in shipped code 115 are the frame's meaning (the type, `Verb`, `Ref`, `Mode`), 30 are doc comments that start with "Where" or "When", 18 are the pixel `platform::Frame`, 6 are `town::minds::Mode` and 1 is an import of the pixel frame; in tests 97 are the frame's meaning, 21 the pixel frame, 2 comments and 2 `minds::Mode`. The frame's meaning in shipped code, by file:

| File | Shipped hits | Of them the frame's | What the file does with meaning |
|---|---|---|---|
| `scribe.rs` | 15 | 15 | writes the town's reports into the chronicle; resolves the cause of a claim (shared with `app-headless`) |
| `bubbles.rs` | 26 | 22 | the talks in view and what the player overheard; how loud a deed is; the words of a telling |
| `jot.rs` | 14 | 12 | the chronicle's lines of exchanges, learning, telling, rumours, deeds, refutations |
| `converse.rs` | 12 | 11 | the composer: topics from what the player knows, the words of a move |
| `known.rs` | 8 | 8 | the people a frame names, and so what the player learns of them |
| `board.rs` | 8 | 8 | reading a note into the player's mind; the player's own hunt claim; the town's steps |
| `journal.rs` | 7 | 7 | the deeds, incidents and tellings the chronicle remembers |
| `request.rs` | 7 | 7 | the requests the player knows, from beliefs and from the town |
| `wild.rs`, `room.rs` | 7, 7 | 6, 6 | deeds the player does (a kill, a gift, an affront, a rescue) built as frames and witnessed |
| `lines.rs` | 5 | 5 | the player's chat lines, each with the claim it carried |
| `game.rs` | 7 | 4 | what the player sees, a talk between two others, the hash |
| `side/chat.rs`, `group_conversation.rs` | 2, 2 | 2, 2 | which journal row a line stands for; the group's transcript and its claim |
| the other 17 files | 43 | 0 | words and the pixel frame |
| all | 170 | 115 | |

`app-game` also names the older talk's `Act` in 13 files and 129 places, tests included (63 of them in `converse.rs`), and `world::Belief` 12 times in shipped code and 18 in tests (3 shipped literals that write a belief into a mind, in `board.rs`, `bubbles.rs` and `game.rs`, and 13 in tests). Two things the other designs did not meet. **First, two of its files are not only its own:** `app-headless/src/main.rs` compiles `journal.rs` and `scribe.rs` by `#[path]`, so a run without a window writes the same lines; those two files can use only what `app-headless` has as dependencies (`kernel`, `world`, `sim`, `chronicle`, `overmind`, `know`, `town`; not `phrase`, `talk`, `lingua`) and cannot name `crate::claims` or `crate::reads`; and `scripts/gate.ps1 -Fast` chooses the crates to test by the changed paths, so it does not test `app-headless` when only these two files change: the steps that touch them run `cargo test -p app-headless` themselves. **Second, `app-game` is a leaf:** nothing outside it holds its types (only `main.rs`, the probe and the tests call into it), so unlike `Op`, `Move` or `What` its own types can change to claims without breaking a caller; the cost is only in its own tests. Beside the count, the baseline of the tests: `cargo test -p app-game --features probe` runs 409 tests, 403 pass and 6 are ignored; the digests of `docs/ui-baseline` (`digests.csv`, 21 rows, and `digests-live.csv`) are checked by `live_tests.rs` and `qa_tests.rs` and carry `Game::hash` in their last column, but nothing pins the text of the chronicle that the game writes (only `app-headless`'s `golden/chronicle-pin-lines.txt` pins the part written through the two shared files), the book's pages, the chat's rows, the composer's menus or what is overheard; 3G1p adds those.

What is hashed, saved and recorded. **Hashed:** `Game::hash` (`session-v3`: `town::domain_hash`, then the game's own state), in which a frame is read by `Frame::hash_into` at six places: `game.rs` for the conversation's `group_claim` and `topic`, for each chat line's `claim`, for each group line's `claim` and for the carried deed, and `bubbles.rs` for each talk in view and each thing overheard; the conversation's `Talk::hash_into` (13.3) is a seventh, inside `talk`. **Saved:** nothing of `app-game` holds a frame in a file. **Recorded:** the chronicle's lines, spelled by `overmind::spell_frame` through `Journal::said` and `Game::said` and written by `scribe.rs` and `jot.rs`; and the decision records (`record_phase`), whose frames `overmind` spells itself. A recorded line from an older build is not read by `app-game` at all.

#### 1. What `app-game` holds, and what each becomes

The frame enters `app-game` in the six ways of 13.4. It is **carried** (a field kept, hashed and passed on: the talks in view, what is overheard, the chat's lines, the open talk's topic, the menu's rows, the chronicle's memory of deeds), **built** (the four deeds of `board.rs`, `wild.rs` and `room.rs`, the question of `converse.rs`, the incident of `journal.rs`), **read** (a verb, a mode or a role decides a rule: `loudness`, `persons_of`, the test for "a feeling of the person addressed", `job_name`, `claim_cause`; about 40 places), **written** (a `Belief { .. }` literal given to a mind: 3 shipped places), **recorded** (spelled into the chronicle, or put into words by `phrase`) and **compared by meaning**. The last is five operations in all of `app-game`: `Journal::deed_event` (`c == claim || c.covers(claim)`, over the deeds), `Hearing::of` (`covers`, over what was overheard), `jot_refutation` (`know::contradicts` and `belies`), `group_conversation::share` (the belief must be the exact claim) and `Entries::row` (the exact claim), plus `same_wish` in `request.rs`. Nothing in `app-game` blurs, merges or builds a message: `lower`, `muffled` and `has_seen` are the mind's.

| Type or function | File | Holds today | In 3G1 |
|---|---|---|---|
| `Journal.deeds`, `.incidents`, `.spoken` | `journal.rs` | `Vec<(Frame, EventId)>`, `Vec<(PersonId, PersonId, Frame, String)>` | frames until 3G1k, then claims; read by twins that compare through the view |
| `Journal::{source, set_source, anyone_source, said, learnt, tell, refuted, rumour, deed_event, claim_cause}`, `write_report` | `journal.rs`, `scribe.rs` | `&Frame`, and the frames inside a `Report` | each gets a twin `*_claim` that holds the code (3G1b); `write_report` reads the report's claim through `What::claim` or a door |
| `Game::{said, jot_learnt, jot_tell, jot_rumour, jot_deed, deed_event}`, `jot_refuted`, `jot_refutation`, `jot_exchange`, `jot_seen`, `jot_done` | `jot.rs` | `&Frame`; patterns on `Op`, `Told`, `Witnessed` | twins `*_claim` (3G1c); the patterns read `Op::claim()`, `Move::claim()` and doors |
| `Line.claim`, `note_line`, `note_catch` | `lines.rs` | `Option<Frame>` | twins `note_line_claim`, `note_catch_claim` (3G1a); the field is a claim in 3G1k |
| `hear_claim`, `hear_spoken_claim`, `persons_of` | `known.rs` | `&Frame` | `hear_of`, `hear_spoken_of`; `persons_of` moves to `reads.rs` (3G1a) |
| `Talk.claim`, `Overheard.claim` (`Copy`), `Spoken`, `Hearing::{of, hash_into}`, `loudness`, `tell_words`, `speak_town`, `hear_town`, `catch_up` | `bubbles.rs` | `Frame`; a `Belief` literal | `of_claim`, `tell_words_claim`; `catch_up` converts once, after its early return; the literal goes through `Held` and `absorb_held` (3G1d); the fields are claims in 3G1k |
| `Conversation.{topic, group_claim}`, `Pick::{Topic, GroupClaim}` (`Pick` is `Copy`), `make_move`, `words`, `Names::label`, `topics`, `known_people`, `about_of`, `player_line`, `GroupLine.claim`, `menu`, `share` | `converse.rs`, `group_conversation.rs` | `Option<Frame>`, `Frame`; `Move { .. }` literals (3); `phrase::Utterance { claim, .. }` literals | `make_move_claim`, `words_claim`, `label_claim`; `Move::new`; `Utterance::with_claim`; beliefs through `all_held`; the fields and `Pick` are claims in 3G1k (3G1e) |
| `beliefs_newest`, `belief_entry`, `learnt_line`, `journal_entries`, `people_entries`, `Entries`, `request_lines`, `requests_here`, `job_name` | `book.rs`, `side/chat.rs`, `request.rs` | `Belief`, `&Frame`, `Request.want` | beliefs as `Held` (sorted by `(acquired, claim)`, which is `Claim`'s order), `plain_claim`, `same_wish_claim`, `Request::want_claim` (3G1f) |
| `hunt_claim`, `read_note`, `town_step`, `pass_on`; `boar_killed`, `carry_home`, `give_meat`, `store_meat`; `intrude` and the tavern rescue; `answer_neighbour`; `witness`, `chat`, `repeat` | `board.rs`, `wild.rs`, `room.rs`, `ending.rs`, `game.rs` | frames built with `world::social::deed`, `Deed { frame, at }`, `tell_reported`, `witness_reported`, `Town::{strength, add}`, `thanks`, `Belief` literals | `claims.rs` builders, `deed_of`, `of_deed`; `tell_held`, `witness_held`, `strength_of`, `add_claim`, `thanks_claim`, `claims::learned` and `absorb_held`; `witness_claim`, `repeat_claim` (3G1g) |
| `shop.rs`, `hints.rs`, `hover.rs`, `view.rs`, `screen.rs`, `windows.rs`, `winter_view.rs`, `pointer.rs`, `probe.rs`, `side/{composer, focus, mod, research, say, slash, status, book}.rs` | | no frame (words, the pixel frame, `Act`, and counts such as `beliefs(..).len()`) | untouched |

**Choice: no new type. `app-game` uses the `Claim` of 3S1c and the `Held` of 3S1m as they are; its two new files hold the builders and the readers; and its stored frames become claims in one last step, because it is a leaf.** The reasons are four. First, as in 13.2 to 13.4, `app-game` computes almost nothing on meaning: five comparisons, no message built or edited; the great part of its 115 uses is a rule that reads the view (a verb, a mode or a role deciding a number or a word), and by the rule of 13.1 ("the view is read, the message is changed") that stays on the view. Second, the claim already gives the frame's order, its hash bytes and its text through `phrase` and `spell_claim`, which is all the chronicle, the book, the chat and `Game::hash` need; a second type would be the frame under another name. Third, unlike `Op`, `Move`, `Notice` and `What`, no caller outside `app-game` holds a stored type of it, so there is no reason to keep a frame in a field after the twins have merged: leaving the fields to 4L1 would put about a dozen types and their patterns in that packet. They change in 3G1k, last, because while the other steps run in parallel a field that changes type changes every file that reads it, and the twins of the other steps are written against the frame fields (comparisons through the view build nothing). Fourth, the claims and the readers go in two files, `claims.rs` and `reads.rs`, so that after 3G1 the frame's types are named in four files only (these two and the two that `app-headless` shares), and 4L1 has nothing else to rewrite in `app-game` except those four.

The rules, which settle every doubt in a step:

1. **The view is read, the message is changed** (13.1). The comparisons of the list above go through `Claim` (`==` is the view's, `covers`, `know::contradicts_claims`); the reads go to the view, in `reads.rs` and nowhere else (and in the two shared files, which cannot use it).
2. **A frame that enters is turned into a claim once, at the door, and passed on as `&Claim`.** The doors are `overmind::claim_of`, the twins of 3S1 to 3S4 (`Held`, `Op::claim`, `Move::claim`, `Note::claim_of`, `What::claim`) and the builders of `claims.rs`. A door that has no twin yet is listed in section 2 and is a one-line change when the twin comes.
3. **The direction of the twins is that of 13.2 and 13.4:** the frame form converts at its door and calls the twin, which holds the code; the twin never builds a frame it was not given. A frame form that nothing calls but a test stays (as `#[cfg(test)]`) until 3G1k; one that nothing calls is deleted there.
4. **What runs every frame reads and builds nothing.** The book's and the chat's models are rebuilt at every redraw, `Hearing::band` runs for every talk in view, `Game::hash` at every state hash: they keep reading the stored frame (or, after 3G1k, the claim's view) as they do today. A message is built where a belief is learnt, a line is noted, a deed is done and a talk is caught, never per frame, and a step that adds a conversion per belief to a redraw (`all_held` does) reports the time (section 5).
5. **A step uses the twins that have merged when it starts, and the frame forms otherwise, and lists each call of the second kind**; 3G1k flips every call on the list.

Added in 3G1a (new files, `pub(crate)`, each reads `c.view()` once and builds nothing):

```rust
// crates/app-game/src/claims.rs: the one file of app-game that names a verb to build a claim; each is claim_of of the old expression.
pub(crate) fn boar_kill(player: PersonId, place: PlaceId, day: u32) -> Claim;                       // board::hunt_claim: Kill, patient Beast(BOAR), At(place), on(day)
pub(crate) fn meat_given(giver: PersonId, to: Option<PersonId>, place: PlaceId, day: u32) -> Claim; // wild: Give meat to a person, or to the town when `to` is None
pub(crate) fn insulted(who: PersonId, owner: PersonId, place: PlaceId, day: u32) -> Claim;          // room::intrude
pub(crate) fn rescued(host: PersonId, who: PersonId, place: PlaceId, day: u32) -> Claim;            // room: the tavern
pub(crate) fn asks_about(of: PersonId, whom: PersonId) -> Claim;                                    // converse::topics: world::social::asks_feeling
pub(crate) fn learned(c: &Claim, percent: u8, evidence: Evidence, hops: u8, now: GameTime) -> Held; // the three shipped Belief literals: teller None, via None, worn 0
pub(crate) fn deed_of(c: &Claim, at: Pos) -> Deed;                                                  // Deed { frame: *c.view(), at }: world's Deed takes a frame
pub(crate) fn of_deed(d: &Deed) -> Claim;                                                           // claim_of(&d.claim())

// crates/app-game/src/reads.rs: what app-game reads off a claim.
pub(crate) fn persons_of(c: &Claim) -> Vec<PersonId>;     // agent, patient and the wanted-by (known.rs)
pub(crate) fn loudness(c: &Claim) -> i32;                 // bubbles.rs: 1 for a warning, -1 for a confidence
pub(crate) fn doer(c: &Claim) -> Option<PersonId>;   pub(crate) fn done_to(c: &Claim) -> Option<PersonId>;   pub(crate) fn subject(c: &Claim) -> Option<PersonId>;
pub(crate) fn is_feeling(c: &Claim) -> bool;   pub(crate) fn is_deed(c: &Claim) -> bool;   pub(crate) fn owes(c: &Claim) -> bool;   pub(crate) fn is_lie(c: &Claim) -> bool;
pub(crate) fn wants(c: &Claim) -> bool;                   // the mode is Wants(_): request.rs
pub(crate) fn feeling_of(c: &Claim, who: PersonId) -> bool; // Feel, and `who` is the doer: converse (twice) and jot
pub(crate) fn hunted(c: &Claim) -> Option<u8>;            // (Kill or Hunt) of a beast: request.rs job_name
pub(crate) fn belies(seen: &Claim, said: &Claim) -> bool; // Frame::belies, a game rule over roles (as said::belies of 13.2)
```

#### 2. The boundary

3G1 touches `app-game` and nothing else. `app-game` has no public API but its binary, so the boundary is of three kinds: the two files `app-headless` shares, the calls from `app-game` into the other crates, and the functions of `app-game` that cross from one step's files into another's.

**The two shared files** (`journal.rs`, `scribe.rs`). Every public signature stays. They gain the twins of section 1 and they may use only `know::claim::Claim`, `know::Held`, `overmind::{claim_of, spell_claim}` and the other crates `app-headless` links. Their reads of the view (`claim_cause`: the feeling, the doer, the one done to, a beast ruining the fields; `deed_event`: `covers`) stay inline, in a private function of `scribe.rs` that names `Verb`, `Ref` and `Feeling`: one of the four files that name the frame after 3G1. A step that changes either file runs `cargo test -p app-headless` and keeps `golden/chronicle-pin-lines.txt`, `golden/town-eight-lines.txt` and `golden/headless-probe.txt` unchanged; `app-headless` itself (its own 13 uses of the frame, in `verify.rs`, `stage.rs` and elsewhere) is not 3G1's, and no row of the master plan gives it to anyone before 4L1: the coordinator assigns it (section 5).

**Calls into other crates**, what they are today and what they become (all twins exist on `main` unless the last column says otherwise):

| `app-game` calls today | After | Twin from | Door until |
|---|---|---|---|
| `minds.beliefs(who)`, `.holds(who, &f)` (14 files) | `all_held(who)`, `held(who, &c)` | 3S1m | |
| `minds.learn`, `.absorb` with a `Belief { .. }` | `learn_held`, `absorb_held` with `claims::learned` | 3S1m | |
| `minds.tell_reported`, `.witness`, `.witness_reported` | `tell_held`, `witness_held` (the same `Deed`) | 3S1m | |
| `minds.lower`, `.muffled`, `.has_seen` | called with `c.view()`; the frame that comes back is wrapped with `claim_of` | none (13.2 loss 4) | permanent until `know` has the twins; 3 places |
| `know::contradicts(&f, &f)` | `know::contradicts_claims` | 3S1e | |
| `soc.town.strength`, `.add`, `overmind::thanks` | `strength_of`, `add_claim`, `thanks_claim` | 3S2f | |
| `overmind::spell_frame`, `Exchange::reply`, `Op { .. }` patterns | `spell_claim`, `reply_claim`, `Op::claim()` | 3S2b, 3S2d | |
| `Move { .. }` literals (3), `mv.topic` | `Move::new`, `Move::claim` | 3S3b | |
| `phrase::plain(&f)`, `Utterance { claim: Some(f), .. }` (4), `Chronicle::source` | `plain_claim`, `.with_claim(&c)`, `source_claim`, `set_source_claim` | 3S3e, 3S3f | |
| `same_wish(&f, &f)`, `Note.claim`, `Posted.claim`, `holders`, `attack_frame` | `same_wish_claim`, `Note::claim_of`, `Posted::claim_of`, `holders_claim`, `attack_claim` | 3S4a, 3S4f | |
| `What`, `Cause`, `Report`, `Step.told` fields (`scribe.rs`, `bubbles.rs`, `group_conversation.rs`, `board.rs`) | `What::{claim, whole}`, `Cause::claim`, `Report::claim`, `Step::told_claim` | 3S4j | `claim_of(&field)`, about 17 places |
| `Request.want` (`request.rs`, 5) | `Request::want_claim` | 3S4g | `claim_of(&r.want)` |
| `Told.contradicted` (a `Belief`), `Witnessed.took` (frames), `Situation.bears`, `Appeal.subject`, `Deed.frame` | `claim_of` of the field | none in `know`, `overmind`, `town` | permanent until those types move; 6 places |

A mind can be asked in two ways that are not the same: `holds` finds the belief that covers or equals the frame, the `belief.claim == claim` of `group_conversation::share` and `Entries::row` is exact equality. The first is `held(who, &c)`; the second is `all_held(who).iter().any(..)` with `Claim`'s `==`, and a step that writes `held` there changes a rule.

**Functions that cross from one step to another** (twins inside `app-game`, rule 3), all `pub(crate)` unless said:

| Function (frame form stays) | Twin | Owner |
|---|---|---|
| `Journal::{source, set_source, anyone_source, said, learnt, tell, refuted, rumour, deed_event, claim_cause}` | the same names with `_claim` (`said_claim`, `source_claim`, ...) | 3G1b |
| `Game::{said, jot_learnt, jot_tell, jot_rumour, jot_deed, deed_event}` | `said_claim`, `jot_learnt_claim`, `jot_tell_claim`, `jot_rumour_claim`, `jot_deed_claim` (takes `Option<&Claim>`), `deed_event_claim` | 3G1c |
| `note_line`, `note_catch` | `note_line_claim`, `note_catch_claim` (take `Option<&Claim>`) | 3G1a |
| `hear_claim`, `hear_spoken_claim` | `hear_of`, `hear_spoken_of` | 3G1a |
| `Game::{words, make_move}`, `Names::label` | `words_claim`, `make_move_claim`, `label_claim` | 3G1e |
| `Game::tell_words`, `Hearing::of` | `tell_words_claim`, `of_claim` | 3G1d |
| `Game::{witness, chat, repeat, hunt_claim, town_step, pass_on}` | `witness_claim`, `chat_claim`, `repeat_claim`, `boar_kill` (a claim), the two steps give `Option<(PersonId, Claim)>` and `Option<Claim>` | 3G1g |

The places where a frame, a verb or an act must still be touched after 3G1, and who does it: `reads.rs`, `claims.rs`, and the reads of the two shared files (4L1 rewrites these four files over the message; each builder has the old expression as its test, each reader the frame's method); the doors of the table above, the last six permanent until `know`, `overmind` and `town` give claim fields; `world::Deed` (`claims::deed_of` and `of_deed` are its two doors; 4L1 changes the type); the frame forms that tests still call (`#[cfg(test)]`, deleted with the tests' own frames in 4L1); `app-headless`'s 13 uses (not 3G1's).

**The older talk's `Act` is not part of 3G1, and not of 3S2 either: it is part of 3S3 for the decision and of 3S7 and 6S1 for the move.** 13.2 and 13.3 settled it for `overmind`, `talk` and `phrase`; the same holds one layer up. In `app-game` `Act` is the composer's menu (`GROUPS` gives each row its acts and `Act::name()` their words: the player's words), the move's act (`Move.act`), a number in `Game::hash` (`c.act as u8`, and `Talk::hash_into`), the word of the chronicle's `MOVE` line (`act_word` in `jot.rs`) and the acts that decide whether a reply ends a talk; it has 28 values in a fixed order that three hashes and the chronicle read. 3S3 kept the type, its order and its names and added `Act::mcl`; the move to the acts of 7.1 needs `Op::Say` on MCL (3S7) and the retirement of the older talk (6S1). The composer's menu on `mcl::Act` is a packet of its own after 3S7, which no row of the master plan has yet (a row 3G8 or part of 6S1; the coordinator decides): until then 3G1 changes the three `Move { .. }` literals to `Move::new`, which keeps the act as it is, and nothing else about `Act`.

**Which hashes move: none in 3G1.** `Game::hash`, the 21 rows of `docs/ui-baseline/digests.csv` and the rows of `digests-live.csv`, the pictures of `docs/ui-baseline` (the pictures do not depend on the hash, and every text in them comes from `plain`, whose twin reads the view), the lines of the chronicle (every word and number), `golden/chronicle-pin-lines.txt`, `golden/town-eight-lines.txt`, `golden/headless-probe.txt` and every pin of 3G1p stay as they are after every step; a step that moves one is wrong and is not merged. Every stored frame keeps `Frame::hash_into` until 3G1k, and a stored claim hashes through `Claim::hash_into`, the same bytes (13.1). The one move belongs to 4L1: when the frame is deleted the six places above and `Talk::hash_into` take their bytes from the message, `Game::hash` changes once, and the coordinator re-records with `UPDATE_GOLDEN=1` the `hash:` column of `digests.csv` and `digests-live.csv` with the goldens of 13.1 to 13.4 (the picture files do not change). 3G1k prepares it: after it the six places call `Claim::hash_into` and nothing else in `app-game` reads a claim for its bytes, each pinned by the hash of 3G1p.

#### 3. What the conversion loses that `app-game` needs

The losses of 13.1 section 3, 13.2 section 3 and 13.4 section 3 are closed by the steps named there and apply as they are. Those `app-game` meets, and the ones that are new:

| # | Loss or gap | Why `app-game` needs it | Closed by |
|---|---|---|---|
| 1 | `know` has no claim twin of `lower`, `muffled`, `has_seen` (13.2, loss 4) | `bubbles.rs` (`catch_up`: what a talk at the edge of hearing leaves), `game.rs` (`witness`: what is seen from beyond the reach of the senses) | the call takes `c.view()` and the answer is wrapped by `claim_of`; the answer is the frame's by construction, and each is once per caught talk or per seen happening, not per frame. The coordinator may add the twins to `know/src/held.rs`; each is then one line to change |
| 2 | `Told.contradicted` is a `Belief`, `Witnessed.took` a `Vec<Frame>`, `Situation.bears` a `Vec<Belief>`, `Appeal.subject` a `Frame`, `Deed` holds a frame | `jot.rs`, `scribe.rs`, `ending.rs`, `wild.rs`, `room.rs` | doors with `claim_of` (6 places); `claims::deed_of` and `of_deed` for `Deed`; none of the types changes in 3G1 |
| 3 | An equality that is not `holds` | `share` and `Entries::row`: the belief must be the exact claim, not one that covers it | `Claim`'s `==`, which is the view's; tested over a belief set that holds a covering claim and not the exact one |
| 4 | `Frame::belies` (a beast seen ruining the fields on or after the day of a claimed kill) and `Frame::contradicts` | `jot_refutation` | `contradicts_claims` of 3S1e (never `Message::contradicts`) and `reads::belies`, which reads the views; the test is the old method over a set with a beast, a ruin before, on and after the kill day, a non-beast, and every mode (the set of 13.2 loss 1) |
| 5 | The order of `(acquired, claim)` that the book and the chat sort by, newest first | the journal page and the rows of the chat | `Claim` orders by its view (13.1); a test that the sort of `all_held` equals the sort of `beliefs` |
| 6 | A claim is not `Copy`; `Pick` and `Overheard` are | the menu's rows are copied out of `menu()` (6 places), `Overheard` is copied out of `hearing.heard` | 3G1k drops `Copy` from the two and adds `.clone()` at the places the compiler names; the tests that compare `o.claim == told` read `*c.view()` or build `Claim::from_frame` |
| 7 | The builders of `world::social` (`deed`, `asks_feeling`, `incident`) return frames | `claims.rs`, and the one in `journal.rs` | wrapped by `claim_of`; the old expression is each builder's test; 3L3 gives MCL builders later |
| 8 | A question about a filled role, `About(65536)` (13.1, loss 3) | `converse::topics` offers `asks_feeling(who, p)` as a topic, and the chat holds the player's `Asks` lines | `claim_of` is total; `exact` is false for the two corners and every operation falls back to the view; 3G1a tests that `asks_about` is exact, and the pins show the topics' labels |
| 9 | The spelling and wording of a claim | the chronicle (`spell_claim`), the book and the chat (`plain_claim`) | both read the view and give the old text; the 198 questions about a filled role that word differently from the message than from the view (13.1, 13.3) never reach `app-game`, since it never reads the message |
| 10 | A conversion where there was none | the book's and the chat's models are built at every redraw: one `Claim` per belief per call with `all_held`, which builds from the frame (`Held::from(&Belief)`) | rule 4; the time is reported in 3G1e and 3G1f (section 5); if over, the fix is `all_held` cloning the claims `Minds` already stores (a change of `know/src/held.rs`, which the coordinator orders), never a cache keyed by frames |

#### 4. The steps

The model is the smallest that can do the step with its interface and test given here. Every step finishes with `scripts/gate.ps1 -Fast` clean and `cargo test -p app-game --features probe` (the probe is not in the gate: 409 tests on `main`), with the pins of 3G1p unchanged, the digests of `docs/ui-baseline`, `golden/` and the pictures unchanged (the coordinator runs `-Full`, and `check.ps1` of `docs/ui-baseline` once after 3G1g and once after 3G1k), and reports the count of the command above, split as in the table of the measure. A step that touches `journal.rs` or `scribe.rs` also runs `cargo test -p app-headless`. Every function moved keeps its old frame form as a test oracle until the end of its step; a frame form that nothing calls afterwards stays (`#[cfg(test)]` when only a test calls it) until 3G1k. The differential set of frames is the one of `know/tests/claim_diff.rs` (the generator is copied into each test that needs it) widened by the verbs and modes `app-game` reads (all 20 verbs in all 6 modes). `app-game` is a binary crate, so every test is a `#[cfg(test)]` module of `src` and the pins write `golden/` through the `golden` dev-dependency it already has. A step that finds a `Belief { .. }` literal in its files writes it through `claims::learned` and `learn_held` or `absorb_held` and says so.

| Id | What it does | Owns | Its test | Done when | Model |
|---|---|---|---|---|---|
| 3G1p | Pins the present behaviour before anything moves: the scenes that the tests of `stage6d`, `stage6e`, `live_tests`, `side/composer`, `group_conversation`, `wild`, `room` and `ending` stage, re-run with the chronicle on, for seeds 1 to 3: a talk in which the player tells, gossips, warns and asks about a held belief, about a person and about "what is new"; the group conversation (listen, join, address, share, leave); a board entry read; a boar killed and carried home; meat given to a person and to the store; an uninvited entry; the tavern rescue; a neighbour's approach accepted and refused; talks in view at each band (`Out`, `Far`, `Middle`, `Near`) with the lowering draws; a telling in view put into words | `app-game/src/pin.rs` (new, `#[cfg(test)] mod pin;` one line in `main.rs`), `golden/app-game-pin-lines.txt`, `-book.txt`, `-hearing.txt`, `-menus.txt` | per scene `Game::hash`; the chronicle (`journal.lines_from(0)`: the first 60 lines whole, the rest by a digest and the count of lines per `Kind`); the chat's lines (`lines.today()`: text, source, thread, the claim spelled with `Frame::spell`); the three pages (`journal_entries`, `people_entries`, `request_entries` at width 560) as lines, and the rows of `side::chat::model` with their entry numbers; `menu()` at every stage and for every act, each row's label and the `{:?}` of its pick, and `known_people()`; `hearing.talks` and `heard` (claim spelled, band, mark, from) and `Hearing::of` over 30 frames; `loudness` of 20 verbs in 6 modes; the values recorded once from `main` with `golden::check` | passes on `main`; this file never changes again unless a step says so | small |
| 3G1a | `claims.rs` and `reads.rs` of section 1 (`mod claims;` and `mod reads;`, two lines in `main.rs`); the leaves that use them first: `known.rs` (`hear_of`, `hear_spoken_of`; `persons_of` moves to `reads.rs`, the frame form calls it) and `lines.rs` (`note_line_claim`, `note_catch_claim`, frame forms call them) | `app-game/src/claims.rs`, `reads.rs` (new, with their tests), `known.rs`, `lines.rs`, `main.rs` (two lines) | over the set: each builder's view equals the frame the old expression gave and is `exact()`; `learned` equals the old literal field by field; `deed_of` then `of_deed` is the identity; each reader equals the frame's method or the old function (kept as the oracle: `persons_of`, `loudness`, `job_name`'s match, `belies`, the three tests of "a feeling of the person addressed"); `hear_of` equals `hear_claim` (the same `known` after both, over 40 claims); `note_line_claim` then `lines.today()` equals `note_line`'s | all equal; needs 3S1c, 3S2a (merged) | small |
| 3G1b | The two shared files on claims: the twins of section 2 in `journal.rs` (`source_claim`, `set_source_claim`, `anyone_source_claim`, which call `Chronicle::source_claim`; `said_claim` through `spell_claim`) and in `scribe.rs` (`learnt_claim`, `tell_claim`, `refuted_claim`, `rumour_claim`, `deed_event_claim`, `claim_cause_claim`); `write_report` reads each report's claim through `What::claim`, `whole` and `Cause::claim` when 3S4j has merged, and through `claim_of` of the field otherwise; the stored `deeds`, `incidents` and `spoken` stay frames | `app-game/src/journal.rs`, `scribe.rs` | a `Journal` built in the test and fed 400 random calls (`set_source`, deeds, incidents, quarrels, tellings) through the frame forms and through the twins: the same answers (first source kept), the same `deed_event` for whole and blurred claims, the same `claim_cause` for a deed, an incident, a quarrel, the ruin of a beast, the trouble, whoever first learnt it, and the morning's snapshot; `said_claim` equal to `said`; a report of every `What` through the old and the new `write_report`: the same lines; `cargo test -p app-headless` | the pins; `golden/chronicle-pin-lines.txt` and `town-eight-lines.txt` unchanged; the list of doors in the report | strong |
| 3G1c | `jot.rs` on claims: the six twins of section 2 and `jot_refuted_claim`; `jot_exchange` reads the topic with `Move::claim`; `jot_refutation` reads `Op::claim()`, `contradicts_claims` and `reads::belies`; `jot_seen` and `jot_done` read `Told.contradicted` and `Witnessed.took` through the doors; the beliefs through `held` | `app-game/src/jot.rs` | the pins (the chronicle of every scene whole); each twin equal to its frame form over the set; `jot_refutation` equal over the pin scenes' decisions | needs 3G1a, 3G1b; the lines the same | small |
| 3G1d | `bubbles.rs` on claims: `reads::loudness`; `Hearing::of_claim`; `tell_words_claim` (`Utterance::with_claim`, `held` for the evidence, the same draw); `speak_town` and `hear_town` read the claim of `What::Told` and `GroupTold`; `catch_up` returns early as it does, then converts the talk's frame once, calls `lower` with the view, wraps the answer, writes the belief with `claims::learned` and `absorb_held` and the line with `note_catch_claim`; `band` and `hash_into` still read the stored frames (rule 4) | `app-game/src/bubbles.rs` | the pins (`golden/app-game-pin-hearing.txt`) and the tests of `stage6e`; `tell_words_claim` equal to `tell_words` over the set and 3 seeds; after the same scripted talks `hearing` and the mind equal the old, and the hash of `Hearing`; `of_claim` equal over a set that includes blurred claims | needs 3G1a, 3G1b; the pins; the lines of 3G1p the same | strong |
| 3G1e | The composer on claims: `make_move_claim` (`Move::new`), `words_claim` (`Utterance::with_claim`, `held`), `label_claim` (`plain_claim`); `topics` and `known_people` over `all_held` and `reads`; `asks_about`; `about_of` and `player_line` through `Move::claim` and `reads::feeling_of`; `exchange_with` reads `reply_claim()`; the group menu over `all_held`; `share` through `Claim`'s `==` (loss 3); `Pick`, `Conversation` and `GroupLine` still hold frames | `app-game/src/converse.rs`, `group_conversation.rs` | the pins (`golden/app-game-pin-menus.txt`) and the tests of the two files; each twin equal to its frame form over the set and the scenes; the menu rows of every stage equal in label and pick; `share` refuses a claim that only a covering belief holds; the time of 1,000 calls of `menu()` before and after, in release, reported | needs 3G1a; the pins | small |
| 3G1f | What the player reads on claims: `book.rs` (`beliefs_newest` over `all_held` sorted by `Reverse((acquired, claim))`; `belief_entry`, `learnt_line` with `of_claim` when 3G1d has merged and the frame form otherwise; `people_entries` through `reads::persons_of`; `plain_claim`), `request.rs` (`requests_here` and `request_lines` through `same_wish_claim`, `reads::wants` and `Request::want_claim` or its door; `job_name` through `reads::hunted`), `side/chat.rs` (`Entries` over claims) | `app-game/src/book.rs`, `request.rs`, `side/chat.rs` | the pins (`golden/app-game-pin-book.txt`) and the tests of `stage6d`; the sort equal to the old (loss 5); every page equal in lines; the time of `side::book::model` and `side::chat::model` on a game with 40 beliefs, 1,000 calls before and after, in release, reported | needs 3G1a; the pins | small |
| 3G1g | The deeds and the door: `board.rs` (`read_note` through `Note::claim_of`, `hear_of`, `note_line_claim`, `claims::learned`, `learn_held`; `boar_kill`; `town_step` and `pass_on` give a claim through `Step::told_claim` or its door), `wild.rs` and `room.rs` (the deeds through `claims`, `witness_held`, `tell_held`, `strength_of`, `add_claim`, `thanks_claim`, `held`), `ending.rs` (`answer_neighbour` through the door for `Appeal.subject`, `tell_held`, `tell_words_claim`, `jot_tell_claim`), `game.rs` (`witness_claim` with the doors for `muffled` and `has_seen`, `absorb_held`, `chat_claim`, `repeat_claim`, `attack_claim`; the hash lines unchanged) | `app-game/src/board.rs`, `wild.rs`, `room.rs`, `ending.rs`, `game.rs` | the pins; the 21 rows of `digests.csv` and `digests-live.csv` (the state hash); the lifecycle scenes of 3G1p equal at every call; the tests of `stage3` to `stage6e` that call these functions | needs 3G1a to 3G1e; `check.ps1` of `docs/ui-baseline` | small |
| 3G1k | The fields and the end of the frame: `Journal.{deeds, incidents, spoken}`, `Line.claim`, `Talk.claim`, `Overheard.claim`, `Conversation.{topic, group_claim}`, `Pick::{Topic, GroupClaim}`, `GroupLine.claim` and the `Spoken` tuple become claims; the five comparisons go through `Claim` (`deed_event_claim`, `of_claim` use `covers`; the rest `==`); every call the reports listed as a frame form or a door is flipped; a frame form that nothing calls is deleted and one that only a test calls is `#[cfg(test)]`; the tests that read a changed field read `*c.view()`; and `src/claims.rs` gets the scan test below | every file of `app-game/src` (the one step that spans them; it runs alone, after all the others) | the pins, the digests, the pictures unchanged and `Game::hash` the same bytes (`Claim::hash_into`); the scan test: no file of `src` outside `reads.rs`, `claims.rs`, `journal.rs`, `scribe.rs` and the test modules names `Frame`, `Belief`, `Verb`, `Ref`, `Mode`, `Where`, `When` as the frame's types or `world::social::`; `cargo test -p app-headless`; `-Measure --log` within 1.5 times the time of `main` (the shared files run there) | needs 3G1b to 3G1g, and 3S4g and 3S4j merged (so that the doors they replace go; without them the report lists the places and 3G1n changes them) | strong |
| 3G1n | The count and the record: the command of this section in the table of section 13 with the new number (done by the coordinator when merging; not a worker's step) | `docs/lingua.md` | none | the count reported with its places; the scan test is the measure | coordinator |

Nine steps for workers and one for the coordinator. Order: 3G1p first. Then 3G1a and 3G1b at once (two branches, disjoint files; 3G1b does not need 3G1a, since the shared files cannot use `reads.rs`). Then 3G1c, 3G1d, 3G1e and 3G1f at once (four branches, four sets of files: `jot.rs`; `bubbles.rs`; `converse.rs` and `group_conversation.rs`; `book.rs`, `request.rs` and `side/chat.rs`). Then 3G1g (it calls the twins of 3G1c to 3G1e; it may start earlier and use the frame forms of those it needs, and list the calls). Then 3G1k alone. The only shared file is `main.rs` (`mod pin;`, `mod claims;`, `mod reads;`: one line each, which the merge settles). Each step merges alone and leaves everything passing, since until 3G1k nothing outside a file reads a twin that the file's own step did not add, and every twin reads the view.

**What `app-game` needs of 3S4, step by step** (13.4's table; `main` at 216ec40 has 3S4p, 3S4a and 3S4f merged):

| 3S4 step | What 3G1 uses | Used by | State |
|---|---|---|---|
| 3S4a (builders) | `attack_claim`, `same_wish_claim`, `question_of` | 3G1g (`attack_claim`), 3G1f (`same_wish_claim`) | merged: start now |
| 3S4f (the board) | `Note::claim_of`, `Posted::claim_of`, `holders_claim` | 3G1g (`read_note`) | merged: start now |
| 3S4j (door and reports) | `What::{claim, whole}`, `Cause::claim`, `Report::claim`, `Step::told_claim` | 3G1b, 3G1d, 3G1e, 3G1g; and 3G1k | not merged: the steps start now with `claim_of(&field)` (about 17 places, listed by each step); 3G1k waits for it |
| 3S4g (requests) | `Request::{want_claim, deed_by_claim, by_claim}` | 3G1f (`request.rs`, 5 places), and 3G1k | not merged: 3G1f starts now with `claim_of(&r.want)`; 3G1k waits for it |
| 3S4b (intents), 3S4c (weigh), 3S4d (review, talk), 3S4e (act, approach, hunt, happen), 3S4h (group telling) | nothing: `app-game` calls none of what they change; `Life::group_turn(.., Move, ..)` takes the `Move` that 3S3b builds | | not needed |
| 3S4n (the coordinator's cleanup of crate-private frame forms) | nothing | | independent |

So **no step of 3G1 is blocked by 3S4**: all of 3G1p, 3G1a to 3G1g can start now; three of them (3G1b, 3G1d, 3G1e, 3G1f) are cleaner after 3S4j and 3S4g and use doors until then (rule 5); and only 3G1k, which deletes the doors, waits for 3S4j and 3S4g. 4L1 waits for 3G1k, as the master plan says.

**What the count will do.** The aim is not a count: 13.1's aim of 45 was wrong by half, and 13.3 and 13.4 set none, for the reason that the reads of the view stay. What is set is a structure, and the scan test of 3G1k checks it: the frame's types are named in four files of `src` (`reads.rs`, `claims.rs`, `journal.rs`, `scribe.rs`) and in tests. From the sites enumerated above the shipped count of the command is expected to go from 170 to about 120, of which 55 are other words that stay (30 comments, 18 the pixel frame, 6 `minds::Mode`, 1 an import), and the frame's meaning from 115 to about 65, all in the four files; it is reported with its places, and the measure is the scan.

**Known faults and facts, recorded and not fixed here.** (1) `app-game/src/board.rs::hunt_claim` and the town's `claims::kills` (`pub(crate)`) are the same frame; `claims::boar_kill` keeps its own so that `town` is not touched, and the coordinator may make `kills` public at 3S4n and delete one. (2) `group_conversation::share` and `Entries::row` test exact equality, `holds` tests cover; a step that moves them to `held` would let a covering belief share a claim it does not hold exactly (loss 3). (3) `Hearing::of` walks what was overheard newest first and takes the first that covers; the order of `heard` is the order of arrival, and 3G1d keeps it. (4) The tests that call a frame form of `app-game` (`g.witness(f, ..)`, `g.said(&f)`, `g.make_move(.., Some(frame))`, `g.hunt_claim()`, `hear_spoken_claim`, `Pick::Topic(frame)`) build frames, as the tests of 13.1 do, and keep doing so through the `#[cfg(test)]` forms; only the tests that read a field that changes type (about ten lines in `stage6e.rs`, `side/composer.rs` and `group_conversation.rs`) change in 3G1k. (5) `app-headless` compiles `journal.rs` and `scribe.rs` and its own `stage.rs` and `verify.rs` read frames (`b.claim`, `Frame::new(Verb::Give)`); the gate does not test it when only the shared files change. (6) A frame form that `app-game` keeps for a test (`#[cfg(test)]`) is the same pattern as 3S4n's: the compiler names what nothing calls.

#### 5. The risks

| Risk | Where | Guard |
|---|---|---|
| A hash moves | the six places of `Game::hash`, `Hearing::hash_into`; the 21 and more digests | no hash site builds a message; a stored frame keeps `Frame::hash_into` and a stored claim `Claim::hash_into`; the digests of `docs/ui-baseline` and the pins of 3G1p run in every gate; `check.ps1` after 3G1g and 3G1k |
| The chronicle's text changes by a word | `said`, `Journal::tell`, `jot_exchange`, `write_report`, shared with `app-headless` | `spell_claim` calls the frame's spelling; 3G1p pins the lines of the game's scenes whole and `golden/chronicle-pin-lines.txt` those of a headless run; 3G1b and 3G1k run `cargo test -p app-headless` |
| A step breaks `app-headless` and the gate does not say | `journal.rs`, `scribe.rs`, compiled by `#[path]` | the two steps run `cargo test -p app-headless` and build `uknown-headless`; the two files name only crates `app-headless` links; the coordinator's `-Full` builds the whole workspace |
| A rule changes with an equality | `share`, `Entries::row` (exact) against `holds` (covers) | named in section 2 and tested in 3G1e with a covering belief |
| A broader contradiction, or a different `belies` | `jot_refutation` | `contradicts_claims` only; `reads::belies` tested against the old method; nothing calls `Message::contradicts` |
| Slowness: a message per belief at every redraw | `book::journal_entries`, `people_entries`, `side::book::model`, `side::chat::model`, `menu()`, all rebuilt from `all_held` | rule 4; 3G1e and 3G1f time 1,000 calls before and after in release and report; over 1.5 times is fixed by having `all_held` clone the claims the mind already stores (an order to `know`), never a cache keyed by frames |
| Slowness: a message per talk in view per frame | `Hearing::band`, `catch_up` | `band` reads the stored frame; `catch_up` returns early as it does and converts only after |
| The order of the journal page changes | the sort by `(acquired, claim)` | `Claim` orders by its view; 3G1f compares the sorts; the page is pinned in lines |
| `Pick` and `Overheard` stop being `Copy` | 3G1k | the compiler names the places (about 12); the tests that read `o.claim` and `Pick::Topic(f)` change there |
| A frame form is deleted that a test still calls | 3G1k | a form only a test calls becomes `#[cfg(test)]`; the compiler names the rest |
| The aim is read as a count | 115 and 170 | stated above: the measure is the scan test and the list of doors; the count is reported with its places |
| Two steps edit one file | `main.rs` | `mod pin;`, `mod claims;`, `mod reads;` are one line each; every other file has one owner, and 3G1k runs alone |
| 3S4j or 3S4g merge while 3G1 is open | `scribe.rs`, `bubbles.rs`, `request.rs` | the doors are listed per step; a door is one line to change, and 3G1k changes the rest |
| `app-headless`'s own frame uses are forgotten | `verify.rs`, `stage.rs`, `main.rs` (13 uses) | not 3G1's; Gate 3 says "the frame has no user left outside its conversion" and 4L1 needs them gone: the coordinator gives them to a packet before 4L1 (a step of 3S4 or 3S9 owns the recorded lines they read) |
| A deed built by a different expression | `claims.rs` | each builder's view equals the frame of the old expression, tested over the places, days and persons of the pins; `boar_kill` equals the town's `kills` |

**3G1 after its steps (2026-12-15).** All nine worker steps merged (3G1p, a to g, k); after each the app-game pins, the golden files, the picture baseline (`check.ps1`, every row the same) and the state hashes of five seeds over ten days were unchanged. The fields `app-game` keeps (the journal's deeds, incidents and words said; the chat's lines; talks and what is overheard; the conversation's topic and the group's claim; the menu's picks) are claims, compared through `Claim` (`covers` for a deed and for hearing, `==` for the rest) and hashed through `Claim::hash_into`. A scan test in `src/claims.rs` fails if any shipped file but `reads.rs`, `claims.rs`, `journal.rs` and `scribe.rs` names the frame. The same command gives 585 over `app-game/src`: 110 in code that ships (170 before the steps; the rest are doc comments, the pixel `Frame` and `minds::Mode`, and the four files) and 475 in tests. The coordinator exported `overmind::thanks_claim` and `town::attack_claim`, which the steps could not reach, and `town::same_wish_claim` earlier, so `app-game` copies no rule. The cost found on the way (`all_held` converts every belief at each call, the chat model about 80 times slower, 72 microseconds a call) is 4L1's.

### 13.6 The answer (design of 3S7)

Written 2026-12-15 for packet 3S7 of the master plan ("a reply and a self-started line return operations with `say` in MCL, worded through the adapter"; needs 3S6 and 2L9; done when "= for what was said before": every line said on every seed is the same text as today). It is a design: no code changed with it. Read with 7.1 and 7.4 (the answer, `Say`, manner), 8.1 (the plan), 13.1 to 13.5 (pins first, twins, steps) and `crates/town/src/context.rs` (3S6). 3S7 follows the rule of 13.4: what the town's English types become is decided here, but no type is deleted; the plan stays inside `town` until 4L11 moves the composer behind the adapter.

**What was measured (2026-12-15, `main` at feefb44; scratch code, reverted, not in this commit).** A probe at the two places that word a line (`speech.rs` 1596-1599 for a reply, `motive.rs` 2113 for a self-started line) turned each plan into a message with `adapt::reading_to_mcl`, back with `adapt::mcl_to_plan` (register copied from the plan, as the manner will), worded both, and compared. Seeds 1 to 5, 10 days, `--living on --speech organic`: 5,161 plans, 1,619 replies (1,611 single plans and 8 parts of a longer turn) and 3,542 self-started lines. Cue and emoji are never set in `town` (no `Cue::` and no `emoji: true` in `reply.rs`, `motive.rs`, `speech.rs`), so `reading_to_mcl`'s loss `cue` does not occur.

| Plan | Lines | Message gives the same plan | Same plan but not equal in a field | Other text | No plan |
|---|---|---|---|---|---|
| reply (`reply.rs`, `speech.rs`) | 1,619 | 1,467 (90.6%) | 95, same text | 57 | 0 |
| self-started (`motive.rs`) | 3,542 | 1,724 (48.7%) | 65, same text | 1,476 | 277 |

The lines whose plan does not come back equal, by kind (count over the five seeds): self `Assert Have` 548 ("The inn has ten measures of flour" comes back "The inn has flour": the unit and the number of a quantity are not in the message), self `Request Bring` 352 ("some bread" comes back "a loaf": the determiner), self `Assert Be` 321 ("This morning is good" comes back "The morning is good": `Det::This`), self `Assert Want` 277 (no plan: the message of a want is an operator the plan reader refuses, loss `operator`), self `Assert Need` 255 ("I need to sleep" comes back "I sleep": loss `attribute`), reply `Assert Cost` 43 ("The two loaves cost 3 coins" comes back "The thing costs 3 coins": loss `id kind`), reply `Assert Have` 68 and `Accept Sell` 40 (same text, a field that the realizer does not read differs), self `Exclaim Have` 7. Everything else, 3,191 lines (every act of every kind that is not in this list: greetings, thanks, farewells, refusals, clarifications, quotes, offers), comes back equal. The round trip is therefore not lossless today, and 3S7 must not pretend it is.

#### 1. What the answer is

The answer of a decision is the `Answer` of `lingua::mcl::answer`: a list of at most 12 `Operation`s that point at the records of the context by number. 3S7 returns only one kind of operation, `Operation::Say { to, message, manner, delay }`, and leaves the rest where it is (below).

| Part of `Say` | Holds | Made from |
|---|---|---|
| `message: Message` | the act (`mcl::Act`), speaker and addressee, certainty, source, the nodes of the proposition | `adapt::reading_to_mcl(Reading { utt, confidence: 100, certainty })` of the plan; `Lost` is kept with it |
| `manner: Manner` | `register` (the same four names as `english::Register`: a one-to-one map), `brevity: 0`, `broken: false`, `cut_off: false` | `plan.register`; the other three are not used by the town today |
| `to: Option<u8>` | the record of the person spoken to: `Record::Facing` for a reply (`ctx.owner`), the `Near` record of `SpeechTarget::Person(o)` for a self-started line, none for the air | the context built at the decision (3S6); it does not change the words |
| `delay: u16` | 0 | the latency of a reply stays in `Turn.latency` (it is a `u32` of game seconds, and the pace of the speaker is added in `speech.rs`); not an operation yet |

One new type, in `town` (`town/src/answer.rs`, new): `Said { op: Operation, plan: SpeechPlan, lost: Vec<&'static str> }`. The plan is kept beside the operation because the realizer takes plans (8.1: until 4L11 the plan is what the present realizer says), and because of the table above: the operation is what the decision returns and what 3S9 will record, the plan is what the realizer is given. `Said::of(plan, to) -> Said` builds the message and the manner. `Said::wording(&self) -> (&SpeechPlan, Via)` is the whole of "worded through the adapter":

1. `mcl_to_plan(&op.message)` gives a plan; its register is set from `manner.register`, and its `emoji` and `cue` stay as `mcl_to_plan` leaves them (false and none, as in the town).
2. If that plan is equal (`==`, field by field) to `self.plan`, the realizer is handed it, and `Via::Adapter` is counted.
3. Otherwise the realizer is handed `self.plan`, the plan the decision made, and `Via::Passed` is counted with the line's act and predicate.

The text is the same either way, **by construction**: the realizer receives a plan equal to the old one, with the same variation and phrase draw (`vary`, `realize_varied`, `realize_phrased` take the plan as today, `speech.rs` 541 and `motive.rs` 2113-2127). What the packet adds is the message, the manner and the proof of which lines the adapter can already say; it does not add a way to change a word. The two counts go to a struct `Via` of `Chat` that is in no hash and not in `Counters` (which `--speech-metrics` prints), so no output moves.

**What stays outside the answer, and why.** (a) `Deed` (`reply.rs` 24: `Sell`, `Lend`, `Promise { what: Content }`, `Support`, `Leave`) stays a field of `Turn`: the operations `Deed` and `Promise` point at the records of a thing and a person, and the context holds a thing only if it is near and a promise only if it is open; moving the deed is 4S8's, with the rules that decide it. (b) Silence (`respond` returning `None`, `CandKind::silent`) stays as it is; `Operation::Silent(Silence)` needs the reasons of 7.4 and the speaker's refusals (3S9 records them). (c) A line whose text is made without a plan (`repair_question` and `short_line`, `speech.rs` 1500-1530 and 1583) is a text that was never a message: its plan is the `Clarify` the realizer would have said, and `said = Some(words)` overrides the wording. It passes through unchanged as `Via::Text` (counted; its `Said` is built from the clarify plan so that the answer exists; the text is the repair's). (d) `overmind::Op::Say { act, tone, topic: Option<Frame> }` (`op.rs` 30) is not the town's speech: it is the older dialogue game's move (`society.rs` 121, 452; `P1|` records). 3S7 gives it a twin only (step 3S7e), not a change of its fields: `Op` is `Copy` and `Eq` and a message is not (13.2's reasons).

#### 2. Where it is decided today, and where it will be

| | Today | After 3S7 |
|---|---|---|
| A reply | `reply::respond` (`reply.rs` 454) builds the context and keeps its fingerprint (3S6), then `respond_inner` (470) to `reply_to` and `respond_one` choose plans (`plan()` at 164; 11 literals of `SpeechPlan` in the file; `react` 1260 for an acknowledgement); the turn is `Turn { plans, main, deed, latency, print }` (51). `speech.rs` 1316 and 1527 call `respond`; 1519-1526 build a `Turn` for a repair, a hush and a "looking for me"; 1570 swaps in an apology when the deed fails; 1588-1599 words the plans and 1620 on routes the line | `respond` ends with `turn.said = plans.iter().map(Said::of)`; `Turn` gets `said: Vec<Said>` (one per plan, in order, `main` as before); the 4 literals of `speech.rs` build it through `Turn::of(plans, main, deed, latency)`; 1588-1599 takes `said[i].wording()` for each part and gives the realizer what it gave before |
| A self-started line | `Motives` builds `Candidate { plan, claim, .. }` (`motive.rs` 179; `plan()` 832; 5 literals), scores them (1300-1380; the context and its print at 1313 and 1367), and `say_candidate` (2086) checks the floor, admits (`admit::admit(p, c.claim, ..)`, 2095), words (`realize_varied` 2113, then `realize_phrased` over `PHRASES` forms 2123, refused when `r.lost` is not empty) and says | `say_candidate` makes `Said::of(held plan, to)` after admission (the `held` plan, whose certainty `admit` may lower, is the one converted), and words from `wording()`; the candidate list still holds plans (a message per candidate, per decision, is the cost of 13.5's slowness risk and is not paid) |
| Admission, the floor, the heads | read `plan` (`admit.rs`, `floor.rs`, `motive.rs` 373-382, 703, 1399, 1514) | the same; they move with 3S5b (the claim) and 3S8, not here |

#### 3. How "the same text" is proved

**Pins, before any step (3S7p).** Four, each a golden file that a step that moves it is wrong for:

1. `golden/town-pin-said-run.txt`: seeds 1 to 5, 10 days, `--living on --speech organic` driven as `pin.rs` and the headless binary drive the town; every line said, in order (day, second, speaker, target, volume, text), as a count, an FNV digest per seed and per day, and the first 80 lines whole. For the record: `uknown-headless --seed 4 --days 30 --living on --speech organic --speech-log P` gives 2,558 `emit` lines, and the file's hash (SHA-1 538665366030...) is the same on two runs.
2. `golden/town-pin-said-corpus.txt`: the 120 lines of `docs/chat-english-baseline.tsv` (smalltalk, trade, news and the rest), said by the player to one resident in organic mode in a fixed scene, each with the whole text of the reply (the tsv's last column is what the game said when it was written; the pin records what it says now, and the test prints the differences so that the owner sees them; it asserts only the golden).
3. `golden/town-pin-said-kinds.txt`: for each of the three sources (a reply, a self-started line, a repair text) and each (act, predicate), how many lines went `Adapter`, `Passed` and `Text`. This is the table above made permanent: after 3S7 it is the measured list of what the adapter cannot yet word, and a later packet that teaches the adapter a determiner moves it down, on purpose, and the pin is re-recorded then. The five seeds' count is the pin; 3S7 must give exactly the counts of the probe (`Adapter` = equal plans) and no other.
4. The pins that exist and run in every gate: `town-eight-lines` (`speech.rs` 2190, the old mode, 3 seeds), `town-pin-run`, `-scenes`, `-records` (13.4), `app-game-pin-lines` and `-menus` (the player's talk scenes in `app-game`, `pin.rs` 248), `chronicle-pin-lines`, `headless-probe.txt` (the state hashes of every seed), and `town/src/speech.rs`'s organic tests. A line said is in none of the hashes (`Turn`, `Candidate` and `Said` are not hashed; `Motives.last_print` and `prints` are read by nothing that hashes), so the state hashes do not move; if one moves, the step is wrong.

**Which text is equal only through a fallback.** Those of the table in "What was measured", which go `Via::Passed` (the plan of the decision is worded, the message rides beside it): self `Assert Have` (quantity: unit and number), `Request Bring` and every plan whose thing has `Det::Some`, `Det::Bare` or a count (determiner), `Assert Be` with `Det::This`, `Assert Want` (operator, no plan at all), `Assert Need` with an infinitive (attribute), reply `Assert Cost` of a named thing ("the two loaves", `id kind`), and the `Have` and `Sell` plans whose fields the realizer ignores. In total 1,818 of 3,542 self-started lines and 152 of 1,619 replies (9.4%) at the start; it is the fix list for a follow-up of 2L9 (which owns `english/adapt.rs`; 3S7 does not touch it), and the pin of kinds counts it. Texts of a repair pass as `Via::Text`. Nothing else is equal by luck: a plan equal field by field cannot say another word.

#### 4. Does the decision read the context?

**Recommendation: no. In 3S7 the decision only returns its answer through the context.** The context is built where it is built now (`respond` 454, `motive.rs` 1313), as 3S6 left it. 3S7 reads it for one thing, the number of a record for `to`, and puts the context's fingerprint beside the answer (`Turn.print` and `Motives.last_print` stay). The choice of the plan, the quotes, the willingness and the heads stay what they are. The reasons: (1) "= for what was said before" cannot be shown if a choice starts to read a capped, reordered table; 3S6's own test (reordering changes no decision on five seeds) was written for a decision that does not read it. (2) The records the choice would need (the open offers, the quotes `tr.open`, the willingness, the stance toward the asker) are in the context only in part; 3S6 holds a cap of 64 and a fixed set of kinds, and `Trade.known` and the speaker's private state are not in it. Reading them there is 4S2 to 4S8 and 5S1, which have the done-when that fits. (3) The state hashes cannot move, because nothing is read from a new place. If a later packet reads the context, its first step is a twin that reads the record and is compared with the old read over the five seeds (13.1's rule).

#### 5. Steps

Five steps for workers and one for the coordinator. Each owns distinct files, merges alone and leaves everything passing. Order: 3S7p, 3S7a and 3S7e at once (three branches, disjoint files; the only shared file is `town/src/lib.rs`, one `mod` line each, which the merge settles; 3S7a does not need the pins to be written, but 3S7b and 3S7c need 3S7a, and every step runs the pins). Then 3S7b and 3S7c at once. Then 3S7d. Then 3S7n.

| Step | What | Owns | Tests (named) | Needs |
|---|---|---|---|---|
| 3S7p | The four pins above, with `UPDATE_GOLDEN` recorded once on `main`'s code; the probe of this section as a test that fails if the kinds table moves | `town/src/pin_said.rs` (new), `golden/town-pin-said-*.txt`, `mod pin_said;` | `said_run_is_pinned`, `said_corpus_is_pinned`, `said_kinds_are_pinned`, `pins_run_twice_alike` | none |
| 3S7a | `Said`, `Said::of`, `wording`, `Via`, and the map of `Register` and of the manner; no caller | `town/src/answer.rs` (new), `mod answer;` | `of_every_plan_builder_gives_a_valid_message` (each `plan()` of `reply.rs` and `motive.rs`, each act, each register); `wording_is_the_old_plan_or_an_equal_one` (the result equals the input plan on all of the five seeds' plans, a table test over the probe's list); `passed_kinds_are_the_listed_ones`; `register_map_is_total` | none |
| 3S7e | `Op::Say`'s twin: `Op::say_operation(&self, to: Option<u8>) -> Option<Operation>` (act through `talk::Act::mcl`, tone as register: `Plain` and `Sly` to `Plain`, `Warm` to `Warm`, `Firm` to `Curt`; topic from the claim), and the reverse for the record of 3S9; `overmind` reaches the types through `talk` (re-exported, no new dependency) or a `lingua` path dependency (no external crate; the size of the shipped binary is measured and reported) | `overmind/src/op.rs`, `overmind/Cargo.toml` if needed | `say_operation_is_total_over_acts_and_tones`, `say_operation_round_trips`, `overmind-pin-*` unchanged | 3S3 (merged) |
| 3S7b | A reply returns its answer: `Turn.said`, `Turn::of`, `respond` fills it; the 4 literals of `speech.rs` use `Turn::of` (a constructor change only) | `town/src/reply.rs`, the four `Turn { .. }` literals of `town/src/speech.rs` (1519, 1524, 1526, and `Turn::one`'s callers) | `a_reply_carries_one_said_per_plan`, `main_is_unchanged`, `to_is_the_facing_record`, the pins | 3S7a |
| 3S7c | A self-started line returns its answer: `say_candidate` makes `Said::of` for the held plan and words from `wording()` (the phrase loop unchanged) | `town/src/motive.rs` | `a_self_started_line_carries_a_said`, `the_held_plan_is_the_one_converted`, `phrase_draw_is_unchanged`, the pins | 3S7a |
| 3S7d | The delivery of a reply words from `said[i].wording()` and the counts of `Via`; the apology and the repair texts as `Via::Text`; the counts printed with the `--speech-metrics` of the headless binary only if the owner asks (not by default: no output moves) | rest of `town/src/speech.rs` | `a_failed_deed_apology_is_a_said`, `repair_text_is_via_text`, `via_counts_equal_the_kinds_pin`, the pins and `town/src/speech.rs`'s tests | 3S7b |
| 3S7n | The record: the table of this section with the final counts, the list that 3S5b (the claim read from the message) and a follow-up of 2L9 (what the adapter cannot word) start from | `docs/lingua.md` | none | coordinator |

Gates of every step: `cargo test -p town` and `-p overmind`, the pins, the 5 seeds' state hashes (`headless-probe.txt`) and the cost limit below; 3S7d and 3S7c also run `cargo test -p app-game` and `-p app-headless` (the player's scenes and the recorded runs).

#### 6. The cost

Measured on `main` at feefb44 (release, `cargo build --release -p app-headless`, this machine, nothing else running): `uknown-headless --seed 4 --days 30 --living on --speech organic`, three runs, **4.20 s, 3.84 s and 3.84 s** (median 3.84 s; the first run is slower by the cold file cache). With `--speech-log` it is 4.12 s. A conversion costs one `reading_to_mcl`, one `mcl_to_plan` and one plan comparison per line said, about 2,558 lines in the 30 days (replies and self-started lines together), none per candidate: far below the noise of a run. **Limit: the median of three runs on the same machine, the same build flags and a baseline taken in the same session, at most 1.12 times the baseline (4.30 s against 3.84 s), and no single run over 4.6 s.** A step that goes over is not merged until the conversion is moved to where less is converted; a message per candidate (13.5's slowness) is not an option and is refused here.

#### 7. Risks and what is not checked

| Risk | Guard |
|---|---|
| The answer is nominal for half of the self-started lines (`Passed`) | said above, counted, pinned; the follow-up of 2L9 is the fix, and 3S5b, which needs the message to carry the claim, must read it for `Via::Adapter` lines only until then (a mutter's claim differs from its words by construction, 13.4 fault 1) |
| The adapter's plan is equal but says a different word | cannot: `==` over every field, and the corpus and run pins compare text |
| `to` names a record the cap dropped | `Facing` and the person are never dropped (3S6); a target not in the context gives `to: None`, tested |
| Two steps edit `speech.rs` | 3S7b only the four literals, then 3S7d the rest, in this order |
| A count in the probe is read as final | the counts are one run of five seeds, 10 days; the pin of kinds records the real list; the probe was a scratch edit and is not in the repository |
| Not checked | The player's talk scenes of `app-game` beyond the pins above; any other seeds or days; `--speech old` beyond `town-eight-lines`; the `Say` operations of `overmind` in a recorded run (3S9) |

### 13.7 What is heard is kept (design of 3S8)

Written 2026-12-15 for packet 3S8 of the master plan ("the reader's output, through the adapter, enters the listener's memory as MCL with its source and sureness; an understood statement is remembered"; needs 3S1 and 2L9; done when "probe: a fact told to a villager comes back when asked"). It is a design: no code changed with it. Read with 13.1 (`Held` and its twins, `try_from_message`), 13.4 (the table of the English types: `Analysis`, `HeardSpeech`, `Chat` are 3S8's), 13.6 (the message of an answer) and the chat analysis (row A4). Not run: this section was written from the code of `main` at aedf57b; the sentences below are checked by the first step (3S8p) before any other work, and a sentence the reader does not read is replaced there, not worked around.

**What is there today.** `Chat::route` (`speech.rs` 870) delivers each line to each listener, analyses it once for the listener (`Engine.analyze(&text, &cx)`, 960) and calls `Motives::note_heard` (`motive.rs` 619) when the best reading has confidence of 50 or more, nothing unknown and nothing unsupported (`clear`). `note_heard` keeps one thing: a statement of stock (`Have` with a number, `Cost` with coins) as `Learn::Told` and `Learn::Reported`, which `learn_heard` (`motive.rs` 1210) applies at the next look to the state memory (`hear_state`). A statement about anything else, a deed, a feeling, a place, a past day, is understood, may be answered with silence by rule (`reply.rs` 412), and is forgotten: no `Belief` is made, so `Minds::holds` never has it. The reader's output reaches `know` nowhere. `Ground` holds `soc` read-only and `Life::say_inner` (`lib.rs` 392) owns `&mut Ctx` after `say_with` returns, which is where a write can be made.

#### 1. What is heard, and by whom

| Kind of line | Kept in this packet | Why |
|---|---|---|
| A line of the player to a resident, addressed or named (`attention`, not blurred, the listener awake and willing: the lines that `acquire` takes) | yes | the packet's own done-when; the one place where a told fact enters from outside the model of the town |
| A line of the player said to the room that a resident heard clearly and attended | yes, same rule | the same line in another form |
| A resident's organic line to another resident | no, here; counted | below |
| A line understood but not attended, blurred, or ignored | no | 13.4 fault: what was not taken in is not held |
| A statement of stock (`Have` with a number, `Cost` with coins) | not as a claim | it already enters state memory by `Learn::Told`; the claim path would hold it twice |

**Residents: recommend not in 3S8, measure in it, decide after.** A resident's line that carries a claim is the voicing of an `Intent::Tell`, and the telling already enters the listener's memory through `Life::tell` (`act.rs` 88, `happen.rs` 72) before or as the line is said; storing the words again would corroborate a belief with its own telling and move every memory. The lines of residents that are not a telling (greetings, trade, mutters, stock) carry no frame. So the gain is near nothing and the risk is every state hash. Step 3S8f counts, over seeds 1 to 5 and 10 days, how many organic lines of residents the normaliser of section 2 would keep and how many of those are already held from a `tell`; the choice is the owner's after that, and if it is yes it is its own packet (3S8r) with the table below.

**What each choice does to the hashes of `scripts/gate.ps1 -Measure` (seeds 1 to 5, no player).**

| Choice | `Minds::hash`, and with it `Society::hash`, `headless-probe.txt`, `-Measure` | Golden files |
|---|---|---|
| Player lines only (this packet) | **does not move**: a headless run has no player line, so nothing is kept; the guard is a test that five seeds over ten days give the same table as `main` | none move; the player's talk scenes (`app-game-pin-*`) hold lines, not memory, and are checked by the pins |
| Residents too (3S8r) | **moves on every seed**: each kept line adds a source to a memory (the hash walks every source with its confidence, evidence, hops, time, teller and via), and a doubted or refuted claim changes trust and then choices | `headless-probe.txt`, `genesis-*`, `town-pin-run`, `-records`, `-said-run`, every golden that takes `Society::hash`; one re-record by the coordinator after the merge |

#### 2. From the reader's message to a `Held`

The input is a `Reading` of the listener's `Analysis` (`readings[0]`, the same `clear` test as `note_heard`) turned by `adapt::reading_to_mcl` into `(Message, Lost)`. The normaliser is a pure function in a new file, `town/src/hear.rs`: `normalise(&Reading, &Hearing) -> Result<Heard, Refused>`, where `Hearing` is what the town knows at that moment (listener, speaker, `now`, a way to turn a name or a description into a person or place the listener knows) and `Heard` is `{ held: Held, via_said: Option<PersonId> }`. It writes the narrow message that `Claim::try_from_message` accepts (act Assert, certainty Sure, source None, the five roles of the frame as world ids) and then calls it; the message of the reader is never stored.

| Field of `Held` | Made from | Rule |
|---|---|---|
| `claim` | the proposition of the message, rewritten | the act must be Assert, or Report when the speaker reports another's words (then the proposition inside the `Says` operator); names (`Ent::Name`) become `Ent::Person` through the listener's known names and `Ent::Speaker` becomes the speaker's person; a place or thing is kept only when it is one id or a kind the frame holds; the time below; then `try_from_message`, whose list of reasons is the refusal if it fails |
| the time of the claim | the Time role and the tense | `Today` and `Now` are `now.day()`; `Yesterday` is the day before; `Day(n)` is `n`; a past tense with no time is the unknown day (the frame's `When::Unknown`), never today; written as the absolute day so that the claim means the same tomorrow |
| `confidence` | the certainty and the reader's confidence | the town's own rule for a telling, `know`'s `version`: 70 percent for a first-hand telling, 45 for a hearsay one, scaled by the listener's trust in the speaker (`relation.trust`, plus 30 percent at full trust, minus 50 at full distrust), minus 8 for each hop after the first; then `Sure` leaves it, `Think` takes a fifth off, `Guess` and `Heard` take two fifths off; `DontKnow` is refused. The reader's own confidence below 50 is refused before this (the `clear` test) and is never mixed in |
| `evidence` | the source | no source: `Told` (the speaker says it of own knowledge); reported speech ("Ilse said Bran took the loaf"): `Hearsay`; the speaker says it of self ("I took the loaf"): `Told` |
| `teller` | the speaker | always the one who spoke to the listener; the player's person id for the player |
| `via` | the source | none for a plain telling; the reported speaker (the holder of the `Says`) for reported speech, when it resolves to a person the listener knows, else the line is refused |
| `hops` | the source | 1 for a plain telling, 2 for reported speech |
| `acquired` | the clock | `now` of the delivery |
| `worn` | none | 0 |

**Refused, each with a reason that is counted and kept in `Refused`.** An act that is not Assert or Report (a question, a request, an offer, a promise, a greeting: nothing is claimed); a certainty of `DontKnow` (nothing is claimed); a `Lost` that is not empty (the message is not what was said, and a belief must be); a message with a future tense, a modality (`May`, `Can`, `Must`, `Should`, `Intend`), a condition or an `Asked` node (a plan, a wish and a hypothesis are not what happened: `try_from_message` refuses them too); a name or a description that the listener cannot resolve to one person (they have not met them: the town does not guess; counted as `name`, the list that a later packet may widen); a place that is not one place; a statement of stock (kept by the state path); a claim that `try_from_message` refuses for any other reason. The reasons are `&'static str` of one list in `hear.rs`, so a test can name each. A refusal changes nothing: the line is understood, answered or not as today.

**The door in `know`** (`know/src/held.rs`, added after `tell_held`): `Minds::hear_held(&mut self, listener, h: Held, now) -> Heard` where `Heard` is the existing result of a telling (`Told`, `Repeated`, `Doubted`, `Refuted`, and so on). It is `tell_held` without the requirement that the teller holds the claim: it builds the belief by `version` with the given evidence, hops and via (so that trust, corroboration and a clash with what the listener already holds, the lie found out, work as for a telling by a resident), and stores it through `store`. The teller may be a person outside the town's folk (the player): the function must not index the teller's memory (tested). `learn_held` is not used: it skips the clash.

#### 3. A4, the reaction

A4 ("an understood statement gets a reaction: acknowledgement, and where the world offers one, a useful next step") owns the statement arm of `reply.rs` and needs A3; it is not part of 3S8. Reasons: it changes words, and with them `town-pin-said-corpus.txt`, `app-game-pin-lines` and the text goldens, which "what is heard is kept" must not touch; it is a different crate owner (the arm is `reply.rs`, which 3S8 does not edit except one read in step 3S8d); and it needs a fact that 3S8 produces: whether the statement was kept. 3S8 therefore leaves the silence by rule exactly as it is and gives A4 the datum: `Chat::kept_of(listener) -> Option<Kept>` where `Kept` is `Stored(Heard)` or `Refused(reason)` for the line just delivered, in no hash. A4 then says "I will remember that" only after `Stored`, and "I do not know him" after `Refused("name")`. The master plan row of A4 is changed by the coordinator to need 3S8.

#### 4. The probe: a fact told comes back when asked

"Comes back" needs one reading of memory by a question; the arm of `reply.rs` that answers a question outside trade answers "I don't know" today. Step 3S8d adds the smallest read: a yes-or-no question whose claim `Minds::held` finds (the held claim `covers` the asked one, so "Did A steal the bread?" finds "A stole the bread yesterday") is answered by an Assert of the same content with the certainty of the confidence (Sure at 80 percent or more, Think at 50 or more, Guess below); if nothing is held the answer is the same "I don't know" as today. It is `hear.rs::recall_plan` and one call in the question arm.

Session (seed 1, `--living on`, organic speech as the default; save as `D:\Temp\told.txt`; `<A>` is the first name of any resident that `look` shows with a name the player knows, and `<B>` is the name of the resident the player stands next to; the first run reads them off `state` and the file is then fixed):

```
goto inn
state
say /to <B> Hello.
say /to <B> <A> stole the bread yesterday.
wait reply secs=10
say /to <B> Did <A> steal the bread yesterday?
wait reply secs=10
say /to <B> Did <A> steal the bread?
wait reply secs=10
wait minutes=1440
say /to <B> Did <A> steal the bread?
wait reply secs=10
state
```

Run by `pwsh -NoProfile -File D:\Git\uknown\scripts\probe.ps1 -Start -NoWindow -GameArgs "--seed 1 --living on" -File D:\Temp\told.txt -Stop`. Expected, before the commands run: the telling gets no reply or an acknowledgement (A4 is not here; the line is `src=heard` or none, and the text is not checked); the first question gets one `line` from `<B>` that says `<A>` and `stole` and `the bread` and `yesterday` with the words "I think" or none, not "I don't know"; the second, without the day, the same; the third, a day later, a line with `stole` and the names and no `I don't know` (the held claim has a day, the question has none, so it covers; a question that named today as the day would not be covered and would be `I don't know`, which is right); a control run of the same file on `main` gives "I don't know" at the three questions, which is the failing state the packet changes. A second control: a question about a person `<B>` was never told of (`<C>`) is still "I don't know". The unit test of the same is `a_fact_told_to_a_villager_comes_back` (step 3S8e), which does not need the game window.

#### 5. Steps

The model is the smallest that can do the step. Every step runs `scripts/gate.ps1 -Fast`; the coordinator runs `-Full` and `-Measure` (seeds 1 to 5 must give the table of `main`) before the merge. A worker whose change moves a golden file, a pin or a hash says so and leaves it; only the coordinator re-records, once per merge, with `UPDATE_GOLDEN=1`. Expected: nothing moves in 3S8p, a, b, c, e, f; 3S8d may move a text golden only where a corpus line is a question about a held claim, and the corpus holds none, so a move there is a bug.

| Id | What it does | Owns | Tests (named) | Needs |
|---|---|---|---|---|
| 3S8p | Measures what the normaliser would keep, before it exists: the 120 lines of `docs/chat-english-baseline.tsv`, the 344 of the development corpus and 40 new sentences of told deeds (named people, past and relative days, reported speech, a stock line, a question), each read and run through `reading_to_mcl`; the table is a golden `golden/town-pin-heard.txt` (new, so recorded when written, not a move) | `town/src/pin_heard.rs` (new), `mod pin_heard;` | `the_probe_sentences_read`, `reading_table_is_pinned` | none |
| 3S8a | `Minds::hear_held` and its door | `know/src/held.rs`, `know/tests/hear.rs` (new) | `hear_equals_tell_when_the_teller_holds_it`, `an_outsider_may_tell`, `a_lie_is_found_out_by_hear`, `hearsay_is_hearsay`, the pins of `know` unchanged | none |
| 3S8b | `normalise`, `Hearing`, `Heard`, `Refused` and the list of reasons; pure, no caller | `town/src/hear.rs` (new), `mod hear;` | `each_field_of_the_table` (one case for each row), `each_refusal_has_a_case`, `a_relative_day_is_absolute`, `a_name_not_met_is_refused`, `stock_is_not_a_claim`, `message_never_stored` | none (builds a `Held`; its call waits for 3S8a) |
| 3S8c | The hook: `Chat` collects `(listener, Heard)` for a line of the player that was attended and not blurred, in `route` beside `acquire`; `Life::say_inner` drains it after `say_with` and calls `hear_held` on `cx.soc.minds`; `Chat::kept_of` | `town/src/speech.rs` (a small block), `town/src/lib.rs` (a line in `say_inner`) | `a_told_deed_enters_memory`, `a_resident_line_enters_nothing`, `a_blurred_line_enters_nothing`, `an_ignored_line_enters_nothing`, `kept_of_says_why`, `five_seeds_the_same_table`, the pins | 3S8a, 3S8b |
| 3S8d | The read: `recall_plan` and its call in the question arm of `reply.rs` | `town/src/hear.rs`, `town/src/reply.rs` (the one call, sequenced by the coordinator against A4 and 4S6) | `a_held_claim_is_answered`, `a_covering_claim_is_answered`, `nothing_held_is_still_dont_know`, `certainty_follows_confidence`, the pins and `town-pin-said-corpus` unchanged | 3S8c |
| 3S8e | The whole: tell a fact, ask, wait a day, ask again, on three seeds; and session 4 in `docs/probe.md` (the file above and its expected lines, after one real run) | `town/src/hear.rs` (tests), `docs/probe.md` (the coordinator) | `a_fact_told_to_a_villager_comes_back` | 3S8d |
| 3S8f | Counts what a resident's organic line would keep, and how many are already held by a `tell` (section 1); a report, no code kept | scratch only | none | 3S8b |
| 3S8n | The record: the table of section 1 and the counts of 3S8p and 3S8f; A4's row now needs 3S8 | `docs/lingua.md` | none | coordinator |

**What can run at once.** 3S8p, 3S8a and 3S8b: three branches, disjoint files (`pin_heard.rs`; `know/src/held.rs`; `hear.rs`); the only shared file is `town/src/lib.rs` (one `mod` line each, settled at the merge). 3S8f runs beside 3S8c. Then 3S8c, then 3S8d, then 3S8e, then 3S8n. 3S8d waits for A4 and 4S6 to be merged or sequenced, since all three touch `reply.rs`.

**Risks.** A told lie becomes a belief of 45 to 70 percent: that is the rule of every telling, and `hear_held` goes through the clash, so a second telling that contradicts it is `Doubted` or `Refuted` as for residents (tested). The player's person id may exceed the folk of `Minds::new`: the door never indexes the teller (tested in 3S8a). A name that is the same first name for two residents is refused as ambiguous, not guessed. A told day is absolute, so a belief told as "yesterday" is not found by "yesterday" asked a day later; the question goes through the same `normalise`, so both directions use one function. Not checked: any seed but 1 for the probe, residents' lines, the words of the answer beyond its verb and names, the cost (the conversion runs once per attended line of the player, not per candidate).

### 13.8 3L3: lingua and world's builders

The saved description codes for trades, animals, items and feelings are shared by the message builders and Gist. An out-of-table code keeps its existing counted description. These codes are independent of inventory item order.

Written 2026-12-15 for packet 3L3 (done when everything is the same). Lanes S and G left two things for it: the builders of `world::social`, which return frames and were wrapped by `claim_of`; and the frame's users inside `lingua`.

**Measured (2026-12-15, `main` at 39f4286).** The command of 13.1 (occurrences of `Frame`, `Verb`, `Mode`, `Ref`, `When`, `Where`, comments included) run over every `.rs` file of the two crates except `b2c1_reserved.rs`, which is not opened: `lingua` 1,780 and `world` 99 before; 1,753 and 140 after. The `world` count rises because the twins carry the types in their signatures (below); it falls with 4L1.

**What moved.**

1. *MCL builders.* `lingua::mcl::frame_conv::event_message(verb, agent, patient, thing, place, day, asks)` builds the message of one event role by role: it never makes a `Frame`. `world::social` has a twin beside each builder: `deed_message`, `feels_message`, `asks_feeling_message`, `owes_message`, `incident_message`. `overmind::claim_from(&Message)` reads the claim back (`Claim::try_from_message`, which holds because the message is exact). The test `the_message_builders_equal_the_frames` in `world/src/social.rs` proves each twin equal (the message, and its text) to `from_frame` of the frame builder over 6 incident codes by 3 days, 10 verbs by 7 participants by 6 things, the four feelings, the question and three sums of coins.
2. *Callers.* `claim_of(&deed(..))`, `feels`, `owes`, `incident`, `asks_feeling` became `claim_from(&..._message(..))` in overmind (`past.rs` for the owed and the favours and harms done, `rules.rs`), town (`claims.rs`) and app-game (`claims.rs`, `journal.rs`). `learn_deed` takes the message. The scan test of app-game `claims.rs` passes unchanged.
3. *Inside lingua.* `english::to_frame` and its helper `someone` are deleted, with the test `contents_map_onto_the_frame`: nothing outside that test called it (section 2 says so), and the adapter's `reading_to_mcl` is the road from what is heard to MCL.

**What stays, and why.** The builders of the frame (`deed`, `feels`, `owes`, `incident`, `asks_feeling`) stay: `Deed.frame`, `past.rs` (which builds `Deed`), and the tests of overmind, town, app-game and know build frames from them; they go with the frame in 4L1. The twins' signatures keep `Verb`, `Ref` and `Thing` as arguments: 4L1 replaces them by MCL concepts and entities when it removes the types. `frame.rs`, `parts.rs`, `verb.rs`, `acts.rs`, `parse.rs`, `spell.rs`, `blur.rs`, `compare.rs`, `tests.rs`, and in `mcl/` `frame_conv.rs`, `frame_blur.rs`, `frame_rules.rs` and the tests that compare with the frame are the frame, its text, its ladders and the converters that make `Claim` exact and prove it: 4L1 deletes or rewrites them in one breath, and moving them before that would only move the count. The 406 hits in `english/entry.rs` are the words `Ref`, `When`, `Where` and `Mode` in lexicon entries, not the frame.

**Unchanged by it** (checked after each commit): the golden files, the digests of `docs/ui-baseline`, the state hashes of seeds 1 to 5, and `lingua-bench --check`. Nothing hashed or said changed: a twin gives the message whose view is the frame the old expression gave.

### 13.9 Deleting the frame (design of 4L1)

Written 2026-12-15 for packet 4L1 of the master plan ("the frame deleted"; needs 3L3, 3S3, 3S4, 3G1, all done; done when "the type does not exist"). A design: no code changed with it. It gathers what 13.1 to 13.8 each left for 4L1 ("after its steps" notes, 13.1 section on hashes, 13.8 "what stays") and the two findings written in the row: `all_held` converts every belief at each call (72 microseconds a call, the chat model about 80 times slower), and `app-headless`'s own 13 uses (`verify.rs`, `stage.rs`, `main.rs`), which belong to no earlier packet. Read with 13.1, 13.2, 13.3, 13.4, 13.5 and 13.8.

**Done means.** `Frame`, `Verb`, `Mode`, `Ref`, `When`, `Where`, `Thing`, `Role` (the frame's own, five roles) and `Names` are not defined anywhere; `world/src/lib.rs` exports none of them; the command of 13.1 over every `.rs` file outside `english/entry.rs` (whose 406 hits are lexicon words, 13.8) finds none in shipped code; `world::Belief` and every `*_frame` function are gone; `grep -rn "claim_of\|view()"` finds none. The tests of the crates build their meanings with MCL builders only.

#### 1. The order of work

What stores a frame today (from 13.1 to 13.5, 13.8), by crate, bottom up:

| Crate | Stored fields that are frames or hold one |
|---|---|
| `lingua` | `frame.rs`, `parts.rs`, `verb.rs`, `acts.rs`, `parse.rs`, `spell.rs`, `blur.rs`, `compare.rs`, `tests.rs`; in `mcl/`: `frame_conv.rs`, `frame_blur.rs`, `frame_rules.rs` and the tests that compare with the frame |
| `world` | `Belief.claim` (Copy), `Deed.frame`, the builders `deed`, `feels`, `owes`, `incident`, `asks_feeling`; the twins' signatures take `Verb`, `Ref`, `Thing`; the export in `lib.rs` (411) |
| `know` | `Claim.view` (and `exact`); `Minds` stores `Belief`; the readers of the view (`rules.rs`, `memory.rs`, `telling.rs`, `fading.rs`, `context.rs`, `episode.rs`, `evidence.rs`, `lib.rs`: 93 uses); `Faded`; `Role` |
| `talk` | `Move.topic`, `Talk::pushed(Option<Frame>)`, `hash_into` of `Talk` and `Circle`, the `sources` order |
| `phrase` | `Utterance.claim`, `Notice::{Fact, Talk}`, `plain`; `sentence.rs` (115 reads of the roles; the old composer) |
| `chronicle` | its 5 uses (spelling of a frame into a line) |
| `overmind` | `Op`'s five fields and `Copy`, `Rumour.claim`, `Situation.bears` (`Belief`) and `.heard`, `Move.topic` doors, `spell_frame`, `spell_claim` and the three `spell_*` helpers, the order of `Town`, `past.rs` |
| `town` | the fields of `Intent`, `Weighing`, `Note`, `Posted`, `Request`, `What` (with `What::Faded`), `Cause`, `Step`, `Dispute`, all `Copy`; `Life::hash`, `domain_hash`; `ChoiceRecord`; `claims.rs` (38 uses; `attack_frame` builds the frame and `attack_claim` converts it); `intent.rs`, `weigh.rs`, `approach.rs`, `request.rs`, `board.rs` |
| `app-game` | `reads.rs`, `claims.rs`, `journal.rs`, `scribe.rs` (the four files that may name it); the six hash sites; `jot.rs` and `request.rs` patterns on `Op` and `What` |
| `app-headless` | `verify.rs` (`frame_ok`, the `Weighing` of its tests), `stage.rs` (reads `Where::Near`, builds sets of `Frame`), `main.rs` |

The rule of order: **the one change that moves hashes goes first, while the view is still there; everything after it must leave every hash exactly as the first recording has it.** Then a later step that moves a hash is a mistake that the gate shows at once, which is a stronger proof than any argument.

1. *4L1p, the probes* (no behaviour). The comparison tool and the cost bench of sections 3 and 4; a list of the hash sites (below); pins of the order of memory (the sorted claims of 5 seeds at day 10, as text).
2. *4L1a, the move.* `Claim` stops reading its view for order, equality, hash and token. Still no type is removed. All the moves of section 2 happen here, once.
3. *4L1b, `know` and `world::Belief`.* `Belief` is replaced by `Held` (the store keeps `Held`, which keeps a `Claim`); `Minds` loses the frame functions (`beliefs`, `learn`, `tell`, `witness`, `fade`...) for the `_held` ones; the twins that 13.4 wanted and 3S4 left to the coordinator (`concerns`, `account_of`, `has_seen`, `worn_in_telling`, `absorb_account`) are written first inside this step, each equal to the frame form over the set, and then the frame forms go. `Situation.bears` becomes `Held`.
4. *4L1c, `talk`, `phrase`, `chronicle`.* `Move.topic`, `Notice`, `Utterance.claim` hold claims. `face` in `phrase` stops calling `to_frame`: it reads the message into a private record of the old composer's five roles (not exported, called `Reading`, not `Frame`), which 4L11 deletes with `sentence.rs`. The 198 questions about a filled role (13.3) are the known difference; they are counted before and after.
5. *4L1d, `overmind`.* `Op`'s five fields hold `Claim` and `Op` loses `Copy`; the two callers' patterns (`town/jot.rs`, `request.rs`) follow in the same step; `Rumour.claim`; the `spell_*` helpers are written from the message and the old `spell_frame` is their test until the step ends; the `claim_of(&topic)` doors of `society.rs`, `rules.rs`, `apply.rs`, `record.rs` go.
6. *4L1e, `town`.* The stored fields become claims and lose `Copy`; `What::Faded` carries `Held`; the builders of `claims.rs` become MCL builders (the old frame expression is their test until the step ends); `attack_claim` is built from the message first, then `attack_frame` is deleted (the order 13.4 gave). MCL has no operation that edits one role (13.4 gap 1): this step adds `with_role`, `without_role` and `ask_role` to `lingua::mcl` first, each tested equal to the frame expression over the set.
7. *4L1f, `app-game` and `app-headless`.* The four files of 13.5 are rewritten over the message; the six doors; the 13 uses of `app-headless` (the tests of `verify.rs` build their `Weighing` with an MCL builder; `stage.rs` reads the place of a held claim through `lingua::mcl` roles; `main.rs`).
8. *4L1g, `world`.* The frame builders are deleted; the twins' arguments change from `Verb`, `Ref`, `Thing` to the legend's concept ids and the entity names `event_message` takes; `Deed.frame` becomes a message. `Claim` must sit below `world` for `Deed` to hold it: if `know` depends on `world`, `Deed` holds a `lingua::mcl::Message` and the callers wrap it (the check is the first task of the step; moving `Claim` into `lingua::mcl` is the alternative and is made only if the wrapping costs a conversion in a hot path).
9. *4L1h, `lingua`.* The files of the first row go in one commit with the converters and the export; `Claim.view` and `exact` go with the last user (every claim is exact once the frame cannot be asked); `lingua-bench --check` and the inventory tests stay as they are.

`Claim` without its view: **equality, order and hash come from the message's canonical form** (`Message` already says in `mcl/mod.rs` that equality, order and hash are those of the canonical form: `canon.rs`, `bytes.rs`). The three differences from today are named so that nobody is surprised. (1) *Order.* Memories are sorted by the frame's derived order (verb, then roles) and the sorted order is hashed; the message's canonical order is the order of its bytes. Anything that takes "the first" of a sorted memory, ties included, can change a choice: 4L1a measures it (section 3) before any other step relies on it, and a place where the event sequence changes gets an explicit tie-break (confidence, then time, then the claim) added in the same step; the order is not copied from the frame. (2) *Equality.* On exact claims the two agree (proven by `claim_diff` over 7,121 frames); the inexact ones (a question about a role it fills, a time `About` over 65,535 days) were equal by their view and are now equal by their message: the count of pairs whose equality differs over the set is written in 4L1a's report and must be the 198 of 13.3 or fewer. (3) *Hash.* `hash_into` writes the message's canonical bytes, not the frame's, so every state hash moves once.

#### 2. What moves, once

All of it in 4L1a. After it, no step of 4L1b to 4L1h may move any of these.

| What | Moves how |
|---|---|
| `Minds::hash`, `Episodes::digest`, `Context::digest` (13.1) | claim bytes from the message; the order of the sorted memory |
| `Town::hash`, `Society::hash`, the `SIT` and operation lines, `Rumour` and the order of `Town` (13.2) | same |
| `Talk::hash_into`, `Circle::hash_into`, the group digest (13.3) | same |
| `Life::hash`, `domain_hash`, `Approaches`, `Conversations`, `Dispute`, the reasons' hash (13.4) | same |
| `Game::hash` (13.5) and so `docs/ui-baseline/digests.csv` and `digests-live.csv`, the `hash:` column only | same; the picture files do not change |
| `gate -Measure` state hashes, seeds 1 to 5 | all move once; every other column of the table (talks, quarrels, mood, counts) must not |
| `Episodes::encode` | version 2, the message's text in hex; the reader keeps version 1 (a token of the frame, through the legacy reader below) |
| `TOWN-CHOICE-1` rows (`ChoiceRecord`, `town/record.rs`) | `TOWN-CHOICE-2`, the token from the message's text; version 1 rows still decode (token, not state), re-encode as 2 and replay |
| `P1|` line (`overmind` record) | `P2|` from the message; `P1|` still read |
| `TOWN-RUN-2`, `-3`, `-4` headers and their day digests (`app-headless/run_record.rs`, `verify.rs`) | written as `TOWN-RUN-5` (it names `TOWN-CHOICE-2`); an older record's choice rows still decode, but its day digests were taken with the old bytes, so `verify` **refuses** it with the existing "historical domain needs the original replay engine" message of `TOWN-RUN-1` (this loses the verification of old recorded runs: said here so it is chosen, not found; the alternative, keeping the old hash alongside, costs a second hash of every state forever and is rejected) |
| `UKNOWN-SAVE-1` (`app-headless/save.rs`) | the save records the engine version and checks the world hash and digests on load: `ENGINE` goes `headless-1` to `headless-2`; an old save is refused with the existing "incompatible engine version" message (the test at `save.rs` 878 pins it); 4L1p reads `save.rs` to confirm which digests it holds before this is final |
| goldens that hold a state hash | the `golden/` pins of `know`, `overmind`, `town` and `headless-probe.txt` that print one; 4L1p lists them by running `UPDATE_GOLDEN=1` into a scratch copy and diffing, so the list is measured, not named here |
| goldens of text (`chronicle-pin-lines.txt`, `town-eight-lines.txt`, `app-game-pin-lines.txt`, `town-pin-said-*`, `chronicle-pin-spelled.txt`) | **must not change**; if one differs, the step is wrong |

The legacy reader: `lingua::mcl::token_v1::decode(&str) -> Option<Message>` reads the old token with a private record that is not `Frame`, not exported, and is only called by the three readers above; it is the one place where the old shape is spelled and it carries a note that nothing may take it for a type to build from. If the owner prefers to drop version 1 altogether, the three readers refuse the old tokens instead and the legacy reader is not written; 4L1a does that only on the coordinator's word.

**The rule for the re-record.** One by the coordinator, in 4L1a's merge, never by a worker: `UPDATE_GOLDEN=1` for the listed goldens, `gate.ps1 -Measure -Save` for the table, `docs/ui-baseline/check.ps1` with the digests written. The coordinator reads the diff of every file, and the commit says, for each: the sites that changed bytes, that the lines and numbers of the table other than hashes are equal, and the count of each changed row. A hash that is the same after the re-record at any later step is the proof of that step.

#### 3. How "nothing changes in what happens" is shown

A hash cannot show it once hashes move, so the comparison drops them. Written first, in 4L1p, run at 4L1a and again at every step:

- **`scripts/same_run.ps1` with an `--events PATH` flag of `app-headless`** (the flag is a few lines: one row per `Happening` of `sim`, with day, tick, kind and participants, and one per line said, in the form of `TOWN-SAID`; no hash and no digest column). The script builds the commit before 4L1a (`main` at its merge) once, into a separate target on D:, and the commit under test, runs seeds 1 to 5 over 30 days with `--living on --speech organic --log`, and compares four streams byte for byte: the events, the lines said (text and speaker), the chronicle (`--log`, every word and number), and the final `-Measure` table with its hash column cut. It prints the first differing row with the day, so a difference is found, not only counted. `scripts/compare_runs.py` already compares exports and times; the script reuses its `inspect_log` and `batch_files` readers instead of a second one.
- **A test `know/tests/order_same.rs`** over the pins: for the sorted claims of 5 seeds at day 10, the claims in the old order and in the new are the same multiset, and the one place that takes the first of a sorted set is listed with its result before and after.
- **Expectations.** At 4L1a: the four streams equal; only the hashes differ. If the events differ, the cause is the order (section 1) and the step is not merged until each place has its tie-break and the streams are equal. At every later step: the four streams equal and **every hash equal to the 4L1a recording**.
- **What this does not show:** a difference that needs more than seeds 1 to 5 and 30 days, or a path the headless run never takes (the player's menus; `app-game`). Those are the pins of 3G1p, the app-game golden files and `docs/ui-baseline` pictures, run by the unchanged `gate -Full` and `check.ps1`.

#### 4. The cost

`all_held(&self, who) -> Vec<Held>` builds each `Held` from a `Belief` (`Held::from`, a conversion of a frame to a message through `from_frame` and `to_frame` per belief: 72 microseconds a call). After 4L1b the store holds `Held`, which holds a `Claim`, and a read borrows: `held_of(who) -> &[Held]` (the order of `beliefs`) and `with_held(who, f)`; `all_held` stays only as a clone for the callers that must keep the list, and a clone of a `Message` is an allocation of its nodes, so no hot path uses it. Measure before 4L1b (4L1p) and after: (a) a micro bench in `know` (`benches` or a `#[test]` with `Instant`, run 1,000 times, median): `all_held` over a mind of 200 beliefs; the aim is the conversion gone, so about the cost of a clone or less; the borrowed read near zero; (b) the chat model's time per call as 3G1f measured it (the aim: back to the time before 3G1f's 80 times); (c) `gate -Measure` time of a 30-day run, alternated 8 times old and new, medians (the 3S7 method: 3.72 s before, 3.70 s after); a rise over 3 per cent is written in the report with its cause. The same measurement is repeated after 4L1a, because a canonical-byte hash is longer than the view's and `Minds::hash` runs at every state hash; if it costs, the hash writes a cached 64-bit value of the message (computed once when the claim is built) and the cache is part of the step.

#### 5. Steps

| Step | Files owned | Tests | Moves hashes |
|---|---|---|---|
| 4L1p | `scripts/same_run.ps1` (new), `app-headless/src/main.rs` (the `--events` flag), `know/tests/order_same.rs`, `know/benches` or a test, lists in the step's report | the tool run against itself (the same commit twice: equal) and against a deliberately changed rule (differs at the first row); the micro bench numbers | no |
| 4L1a | `know/src/claim.rs`, `episode.rs`, `lib.rs` (the hash); `lingua/src/mcl/token_v1.rs` (new); `talk` hash sites; `overmind/src/record.rs`; `town/src/record.rs`, `life.rs`; `app-game` six hash sites; `app-headless` `run_record.rs`, `verify.rs`, `save.rs` headers; goldens (coordinator) | the pins of 3S1c, 3S2h, 3S4b, 3G1k (each pinned the one place that reads a token or bytes); v1 token to message to v2 round trip over the 7,121 frames; v1 `TOWN-CHOICE-1` row decodes, re-encodes and replays; an old save and an old run record are refused with the messages above; the streams of section 3 equal | **yes, once** |
| 4L1b | `know/src/*`, `world/src/social.rs` (`Belief`), `overmind/src/situation` and callers of `beliefs` in the one-line doors | the twins of `concerns`, `account_of`, `has_seen`, `worn_in_telling`, `absorb_account` equal to the frame forms over the set, then removed; the bench of section 4 | no |
| 4L1c | `talk/src/*`, `phrase/src/*` (`face.rs`, `lib.rs`, `sentence.rs`), `chronicle/src/*`; the doors `claim_of(&topic)` stay for 4L1d | `phrase/tests/claim_diff.rs` (the 198 counted), the text pins of `phrase` and `chronicle` | no |
| 4L1d | `overmind/src/*`, and the patterns in `town/src/jot.rs`, `request.rs` | `spell_*` from the message equal to `spell_frame` over the set; the pins of 3S2p | no |
| 4L1e | `town/src/*` (not `answer.rs`, 3S7's, unless it names the frame) and `lingua/src/mcl/edit.rs` (new) | each builder equal to its old expression; `with_role` etc. equal to the frame edits | no |
| 4L1f | `app-game/src/{reads,claims,journal,scribe}.rs` and its tests; `app-headless/src/{verify,stage,main}.rs` | scan test of `claims.rs` becomes "no file names the frame"; the 21 rows of `digests.csv`; `check.ps1` | no |
| 4L1g | `world/src/social.rs`, `world/src/lib.rs`, twins' callers in `overmind/past.rs`, `rules.rs`, `hunt.rs`, `town/claims.rs`, `app-game/claims.rs` | `the_message_builders_equal_the_frames` is replaced by pins of the twins' text (the frames are gone, so the old text is the oracle, kept in a golden) | no |
| 4L1h | `lingua/src/*` as listed, `mcl/frame_*.rs` | `cargo build --workspace` with the type absent; the count command; `lingua-bench --check`; inventory tests | no |

Which can run at once. 4L1p alone first, then 4L1a alone (it touches six crates' hash sites, and every later step is measured against its recording). Then 4L1b with 4L1c together (disjoint crates; 4L1c leaves the `know` doors it calls). 4L1d needs 4L1b and 4L1c and so waits; 4L1e needs 4L1d (it calls the `Op` constructors, now over claims); 4L1f needs 4L1e (`What`, `Weighing`, `Intent` change type) but its `app-headless` part (the 13 uses) needs only 4L1b and may run beside 4L1d. 4L1g needs everything above it (its twins' callers are in those crates). 4L1h last. Test files of a crate belong to the step that owns the crate, because the tests build the frames: moving them separately would double the edits (13.4's count was 524 uses in tests). After each step: the gate (`-Fast` by the worker, `-Full` by the coordinator), the streams of section 3, and the hashes equal to the 4L1a recording.

#### 6. What stays, and why

- **`Verb`, `Mode`, `Ref`, `When`, `Where`, `Thing`, `Role` stay as no name.** Their meanings are in the MCL legend (283 concepts, acts, certainty, polarity, the fourteen roles); a reader that wants "the verb" asks the legend for the event concept of the message. A helper that names the concept (`Concept::Give`, or its id) is the legend's, not a copy. No enum shaped like `Verb` is kept: it would be the frame under another name (13.1 rejected exactly that).
- **`Feeling` (world, four parts of a relation), `TRADES`, `Beast`, `PlaceKind`, `Concept`, `Op`, `Intent`, `Act`** are not the frame; they stay (13.8, section 13 table). `Op` keeps its name and its variants, with claims in its fields.
- **The English words `Ref`, `When`, `Where`, `Mode` in `english/entry.rs`** are lexicon features; they may keep the names (renamed only if a later packet wants the count command to read 0 over the whole crate).
- **The old composer's `Reading` in `phrase`** stays until 4L11 deletes `sentence.rs`: it is private, named otherwise, and has the five roles only because that composer says five roles.
- **The legacy token reader** stays (private to `lingua`, three callers) unless the coordinator drops version 1.
- **Everything the frame could not hold stays out of scope:** a richer message (tense, source, certainty of Think) is still normalised before it becomes a `Claim` (`try_from_message`, 3S8). `Claim` keeps the check; it loses only the view.

**The risks, in order.** (1) The order: a canonical order that differs from the frame's can change a first-match anywhere in `know`, `overmind` and `town`; the streams of 4L1a show it and each place gets a tie-break. (2) `Deed` below `Claim` in the dependency order (4L1g). (3) Losing the verification of old recorded runs, chosen above. (4) A hash cost that makes `Minds::hash` slow (cache). (5) The frame's tests were the oracle of the builders; once they go, the oracle is a text golden of each builder, written at the step that still has the frame and kept.

**What 4L1p found, and the coordinator's decision (2026-12-15).** Over a set of 7,121 frames, 6,368 messages: 3,889 frames share a message with another, and about half of the same-verb pairs (692,222 of 1,328,842) order differently by the message's text than by the frame; byte order is not verb-major. Order matters at `town/talk.rs:74-85,297-309`, `act.rs:165,212`, `approach.rs:64-76`, `request.rs:374,451`, `context.rs:344`, `overmind/society.rs:338,560`, `know/memory.rs:187,199,200,285`, and in `app-game/game.rs:1298,1457`, `lines.rs:296` and the menus. Decision: **4L1a keeps the behaviour and moves only bytes.** `Claim`'s `Ord` is a key computed from the message that reproduces the frame's order (verb rank by the old verb order, then the roles in the frame's field order, then the modes), written once in `know/src/claim.rs` with a test over 4L1p's set that it sorts every pair as the frame does; equality and hash come from the message's canonical bytes. Where two frames share one message, the runs show whether any pair occurs in play: `same_run.ps1` must give equal streams; if one differs, the step reports the first row and its cause and is not merged. A canonical order of MCL's own, if ever wanted, is a later packet with its own recording. The cost: `all_held` 1.29 microseconds a belief (258 for 200), the chat model 59 to 78 microseconds a call with 40 beliefs; 4L1b's borrowed read removes it.

**4L1a after its step (2026-12-15).** A claim's hash and token come from the message (tokens and `Episodes` version 2, `P2|`, `TOWN-CHOICE-2`, `TOWN-RUN-5`, the save's `ENGINE` version 2; the v1 token read by `lingua::mcl::token_v1`). Its order key and equality come from its own view, not from the message read back: a question that names the role it asks reads back with that role empty, so a key from the message inverted 187,749 pairs and changed a topic chosen in the overmind world scenario (call 19 of seed 2), which `scripts/golden-diff.py` caught and `same_run.ps1` could not, since no game reaches it. With the key from the view, no pair inverts and two frames that share one message stay unequal, as before. The re-record moved 1,227 golden lines, every one equal to its old line once hashes, tokens and versions are masked; same_run gave 20 of 20 streams equal. New state hashes (10 days): seed 1 e5ff1a47a265495f, 2 5d716f455aece932, 3 a530cc39d374a9ed, 4 f7e23e11886407c3, 5 d125e695d0d99918; every later step of 4L1 keeps them. Left for 4L1h: when the view goes, the order key must be computed from the message the same way (the role a question asks kept in the key).

**4L1g after its step (2026-12-15).** `world::social` keeps only the message builders (`incident_message`, `deed_message`, `feels_message`, `asks_feeling_message`, `owes_message`). The five frame builders moved to a module behind the feature `fx` of `world` (dev-dependency of `know`, `overmind`, `town`, `app-game`, `chronicle`, `phrase`, `talk`; none in shipped code): the old tests of those crates still build frames with them and 4L1h deletes the module with the frame. The old text is kept in `golden/world-pin-messages.txt` (443 lines, written from the frame builders before they went; the test `the_message_builders_say_what_the_frames_said` replaces `the_message_builders_equal_the_frames`). The one shipped caller left, `overmind/past.rs`, built `Deed.frame` with `deed`; it now reads `to_frame(&deed_message(..))`, pinned equal to the old builder for the six deeds `past` draws (a general message does not read back as the frame: 245 of 420 odd verb, role and thing combinations differ, as `Kill` with an item). `Deed.frame` stays a frame until 4L1h (it is `Copy` and `Claim` sits above `world`). The callers in `rules.rs`, `hunt.rs`, `town/claims.rs` and `app-game/claims.rs` already used the twins. Hashes: none moved; golden-diff 0 lines. For 4L1h: `Frame` is still named (shipped, tests) in `know` 73, 74; `overmind` 20, 70; `town` 21, 121; `app-game` 14, 148; `phrase` 21, 35; `world` 20, 1; `chronicle` 0, 8; `talk` 0, 13; `lingua` 99, 58.

## 14. Not checked

- The outside sources were read as search summaries, except the public MCL repository (read in the parts named in section 6.1), the TinyStories paper (the first third in its own text, the rest summarised by the tool that fetched it) and four pages of the E2E report. The specification of agent communication acts (FIPA) could not be fetched; its shape (an act, a sender, a receiver, a content, the language and vocabulary of the content) is taken from summaries.
- No figure for the speed or size of a small model on this project's kind of processor was found or measured.
- Nothing proposed in sections 7 to 10 has been written as code or tried against the corpus.

## 15. Amendments from the worked examples (packet 1L10, 2026-12-15)

Writing 60 lines and 20 answers by hand against section 7.4 broke these rules; each is decided as follows and belongs to version 1.

1. **Spelling of operator kinds.** The kind of If is part of its name: `If.open`, `If.unlikely`, `If.counter`; AsksFor carries its role: `AsksFor.place`.
2. **Time and place are adjuncts of every event.** A signature lists what an event needs and may take beyond them; `time` and `place` may be added to any event (five examples broke the rule without it: "working today", "eat since yesterday").
3. **Descriptions of more classes.** A role of quality or time holds a description of a quality, feeling, need, time, skill or relation (`En D Hunger`, `En D Tomorrow`); section 7.4 allowed descriptions only of persons, trades, things, places and animals.
4. **A name the world does not know** is an entity `name:k`, the k-th entry of the message's names. The text form ends with a segment ` | names Ilka,Tom` when there are any (a capital and up to 23 letters each; at most 4); the byte form carries them after the nodes as length and bytes. Names the world knows stay ids, spelled through `Names` ("My name is Ilka").
5. **Sources.** `Told(unknown)` is allowed ("I was told that..."); a day is relative to today, `t:past@-1`.
6. **One act a message.** A line of two sentences is two messages (a greeting and a question); an answer joins them by two `say` (realize_many).
7. **Order of attributes** in the text form: `t:`, `a:`, `m:`, `neg` ("t:past m:should neg"); the grammar of 7.4 listed the alternatives without an order. The validity rules of the code add two: a role at most once in an event, and at most three qualities in a description.
8. **The legend's version 2** (packets 3L1, 3L2, 3L5, 2026-12-15): 51 rows appended, so version 1's rows keep their numbers: the events Lose and Happen, the things News, Illness, Mistake, Rain, Weather, Trouble, Danger and Shortage, the need Rest, and 40 qualities (hot, cold, full, empty, ill, tired, ...); 283 concepts. The byte form carries version 2 and refuses version 1; the text form keeps its tag `mcl1`, which names the grammar, not the legend. English concepts and acts are now defined in the core (`lingua::concepts`, `lingua::acts`) with total maps onto MCL; the English module only maps words onto them.

9. **Five rows appended for the questions villagers ask** (packet 5L3b, 2026-12-15): `Season` (time), `Family` (relation, the kin of a person), `Like` (event, `agent patient|theme|topic`: the verb, where `Liking` stays the feeling), `Distance` (thing), `Duration` (time), rows 283 to 287, 288 concepts. The qualities `Far` and `Near` were rows 224 and 225 already; the English `Quality` gains them. Version 1 and 2 rows keep their numbers and meaning, so the legend stays version 2 (no stored byte form holds a row above 282; the byte form is unchanged). A concept is added in this order: the row in `docs/mcl-legend.tsv` and `mcl/table.rs`; the English concept in `concepts.rs` (list `Concept::MORE`, with its row in `mcl()`), or the quality in `english/mod.rs` (`Quality::MORE` and `Quality::mcl`); its spelling in `english/lexicon.rs` (`LEX` or `QUALITY_WORDS`), which the composer writes from and the reader reads back from; then the reader's shapes (`roles.rs`, `read.rs`) and a test that spells and reads each. The progressive is not a new row: MCL already has `a:ong` (`Aspect::Ongoing`); the English `Content` gains `ongoing`, which the adapter carries as that aspect both ways and the composer spells ("What are you doing?"). The shapes: "What season is it?" asks the thing of `Be` whose theme is the season; "What are you doing?" is `AskWh(What)` of `Do` with `ongoing`; "What do you like?" and "Do you like X?" are over `Like`; "Do you have a family?" is `Have` with `Family`; "How long have you lived here?" is `AskWh(HowMuch)` of `Live` with the thing `Duration`; "How far is the inn?" is `AskWh(What)` of `Be` whose agent is `Distance`, the place the inn and the thing asked; "Is it far?" and "Is the inn far?" are `AskIf` of `Be` with the quality `Far`. The town answers each only from what the world models: the season from the calendar, the activity from the schedule, distance from the map (the larger tile difference from where the asker stands to the place's door: at most 10 is "near", up to 30 "a short walk", else "far"; the map is 96 tiles wide); likes, kin and the years in the town are not modelled, so "I won't say.".
10. **Two rows more, and six English concepts** (packet 5L3c, 2026-12-15): `Talk` (event, `agent topic [recipient]`: speech as an event with a topic, "What are people talking about?") and `NoticeBoard` (thing, `[amount holder place]`: the board where notices are posted), rows 288 and 289, 290 concepts. `Happen` (233), `Arrive` (58), `Remember` (52) and `Lose` (232) were rows already; the English `Concept` gains them, with `Talk` and `NoticeBoard`, in `Concept::MORE` (100), so the lexicon spells them and the reader reads them. `Happen` takes its topic in `Content.thing` ("What happened?" is `AskWh(What)` of `Happen` with the thing asked), as `Like` does; `Talk` the same ("What are people talking about?": agent the people, thing asked, time now); the topic of those two events may be the thing asked or an unknown thing ("Has anything happened lately?"), though a topic is otherwise a proposition (`mcl/valid.rs`). **Multi-word entries** are entries of `LEX` whose spelling holds a space ("notice board", "notice boards"): the tokenizer joins the words of a line that spell one into one token before any reader looks at it, so the reader reads "notice board" as one unit and "board" alone stays a plank, and the composer writes the same spelling from the same table (`noun(NoticeBoard, "notice board", "notice boards", Thing)`; a test spells and reads each). "these days" and "lately" are the same kind of unit for a time: both read as `Time::Now`. "called" is a naming: "What is this place called?" is `AskWh(What)` of `Name` with the thing asked and the place as its owner, as "What is your name?" has the addressee; "nearby" is the quality `Near` ("Is there an inn nearby?" is `AskIf` of `Be` with an inn and `Near`). The town answers from what it holds: `news.rs` takes `Happen` and `Talk` as the news, "What is on the notice board?" as the board, "who needs a hand" as the need of help; `place.rs` takes the name of a place and the near places.

**What the examples lost, wanted in the legend's next version** (none blocks stage 2; each is an `Nx` or a nearer concept today): weather (rain); the events Lose and Happen; the concepts News, Illness, Mistake and the need Rest; qualities Hot, Warm, Open; comparison (more, too, earlier, best); quantifiers (any, every, nobody); spans of time (since, until, for a while); a role `way` ("how do I get to"); an `asked` proposition ("why?") and an `asked` with a class ("what's your name" asks for a Name); a place for each trade's workshop (the bakery). The context wants a fourteenth record, a place's shortage (answer A13).


**3S7 after its steps (2026-12-15).** All six worker steps merged (3S7p, a, b, c, d, e); after each the pins of every line said, the other pins, the golden files and the state hashes of five seeds over ten days were unchanged, and the time of a 30-day run did not move (eight alternated runs of 3S7d: medians 3.72 s before, 3.70 s after). A reply carries `Turn.said`, one answer per plan, with `to` the facing record of 3S6's context; a self-started line keeps its answer in `Motives.last_answer`; the chat counts `Via` (adapter, passed, text) in no hash and no output. The final counts are those of the kinds pin (`golden/town-pin-said-kinds.txt`): replies 1,497 through the adapter and 148 passed; self-started lines 1,733 through the adapter, 1,526 passed, 279 with no plan. What 4L11 starts from is that pin's passed rows (quantities, determiners, `Want`, `Need` with an infinitive, named things); what 3S5b starts from is the message of each `Said`, which is the reader's MCL of the plan. Open: the reverse of `Op::say_operation` loses `Vouch`, `AskToJoin`, `Sly` and a `Maybe` under `DontKnow` (3S9 must record them beside the operation); `sell_from_place` in `reply.rs` does not yet go through `world::things::check` (3G2's note; 3S7b left it, as it was asked to).

### 15.10 The gate of the old parser (5L3d, 2026-12-15)

Decision, before the code: the English `Concept` enum is not grown and `ALL` is not touched (it is frozen: the town draws a villager's vocabulary from it, and a longer list would move every draw and every hash). It already holds the legend concepts the reader and composer use, as `Concept::MORE`. The fault was only in the gate: `read.rs` let a `MORE` concept through always, while `analyze.rs` (the older parser) asked `cx.knows` for every concept, and `cx.knows` of a villager holds `ALL` concepts only, so lines with arrive, remember, lose and every other `MORE` word stayed unknown to it. The old parser now uses the same rule as `read.rs`: a concept outside `ALL` is understood always; one inside needs the listener's vocabulary. `everything()` and the villagers' vocabularies are unchanged (`says` stays `ALL`: a villager does not yet say `MORE`), so nothing that iterates `ALL` moves; the only changes are lines that now read.

**Note after 4L1h3 (2026-12-16): the frame type is deleted.** `Frame`, `Verb`, `Ref`, `Where`, `When`, `Thing`, `Mode`, `Role` (the frame's) and `Names` are gone from `lingua` and `world`; `cargo build --workspace` passes without them. What replaces them is a derived reading of a message, `lingua::mcl::gist::Gist` (fields `verb`, an MCL concept name, `agent`, `patient`, `thing`, `place`, `time`, `mode`; parts `Who`, `Site`, `Moment`, `Stuff`, `Stance`, `Facet`), read from the message by `Gist::of` and never the source of a claim: a `Claim` is equal, hashed and written (token version 2) by its message's canonical bytes, and its order comes from the reading. This is a rename of the vocabulary, not a rewrite of every reader onto `mcl::edit`: the readers that the design allowed as private records (phrase's `Reading`, town's builders) stay, and phrase's old `sentence.rs` stays for 4L11. `world::Namer` is the old `Names`. Dropped on purpose: the token of version 1 (the frame's spelling, suffix `~`) and the `P1|` record line are no longer read (`Claim::decode` and `decode_record_phase` refuse them); `Claim::exact()` and `encode_v1` are gone, so a question that names the role it asks about (`ask(agent steal(agent:P2 ...))`) is the message without that role; its specificity is 3 lower, which moves the `specificity` and `weight` numbers of those pinned scenarios (`golden/overmind-pin-*`, `talk-pin-*`) and no game run. Test bridges for readings are `know::fx` (`GistForms`, `Belief`) and overmind's `doors` under the feature `fx`. Counted by 13.1's command, what is left is not the type: `platform::Frame` (the pixel buffer), `lingua::Wh::{Where, When}` (the question words), town's own `minds::Mode` and `fixtures::Where`, and the English words "Where" and "When" in comments and in the questions put to the reader in tests.

## 16. Conversation and memory: focus, listening, the dictionary of concepts (research and proposal, 2026-12-17)

The owner's aim (2026-12-17): villagers attend to a conversation, and their memory, which the game rests on, grows wider and their answers more alive through a dictionary of concepts, while their wording stays organic through synonyms. This section is the research (the code as it is, read with anchors on 2026-12-17; the owner's lexFlex; the literature) and the proposal that makes the four parts one design. Nothing in it is built. The decisions it asks for are in 16.10; stage 9 of the master plan would build it.

### 16.1 One principle: memory holds meaning, words stay in the language

Every part below follows from MCL's first rule (7.2: one meaning, one form), carried from the message into memory:

1. **What a villager keeps is meaning**: legend concepts and world ids, never words. Two villagers who heard "a loaf" and "some bread" hold the same memory.
2. **Synonyms live only at the two edges.** Reading maps many words to one concept; speaking picks one word for a concept, by person. Organic wording costs memory nothing and never splits it.
3. **Attention decides what enters and how strongly.** Listening is the gate between hearing and memory (how much is read, at what sureness); focus is the working memory of the talk (what is active now).
4. **The dictionary links concepts, not words**: kind of, unit of, made from, sold by, made at, found at, used for, eases (a need), opposite. Memory is found again through the links, so a question about food finds a memory about bread, and an answer can join two memories.

```
heard text ─► reader (words and synonyms ─► concepts) ─► MCL message
  ─► listening (how much is read and kept)  ─► focus (what the talk is about now)
  ─► memory (claims as MCL, sureness scaled by listening)
  ─► answer: memory searched from the question and the focus, through the dictionary
  ─► MCL reply ─► reference form from focus ("it", "the bread", "a loaf")
  ─► composer (the person's own word for each concept) ─► text
```

### 16.2 What exists (the code read on 2026-12-17)

**The talk.** Under `--profile full` the only live conversation is the chat's `Conv` (`town/src/speech.rs:334`): one per pair, dropped after 10 minutes of silence (`STALE`, `:176`) or a farewell. The old group talk (`conversation.rs`) is off in organic speech. Player and villager lines pass one door: `say_with`, `route`, `engage`, `speak`.

**What was talked about is kept four times, and the four do not feed each other:** `Conv.ctx.referents` (`know::Context`: 8 referents with an integer salience, +20 a mention, forgotten after 12 turns; fed only by the resident's own answers, read in one place, `reply.rs:1020`, for "How much?"); `Conv.refs` (6 things, never a person, read by the frame reader); `Conv.mentions` (12, the older reader's, not hashed); `Conv.last`. What the player says never reaches `know::Context`. `Context.topic` and `pending` (the open questions) are hashed but never set. The frame reader binds "he" and "she" from `refs` only, which hold no persons, and guesses sex from the parity of the id (`frame.rs:358-367`).

**The answer's words.** Answers always say "the X" (`reply.rs:214`, `:1090`); none chooses "it", "the bread" or "a loaf" from the talk. A villager's self-started line is worded with an empty context (`motive.rs:2296`). The composer reads no conversation state; it says a pronoun only for `Ent::Thing`, `Place` and `Person`, never for a description, and `Say` drops a thing's id (`say.rs:377-385`).

**Listening, in pieces.** `Member.engagement` is a hashed `u8` set to 100 on every line and never lowered (`speech.rs:1642`). `willing_toward`, `patience_toward`, `pace`, `stance`, `Mood::manner` (`reply.rs`), `turns::leaving` (Grudge, Hunger, Late, Work; `turns.rs:127`), and `wait.rs` (Attending, Restless, Leaving, with the signs "They are listening.", "They glance away.", "They turn to go."; menu talk only) each do a part. The language profile's "not understood" (`profile.reads`, `speech.rs:1186`) lowers the reach of a line but does not change the reply. `know::nested::depth_limit(attention, busy)` waits for a per-person attention number nobody passes. No listener ever doubts what it is told.

**Memory.** A claim is its MCL message, but `Claim::try_from_message` (`know/src/claim.rs:153`) requires the town's `Gist`, which holds 20 verbs (`mcl/gist.rs:235`), the 17 trades of the `trade` lines, 4 animals, 12 items (`mcl/codes.rs:12-21`) and 16 feelings. The language knows 239 English concepts and the legend 327 rows; 10 of the 20 verbs have no English word. So what is heard is kept only inside that narrow vocabulary (`town/src/hear.rs:164`), and the player's own facts need a store of their own (`player_facts.rs`). Memory is found by exact claim or by field (person, place, verb, day), never by concept; fading generalises a memory (bread to food to a thing, `mcl/ladder.rs`) but nothing uses that to find one. Many answers read the world, not memory (`place.rs:329`, `trade_where`). `know::episode` has recall by cue but no caller outside `know`.

**The dictionary that is not there.** Relations between concepts are written by hand in at least six tables that disagree: `lexicon.rs` (`gen`, an is-a chain), `mcl/ladder.rs` (`FOODS`, `TOOLS`), `answers/fallback.rs:49` (`trade_of_topic`), `answers/place.rs:68-95` (`kinds_of`, `trade_of`), five `concept_of` tables for world kinds (`reply.rs`, `motive.rs`, `news.rs`, `orders.rs`, `own.rs`), and `speech.rs:257` (`trade_words`). Made-from is only in `ledger.rs` recipes, on world kinds. The legend's `joins` column is free text nothing reads.

**Synonyms.** The reader folds 43 lexicon entries with `alt` spellings into one concept each (bread and loaf, inn and tavern, child and kid), which keeps rule 1 but also merges real differences (drink is read as eat, wait as stay, feel as be, stew as meal, flour as wheat). The composer says the first spelling, except for two item words (wheat and flour, wood and timber) drawn from a person's learned `Variants`, and the idiom slots (`idiolect.rs`). `Profile.vocabulary` is set and read nowhere.

**Names already taken:** "attention" (7S1, thinking detail by distance), "heed" (standing in the town, `phrase::Heed`), "engagement" (the member field), "ear" (overhearing), `Interest` (an affect channel). This section uses **focus** (the talk's working memory) and **listening** (the level per listener).

### 16.3 What the literature and lexFlex give

None of it is taken as code (decision 24); designs to learn from, read through summaries and searches on 2026-12-17.

| Source | What it is | What to take | What to leave |
|---|---|---|---|
| Grosz and Sidner (1986), the attentional state | a discourse as a stack of focus spaces, one per segment, pushed and popped with its purpose | the focus as a bounded store per talk that a change of topic demotes and does not wipe | the stack of segments: the talks are short |
| Centering theory (Grosz, Joshi and Weinstein 1995) | each line ranks its entities, subject over object over the rest; the best ranked that goes on is what "it" or "he" most likely means | a weight by role: agent and topic above patient and theme above place and time | the classes of transition |
| The givenness hierarchy (Gundel, Hedberg and Zacharski 1993) | in focus, activated, familiar, uniquely identifiable, referential, type identifiable; each licenses a form: "it", "this" and "that", "that N", "the N", "this N", "a N" | the reference form from the referent's state in the talk: a pronoun when in focus, "the" when both know it, "a" when new | the fine steps between "this" and "that" |
| Questions under discussion (Roberts 1996; Ginzburg's KoS) | a dialogue keeps the open questions; a fragment ("And the fish?", "Tomorrow.") is read against the one on top | `know::Context.pending` and `topic` are this, unwired: a fragment is the open question with one role replaced | the formal semantics |
| Spreading activation (Collins and Loftus 1975); base-level activation in ACT-R (Anderson) | a memory is found by its own strength (how often, how lately) plus activation spreading from what is in mind now along links | recall from the focus and from related concepts: a cue reaches a memory one link away at a lower score | logarithms and floats: integer steps instead |
| Memory retrieval of generative agents (Park and others 2023) | memories scored by recency, importance and relevance to the moment | the same three terms in integers: age, the episode's salience, how many concepts the memory shares with the question and the focus | a language model to rate importance |
| Engagement (Sidner and Lee 2003 to 2005; Bohus and Horvitz 2009) | the process by which participants start, keep up and end their connection; the system senses it and acts to keep or close it | listening as a level kept up or lost at each turn, with visible signs and a leave-taking when it falls | sensing by sight |
| Versu (Evans and Short 2014) | a conversation as a social practice with a selected speaker and a set of open topics, cleared by a long pause | topic as state that silence clears (our `STALE`) | the authored practices |
| Talk of the Town (Ryan, Summerville, Mateas and Wardrip-Fruin 2015) | characters observe, tell, misremember and lie; knowledge decays and mutates as it passes | confirmation that `know`, `hear`, `blur` and `deceit` are the right base; the new part is the gate of listening on what is kept | |
| WordNet (synonym sets, hypernyms, meronyms); ConceptNet (IsA, PartOf, UsedFor, AtLocation, MadeOf) | words grouped by meaning; meanings joined by a few kinds of relation | synonyms as many words to one concept; a small closed set of relations as a constant table | the size; anything outside the game's world |
| lexFlex (the owner's repository, read 2026-12-17) | a deterministic Polish and English engine around an interlingua. Its discourse layer (salience, topic, shared knowledge, information structure) is specified, mostly not built (its own `docs/DISCOURSE.md` calls it v0.2+). Built: a zero-subject carry within a text, and a document coreference resolver with integer scores, a threshold of 700, an ambiguity margin of 140, a distance penalty and "ambiguous" as a legal result | the resolver's shape for `Context::resolve`: a sum of small integer terms, a threshold and a margin, a hard cap on distance; its Polish paradigm tables as data for 8L4 (744 Polish lexicon entries, 8 noun and 10 verb paradigms, no aspect pairs or imperative) | its float salience, the graph edges, binding theory, the rebuild of every earlier turn, its name-matching coreference |

What the game already does better than these sources: ids from the world instead of name matching; bounded, hashed state; open questions with a lapse; "Which one do you mean?" instead of a guess; willingness and relation as named numbers.

### 16.4 Focus: the working memory of a talk

**One store**, in `know::Context`, one per `Conv`, keyed by world ids and legend concepts (`RefKind::Person`, `Thing`, `Place`, and a new `Kind(concept)` for a thing spoken of without an id: "bread" in general). `Conv.refs` and `Conv.mentions` become views derived from it, so 6L5 deletes only the derivation.

**Fed from both sides**: every line read (the message's entities: `Ent::Person`, `Thing`, `Place`, `Name` resolved to a person, `Desc` to its concept) and every line said, at the places that exist (`engage` and `speak`, never inside `respond`, which runs twice).

**Salience in integers**, computed when read, not stored as decay: a mention adds by role (agent or topic 40, patient or theme 30, recipient 20, place or time 10), a repeat adds 20, a question about it adds 30; each turn since the last mention takes away 10; at most 8 referents, forgotten after 12 turns as now.

**The topic is the open question** (QUD): a heard question goes to `pending` (`Context::ask`), an answer closes it (`Context::answer`), and `topic` is the frame of the top one. A fragment is read against it: "And the fish?" after "How much is the bread?" is the same question with the theme replaced; "Tomorrow." after "When will you come?" fills its time.

**Resolution with a threshold and a margin** (from lexFlex's resolver): the best referent of the right kind (person for "he" and "she", thing for "it", place for "there") wins only when its score is at least the threshold and at least the margin above the second; otherwise the line is ambiguous and the existing repair asks "Which one do you mean?". Sex comes from the world, not from the parity of the id.

**The reference form, by the givenness hierarchy**: when the answer names a referent that is first among its kind and was mentioned in the last turn, it says the pronoun ("It costs 2 coins."); when it is in the focus or in shared memory, "the" ("The bread is fresh."); when new, "a" or a unit ("I have a loaf."). The answer sets this on the plan; `Say` keeps a thing's id (`Ent::Thing`) so the composer can say "it".

**Self-started lines** take the pair's focus when the pair has a talk (`Chat::thread_of`), so a villager may go on about what was just said.

### 16.5 Listening: how much a villager takes in

**One level per member of a talk**, 0 to 100, in place of `Member.engagement` (already hashed, already read as a rank by `engaged` and by the choice of who answers). Set when the talk opens and again at each heard line, in `engage`.

**What moves it** (all integers, from numbers the town has):

| Input | Source | Direction |
|---|---|---|
| base | `Character.patience`, `curiosity`; `willing_toward` | the start |
| interest in the line's concepts | `interest(person, concept)`, 16.6: trade, likes (`Bio.likes`), pressing needs, own people, news for a high `gossip` | up |
| the relation | liking, familiarity, obligation; fear and hostility | up; down |
| own state | at work or pledged, hunger 70 or more, late hour, tiredness (`Needs::rest`, to be put on `Ground`), anxiety | down |
| being named or addressed | `names_in`, `u.to` | up |
| length | lines in a row; each line keeps a share, as `wait.rs` keeps 92 percent | down |
| lines not understood | `profile.reads` false; the reader's unknown parts | down |

**What it changes**, each at a place that exists:

| Level | Effect | Place |
|---|---|---|
| 0 | does not listen | the ignore rule of `route` (`speech.rs:1177`) |
| under 30 | curt; leaves soon, with a new cause "Bored" or "Busy"; the sign "They glance away." in the free chat as in the menu talk | `turns::leaving`, `wait::sign` |
| under 50 | a line above the listener's level or with unknown parts gets "Sorry, what?" instead of an answer (the profile then shapes the reply, which it does not today); shorter answers | `respond_one` `clear` (`reply.rs:704`), `Mood::manner` |
| any | what is kept from the line has its sureness scaled by the level | `hear::normalise` (`hear.rs:165`), `overhear::keep` |
| 60 or more | volunteers a further remark; holds more of others' thoughts | `turns::more`, `know::nested::depth_limit` |
| 60 or more, with a contrary belief | doubts the speaker: "That's not what I heard." (new work) | `deceit`, `presume` |

### 16.6 The dictionary of concepts and the reach of memory

**One constant table in `lingua`** (`mcl/dict.rs`), keyed by legend row (`mcl::Concept`, the stable key; rows only appended), holding for each row a `kind_of` and a short sorted list of `(Relation, Concept)`. Relations, closed: `KindOf`, `UnitOf` (loaf of bread), `MadeFrom` (bread from flour), `SoldBy` (a trade), `MadeAt` and `FoundAt` (a place kind), `UsedFor` (an event), `Eases` (a need: bread eases hunger), `Opposite` (for qualities). It is seeded from the six hand tables, which then read it; `lexicon.rs`'s `gen` and `ladder.rs`'s lists are derived from it, and the existing chain test checks it. The legend's `joins` becomes this table. World kinds map to legend rows in one table in `town`, not six.

**Wider memory.** A claim may hold any valid message whose concepts are legend rows: `Gist` keyed by legend concepts instead of the 20 verbs and 12 items (or a claim whose gist is optional). The canonical bytes are already the message's, so a claim kept today keeps its bytes; more is kept, so runs change, behind a switch. The way that moves nothing when off: the gist's verb may be any event row of the legend (its `&'static str` name comes from the legend table), the twenty keep their order indexes and a new verb sorts after them by legend row; a thing outside the twelve items is a new `Stuff::Concept(mcl::Concept)`; the town's matches on verb names (`"Steal" | "Attack"`) stay as they are.

**Recall through the dictionary.** `Minds::held_about(who, concept, steps)`: the claims whose message names the concept, or one within `steps` links of it, ranked by an integer score in a total order: sureness, recency, the claim's salience, and how many of its concepts are in the question and the focus, each step of a link costing a share. This is spreading activation in integers.

**Answers that join memories**, in `town/src/answers/` (`combine.rs`): "Where can I buy food?" walks food to its kinds (bread, meal, fish), each to `SoldBy` (baker, host, fisher), each to a person the villager knows of that trade and their workplace, and answers from what the villager holds, with its sureness ("The baker sells bread, at the Mill Bakery." or "I think the host has stew."). Which trade sells what is learnt as state memory, so it passes between villagers as hearsay, with sureness and fading, instead of being read from the world.

**Interest**, `interest(person, concept) -> 0..100`: the person's trade (its goods and place), likes, pressing needs (through `Eases`), own people, the gossip trait for news; spread one link through the dictionary at half strength. It feeds listening (16.5), what a villager volunteers, and the ranking of recall.

### 16.7 Synonyms: organic wording that memory never sees

1. **Safe synonyms are said, not only read.** A lexicon `alt` spelling marked safe (child and kid, inn and tavern, shop and store, town and village, home and house, wood and timber, builder and carpenter) becomes a wording a person may choose; the two copies of the item-word choice (`realize.rs:46`, `voice.rs:81`) give way to it.
2. **The choice is the person's and stable**: one more `Domain` of `Variants` (learned, spread by understood speech) or a profile drawn as `idiolect.rs` draws its slots, by person and concept, never by line number, so a villager keeps their word. A word the person has not learnt (`Repertoire`, `Profile.vocabulary`) is not chosen.
3. **Lossy merges become concepts.** Spellings that are not synonyms (drink, wait, feel, stew, flour) get legend rows of their own, appended, with `KindOf` links (drink a kind of consume; stew a kind of meal), so the reader stops merging them and memory keeps the difference, while recall through `KindOf` still finds them from the general word.
4. **The check is the round trip**: every wording a person can say reads back to the same concept (the pattern of `idiom_wordings_read_back`).

### 16.8 Measures (baselines first, predictions before the code)

The dialogue lab (`uknown-headless dialogs`, its `CtxView`) and the said corpus carry the measures. A baseline packet records today's numbers before any code, so the predictions below are checked against measured starts:

| Measure | Today (to be measured) | Prediction after stage 9 |
|---|---|---|
| follow-ups read right ("How much is it?", "And the fish?", "Where is he now?", "Who is she?"; 40 lines over 4 scenes) | expected low for persons and fragments | 80 percent or more; no wrong binding where today there is an honest "Which one?" |
| reference form right by the givenness rule (pronoun, "the", "a") over the said corpus | 0 (always "the") | 90 percent or more |
| questions that need a join ("Where can I buy food?", "Who sells salt?", "Where can I find fish?"; 30 lines) | "I don't know." for most | 70 percent or more answered from memory, none from ground truth the villager could not know |
| what a resident holds after 10 days (claims per person; distinct concepts) | measured | concepts held at least three times today's |
| listening: share of long player talks ended by the villager, by cause | none for boredom | 10 to 30 percent, causes spread; villager-villager line count per day within 10 percent of today |
| switches off | | every hash and golden as before |

### 16.10 Owner's decisions (2026-12-17)

Decided by the owner on 2026-12-17 (foundation decision 56):

1. **Memory holds meaning, synonyms only at the edges** (16.1): in force. No answer reads ground truth the speaker neither perceives nor holds in memory.
2. **Wider memory** (16.6): in force for organic play (`--profile full`, switch `wide-memory`); `Claim` holds any valid legend message while keeping existing 20-verb bytes and order keys unchanged.
3. **One dictionary of concepts** (`mcl/dict.rs`) and **one world-concept bridge** (`town/src/concepts.rs`): in force, replacing the scattered hand tables.
4. **Names**: **focus** for the talk's working memory and **listening** for the 0 to 100 level per listener.
5. **Autonomy in talk**: a low-listening villager may end a player's talk (`Leaving::Bored` / `Busy` after visible signs) and an attentive villager (`listening >= 60`) with a contrary memory may voice doubt aloud.
6. **Order and primary target**: organic play (`--profile full` / `--organic all`) is the primary target; sub-switches in `Organic` exist only to speed up and isolate tests. Build bottom-up: dictionary and world bridge first, then wider memory, recall and joined answers, focus and QUD, reference forms, personal synonyms, and listening.

## 17. The chat lab (`talk`, 2026-12-17)

A tool beside the game for talking with villagers by hand and by script. It adds nothing to the game: the engine is a module of `app-headless`, the screen is a program of its own under `tools/talk-tui` with its own workspace, and only the screen uses `ratatui` (FOUNDATION decision 57).

```
tools/talk-tui (ratatui)  --lines of text over stdin/stdout-->  uknown-headless chat --serve | --script
                                                                crates/app-headless/src/chatlab
```

**Comparing starts.** The profile name names a bundle of defaults. A comparison records the effective seed, town size, people, history, clock, speech, will, learning, affect, attention and player position, with a source for each value. It keeps the original startup observations. A value obtained by expanding a known option is marked as derived. A missing runtime value is marked as unknown. Report every difference and unknown before comparing dialogue quality.

**Following a reply.** The laboratory associates a read and a reply with the line number and the pair of speakers. Its trace distinguishes a missing observation from a reading that found nothing, and records the binding result, heard token spans, selected meaning, planned wording and delivered parts. The recent reply buffer is bounded and stays outside saved state.

**Candidate evidence.** The laboratory can record the first observed reason a reading was excluded, the affected span, and how many entries it retained. A damaged reading that drops a denial is distinct from an unknown word or a tie. Record only what the selected reader observed, and report when a cached result has no rejection detail. The selection runs in the same order with diagnostics enabled.

**Answer evidence.** The laboratory observes eligible records after the resident's knowledge and disclosure filters. Each inspected source has an outcome such as selected, already told, beyond the limit or unavailable to the wordings. Planned answer parts are linked with what arrived, by part identifier. Private content remains behind the disclosure filter.

**Talk quality.** The rubric records naturalness, relevance, specificity, grounding, references, repair and initiative. Each judgment applies to an identified delivered turn. It can pass, fail, be inapplicable or remain unmeasured. Count independent conversations separately from turns, observed speaking opportunities and pairs where fact or wording identity is available. The fifty graded historical talks retain their original labels tied to the frozen archive.

**Unseen talks.** Seal whole scenarios before tuning, keeping families, paraphrase groups, seeds and world-scoped participants together. Publish counts and manifest digests. Keep the prompts with their custodian. The author of the sealed cases stays out of tuning and judging for that wave. Use two readers working independently to score blinded outputs. Reveal a set after one evaluation, archive the first result and move exposed cases into diagnosis. If disclosure or overlap is found before evaluation, retire the affected family and its siblings, check replacements for disjointness and publish a new seal before running.

**Everything is a line.** A live command, a scene file, a script and a saved talk are the same lines. A session is the list of lines that changed it. A line that changes how the town is born (seed, profile, cast, trait, ...) rebuilds the town and plays the other lines again; the engine is deterministic, so `/undo`, `/save` and `/compare` follow from the list.

### 17.1 Commands

A line that does not start with `/` is said aloud to the person spoken with. Empty lines and lines starting with `#` do nothing. An unknown command or a bad argument is refused and changes nothing.

| Line | Effect |
|---|---|
| `/to NAME TEXT` | says TEXT to that person of the cast |
| `/whisper TEXT` | whispers TEXT |
| `/wait 30m`, `2h`, `1d`, `next day` | lets game time pass |
| `/seed N`, `/profile NAME`, `/time HH:MM`, `/place WORD` (`any` clears) | the scene; rebuilds |
| `/cast SEL`, `/add SEL [at N]`, `/remove NAME` | the person spoken with, and others standing by (N tiles, 1 to 10); rebuilds |
| `/trait NAME=V ...` | temperament or character, 0 to 100, from birth; rebuilds |
| `/leader calm`, `neurotic`, `none`; `/switch NAME on`, `off` | the leader, an organic speech switch; rebuilds |
| `/mood NAME=V ...` | anxiety, irritability or suspicion, 0 to 100, from now on |
| `/hunger V` | hunger, 0 to 100, from now on |
| `/knows "TEXT" [from SEL]` | the visitor tells the person TEXT; with `from SEL` the resident SEL says it with the person standing by, who keeps it by overhearing (so `overhear` must be on). Kept or refused by the ordinary hearing |
| `/who`, `/people`, `/why`, `/memory`, `/focus`, `/status` | looks; changes nothing |
| `/undo`, `/reset` | drops the last line of the session, or all of them |
| `/save FILE`, `/load FILE` | writes the session, or replaces it with a file's lines |
| `/export FILE` | writes a scenario of the `dialogs` format |
| `/compare LINE` | plays the session again with LINE added and shows the replies that differ |
| `/help`, `/settings`, `/choices NAME` | lists for the screen |

`SEL` is a number (a person's id), a trade, or a first name. `/clear`, `/restart`, and `/quit` belong to the screen. Restart cancels the current engine and opens a fresh session with the original launch options. The transcript already printed in the terminal stays visible.

### 17.2 Protocol of `chat --serve`

UTF-8. The screen sends one line and reads events until `done`. One event is one line; its fields are separated by a tab, and no field holds a tab or a line break. On start the engine sends `hello`, the status and `done`.

| Event | Meaning |
|---|---|
| `hello` `1` | the protocol's version |
| `say` WHO TEXT | a villager's line (WHO is the first name); the player's own line is not echoed |
| `info` TEXT | a note: no reply, time passed, rebuilt, stored or refused |
| `err` TEXT | the line was refused |
| `why` KEY VALUE | of the last line said: `read`, `unknown`, `kept`, `reply`, `listening`, `focus` |
| `status` KEY VALUE | `seed`, `profile`, `clock`, `place`, `cast`, `listening`, `focus`; sent before every `done` |
| `cmd` NAME ARGS HELP | answer to `/help`; NAME starts with `/` |
| `opt` KEY VALUE CHOICES | answer to `/settings`: `/KEY NEWVALUE` changes it; CHOICES are separated by commas, empty for a typed value |
| `choice` VALUE LABEL | answer to `/choices NAME` (NAME without `/`); VALUE is the whole argument; one ending in `=` or a space is left for the user to finish |
| `done` | the end of the answer |

`chat --scene FILE --script FILE` runs without a screen: the scene's lines are applied, then the script's, printed as `> line`, `Name: text`, `  (info)`, `  key: value` and `error: text`; the exit code is 1 when a line was refused.

### 17.3 Limits of the first version

Talk among three is mostly pairwise: bystanders overhear and sometimes answer, and a real group discussion needs work in `town`. The screen has one input line. The panel under the input keeps a fixed height.

### 17.4 Running it

`pwsh scripts/talk.ps1` builds both programs into `D:\Temp\talk-run` and starts the screen (`-Scene FILE` for a scene, `-Fake` for the screen without the game). Without a screen: `uknown-headless chat --script FILE`. A scene file holds scene lines only; a saved talk (`/save`) is a script and can be run or loaded again.

Release sizes measured 2026-12-17: `uknown-talk.exe` 774 KB, `uknown-headless.exe` 3.2 MB. The game takes no new dependency.

### 17.5 Every talk in one file

[dialogs/all.txt](dialogs/all.txt) (2026-12-22) holds the talks of every suite of `docs/dialogs` and the probe lines of 2026-12-21, on the full profile, with the expectations they had. `python -B scripts/check-talk.py --suite all --jobs 12 --engine <uknown-headless.exe> --out <new-directory>` runs them; `--cases "basic-*"` runs a part. The head of the file says how a talk is written. `replies.txt` in the output directory is the one to read. A line with no expectation is only checked for silence and for an answer that asks back, and the summary counts such lines. The held-out sets stay outside the repository and are not in the file.

## 18. A villager's memory of a talk, and natural speech (research, 2026-12-17)

Asked by the owner after the first talks in `talk` ("Did I ask you today about apples?" answered "Ask the farmer.";
"Where are you from?" answered "Sorry, what do you mean?"): why the talk feels unnatural, whether a brain with
short-term and long-term memory would help, and whether the dictionaries, concepts or inflection are not organic
enough. Three studies: about 270 player lines typed through `chat --script` and read with `/why` (seed 1, full
profile; keeper, smith, farmer, host); a reading of the owner's earlier town-simulation prototype, whose villagers
have a slot memory with strength, attention at encoding, recall with a prior and a confidence, a working memory of
intentions and sleep consolidation, all with registered predictions and results; and the code of `town` and `know`
against the literature of dialogue (named in 18.9).

### 18.1 What was measured

| Outcome of a player's line (252 lines) | Share | Example |
|---|---|---|
| read at confidence 0 | 12% | "Where are you from?", "What's the weather like?" |
| a repair reply ("Sorry, what do you mean?", "I lost you there.") | 23% | "Do you have any children?" (read, still repaired) |
| "Which one?" for a dummy "it" or a missing referent | 6% | "It's not your fault.", "It is cold today." |
| "I see." with the content dropped | 7% | "I come from a small village.", "I don't know what to buy." |
| "Ask the X." with an empty topic | 4% | "Do you sell fish?", "Why?", "Did I ask you about apples?" |
| silence | 3% | "No problem.", "Never mind.", "I'm a carpenter." |

Of the lines read at confidence 0, 29 of 31 contain no unknown word: the sentence shape is missing, not the word.
"Sorry, what do you mean?" is 16% of all replies of a plain talk. Across four people and twelve everyday questions
the same message has one or two wordings; the same person asked again says the same words, with "As I said," in
front. Number is lost: "Where can I buy apples?" is answered "I believe Jola Marler sells an apple at Market
Square." Further faults: "I would like two loaves please." is read as a liking ("I am very glad."); a lowercase
name ("hello wina") is an unknown word; "As I said, My name is ..." keeps the capital; the composer never
contracts ("I do not", "it is").

Inflection is not the cause: plural rules, irregular forms, mass nouns, tense, aspect, comparatives and
possessives are complete in `morph.rs`, `irregular.rs`, `noungroup.rs` and `verbgroup.rs`. What is not organic
is elsewhere, in this order:

1. **The talk has no memory of itself.** See 18.2.
2. **The reader is a closed grammar.** A line whose shape no construction knows falls to one stock line.
3. **The reply is chosen from a menu keyed by the act and one or two roles.** What was understood is then often
   not used ("I see.", "Ask the farmer.").
4. **MCL has no plural without a count** (`Ent::Desc.count`, `mcl/mod.rs:224`; `adapt.rs:693-704` makes it "a").
5. **Wording hardly varies and the register is formal.** Five openers, ten synonym pairs, no contractions, no
   fragments ("Two coins."), no echo of the player's own word.

The dictionary of concepts (`mcl/dict.rs`, 327 concepts with relations) is right in kind but reaches only one
consumer (`answers/combine.rs`); the reader and the composer do not read it. Missing everyday concepts: origin
("from"), son, daughter, wife, husband, mother, father, love, hate, opinion, sun, wind, snow, fault, now, later,
and the talk acts Forget, Repeat, Mean and Understand. `Ask`, `Tell` and `Talk` take no topic as a thing, so "ask
you about apples" loses the apples (the gap decision 55 closed for `Know`).

### 18.2 Where a talk is kept today

| Store | Holds | Missing |
|---|---|---|
| `know::Context` (`know/src/context.rs:97`) | 8 referents, 4 open questions as MCL (`qud_messages`) | an answered question is removed (`context.rs:412`) and nothing keeps it |
| `Conv` (`town/src/speech.rs:349`) | topics, open prices, `last_said`: the one last line of the resident | the earlier lines, the player's lines |
| `PlayerFacts` | what the player says of himself | everything else he said |
| `episodes.rs` | per pair, 6 talks: topics, questions, promises, how it ended | questions as a hash of the words (`ask_key`, `episodes.rs:147`): equal words only, nothing to say back |
| `listening.rs` | a listening level per turn | stores nothing; every line that is not an assertion is refused |

In the terms of Ginzburg's dialogue gameboard the talk has the questions under discussion (QUD) and the latest
move, but not the list of moves and not the facts settled in the talk. So "What did I ask you?", "Did I ask you
about apples?", "What did you say before?", "Why?" (after "I should get back to work.") and "The second one."
have nothing to be answered from. `answers/talk.rs` answers the talk about the talk only from `last_said`, a memory
of one line.

### 18.3 The model: three memories of a villager

The principle of section 16 holds: memory keeps meaning (MCL), words stay in the language.

**Working memory of the talk (new, `town`).** A ring of the last 8 moves of the talk, both sides, each:
speaker, addressee, act (also questions, requests, greetings), the message (MCL, canonical), the answer given
(the message, or refused / put back / not understood), the turn and the game time, and the clarity: the
listener's listening level at that turn. A question that is answered moves from the QUD into the ring with its
answer instead of being lost. Bounded, hashed only while its switch is on, read by the reader as the source of
referents ("the second one", "that") and by the answers. It replaces `last_said` (the newest move of the
resident) and the hashed questions of the draft episode.

**Long-term memory (exists; changed).** At the end of a talk the moves that matter pass into the episode as
meaning: questions with their topic and act, answers, promises, what the player said of himself. Statements the
player made become held claims by the existing hearing (`know::Held`), so "I like apples." is kept as Like(player,
Apple), with the apples. The hard fades of episodes (topics at 3 days, questions at 7, the episode at 30) give way
to a strength that decays with age (18.4), so an old talk is recalled less surely and with a coarser time instead
of vanishing at once. When a pair's list is full, the oldest episode is folded into a per-pair summary before it is
dropped: counts per (topic, act), last day, how often answered. Only that summary may say "You always ask about
bread." (three or more times). Consolidation is made on eviction and never by replay at night: in the prototype,
sleep replay of strong traces and memories made stronger by arousal pushed out plain knowledge and failed its
registered test (small memories became hungrier: 12.6% to 14.5%), and summaries that waited for night were almost
never made.

**Intentions with a reason (new, small).** What a resident means to do and why, as a code: back to work (the
shop is open), going to eat (hungry), going home (late), a promise to keep. Today `Leaving` (`turns.rs`) is said and
forgotten; kept as an intention, "Why?" after "I should get back to work." is answered from it ("The shop is
open."), and "Where are you going?" too. An intention can be lost when the resident is interrupted ("I forget
why."), but the prototype found its agendas 8-11% full, so this rarely fires and is not worth building first.

**Recall with a prior and a confidence.** A question about the talk or a past talk is scored over the working
memory and the pair's episodes: each trace weighs strength x decay(age) x match, against a fixed prior weight that
stands for "nothing comes to mind". The share of the prior and the agreement of the traces give a confidence;
the confidence and the age choose the wording through the existing `Certainty` (`Sure`, `Think`, `Guess`,
`DontKnow`):

| Confidence | Wording (examples) |
|---|---|
| sure, under 30 minutes | "Yes, a moment ago. I don't have any." |
| sure, older | "Yes, earlier today." / "Yes, yesterday." |
| I think | "I think you asked me that the other day." |
| not sure | "Maybe. I'm not sure." |
| nothing found | "I don't remember that." |

The time is said as coarsely as the memory is clear. A villager never claims a talk that did not happen: the
recall reads only what was stored, so a miss is possible and a false memory is not (except by the existing
wear of retold news).

### 18.4 The numbers, in integers

From the prototype, translated to the core's rules (no floats, no wall clock, chance only through `kernel::draw`).
Strength in Q8 (256 = 1), capped at 5 (1280).

- Decay `e^(-t / 3 days)` as a table per hour: hours 0, 1, 2, 3, 6, 12, 24, 48, 72, 144, 216 give 256, 252, 249,
  246, 236, 217, 183, 131, 94, 35, 13; linear between rows. Computed from the age, never by a pass over time.
- Encoding: gain `256 * (40 + 60 * clarity / 100) / 100`, clarity = the listening level of the turn.
- Match weight `e^(2 - z^2/2)` by a distance in quarter steps (0 = same message, 4 = same topic, other act, 8 =
  a neighbour concept): 1892, 1833, 1669, 1428, 1147, 866, 614, 409, 256, 150, 83, 43, 21. The prior weighs 256.
- `total = 256 + sum w`; prior share `p = 256 * 100 / total`; agreement `a = 100 - 2 * sd` of the traces' values;
  confidence `(100 - p) * a / 100 * (50 + clarity / 2) / 100`. Bands: 60 and over sure, 30 to 59 I think, 10 to
  29 not sure, under 10 nothing found.
- Worked: asked 2 hours ago, clear: w = 1840, p = 12, confidence 88, "Yes, earlier today." Asked 3 days ago while
  half listening (40): strength 164, decay 94, w = 443, p = 36, confidence 44, "I think so, a few days ago."

The bands are set on the dialogue lab (18.7), not taken on trust: in the prototype the confidence was shown to
cut failed shop trips by 29.5% but was never checked for calibration.

### 18.5 Natural speech that the memory makes possible

- **Alignment.** Partners in a talk reuse each other's words and forms (Brennan and Clark; Pickering and Garrod).
  The answer takes the player's number and word from the working memory: "apples" is answered with "apples",
  "tavern" with "tavern" for the rest of the talk. Memory still keeps the concept; this is wording only.
- **Fragments.** With the question in the QUD an answer may be a fragment: "How much is the bread?" "Two coins."
  A second question on the same topic is answered shorter ("And milk?" "None, sorry.").
- **Saying it was said.** A repeated question is known as repeated by meaning, not by words, and is met in more
  than one way ("I told you, I don't have any." / "Still no apples, I'm afraid.").
- **Back-channels and reactions by content.** "I see." only when something was kept; an origin is met with a
  question back ("Is it far?"), a bad feeling with sympathy, an unread friendly line with a short "Oh?" / "Hm."
  rather than a repair.
- **Hedges by source.** "I saw it", "Dara told me", "I heard", "someone said" from `Held.teller`, `via` and `hops`;
  the teller is forgotten sooner than the news.
- **Register.** Contractions in the plain and warm registers ("I'm", "don't", "it's"); "very welcome" and "many
  thanks" only in the polite one.
- **Variation over days.** The same person may word the same message differently on another day (the day in the
  draw), never within one day, so determinism and the "As I said" logic hold.

### 18.6 Language coverage needed beside the memory

- The reader: questions about the talk ("Did I ask you about X?", "What did I ask you?", "What did you say
  before?", "Did I tell you ...?"); a topic as a thing for `Ask`, `Tell` and `Talk`; "Where are you from?" /
  "Where do you come from?"; a dummy "it" with weather and with "fault" or "a deal"; "I'd like X" as a want;
  names matched without case; "Hi Wina, how are you?" as two acts.
- MCL: a plural without a count on `Desc` (a flag; old messages read as singular), so "apples" survives a
  round trip.
- The dictionary: the missing concepts of 18.1, each with its legend row, its relations and its words; the
  reader asks the dictionary for the class of a known word before it gives up.

### 18.7 Measures, before the code

A suite `docs/dialogs/talk-memory.txt` of about 40 talks: the same question again (same words, other words, an
hour later, the next day, a week later), questions about the talk, "the second one" after a list, "Why?" after a
leave-taking, number ("apples"), small talk ("Where are you from?", "It's cold today."). Measured on the switch
off and on:

| Measure | Now | Target |
|---|---|---|
| questions about the talk answered from memory and true | 0 of the suite | at least 80% |
| "sure" recalls true against the lab's own log | none made | at least 95%; "I think" 60 to 85% |
| claims of a talk that did not happen | 0 | 0 |
| repair replies in the small-talk set | 23% | under 10% |
| share of the most common stock line | 16% | under 6% |
| plural asked, plural said | 0 of 6 | all |
| distinct wordings of the twelve questions over four people | 1 to 2 | at least 3 |
| do no harm: dialogue suites `basic`, `answers`, `organic-*` cracked | baseline | not more |

### 18.9 What is not taken from the prototype, and sources

Not taken: the chemical sampling of recall (the exact average behaved the same and was four times faster);
learning by reward, imagination and outcome traces (their registered predictions failed: what is learned is small
next to the drives, and the traces took a third of small memories); replay by arousal or by gain; category
memories and prejudice (they cost slots and failed their tests); a second personality model. Its method is taken:
predictions with a "fails if" number before the run, a "do no harm" row, ten seeds, one switch at a time.

Sources: J. Ginzburg, *The Interactive Stance* (2012), the dialogue gameboard (FACTS, QUD, moves); S. Brennan and
H. Clark (1996), lexical entrainment; M. Pickering and S. Garrod (2004), interactive alignment; J. S. Park et al.,
*Generative Agents* (2023), recall by recency, importance and relevance; J. R. Anderson, ACT-R base-level
activation (decay 0.5); J. Ryan et al., *Toward Characters Who Observe, Tell, Misremember, and Lie* (AIIDE 2015).

## 19. Memory of events: one format, from the world (2026-12-17)

Decided by the owner after the research of section 18 (FOUNDATION 58). Memory of a villager is personal (what they
noticed, how vividly, how long), its events come from what the world does, and every kind of memory is written in
one format. For now it may be large: the core holds it in RAM and the programs write it to a file per person per
session.

### 19.1 The record

| Field | Meaning |
|---|---|
| `kind` | `sight`, `talk`, `move`, `trade`, `deed`, `state`, `summary` |
| `fp` | the fingerprint of the kind (19.2), 16 hex digits |
| `day`, `first`, `last` | the game day; the first and last minute of the day it happened (`HH:MM`) |
| `n` | how many times it happened within the record |
| `str`, `clar` | strength 0..255 (decays with age, 18.4) and clarity 0..100 (attention when it was laid down) |
| `ev` | how it is known: `did` (done by me), `got` (done to me), `saw`, `heard`, `told` |
| `from` | the teller's id for `told`, else `-` |
| `msg` | the meaning: an MCL message (`mcl1 ...`) with the world's ids |

One line per record: `UK-MEM-1|kind|fp|day|first|last|n|str|clar|ev|from|mcl1 ...`. The message comes last and
may itself hold ` | `; a reader splits the first eleven fields only. A file of one person in one session is a
header line `UK-MEMFILE-1|id|name|day` and its records in the order of their fingerprints.

### 19.2 Kinds and fingerprints

The fingerprint hashes the kind, the day and the key roles of the meaning (never words), so a repeat updates the
record instead of adding one.

| Kind | Verb | Key roles | A repeat updates |
|---|---|---|---|
| `sight` | `See` | the one seen, the place | `last`, `n` |
| `talk` | `Talk` | the other | `last`, `n`, topics (up to 4 concepts in the message) |
| `move` | `Ask`, `Tell`, `Say`, `Promise`, `Offer` | the speaker, the addressee, the canonical bytes of the topic | `last`, `n`, the answer |
| `trade` | `Sell`, `Buy`, `Give`, `Pay` | the other, the item and direction | `last`, `n`, quantity and coins summed |
| `deed` | a harmful or kind deed | verb, doer, one done to, thing | nothing; each its own record |
| `state` | `Have`, `Be` of a place | place, item | `last`, the value |
| `summary` | as the kind folded | person, kind, topic (no day) | `n`, `last` day |

### 19.3 From the world

A verb is held only if the world makes it: the `joins` column of `docs/mcl-legend.tsv` names its source (24 of 69
events had one on 2026-12-17). Sources wired first: a sale or gift through the ledger (`Deed::Sell`), a line of a
talk (`Chat::say_with` and the reply), a person in sight (`Chat::tick` with the stands: same place, within sight,
awake). The doer keeps `did`, the one done to `got`, those in sight `saw`.

### 19.4 Personal

A memory profile per person, from `Sheet` (`Senses`, `Wits`, `Nerve`), `Character` (`curiosity`, `gossip`,
`empathy`, `loyalty`, `suspicion`, `ambition`), `Temperament` (`sociability`, `neuroticism`) and trade: per kind,
how likely it is noticed, the gain of strength (vividness) and how slowly it decays. Every kind keeps a floor, so no
trait crowds out plain knowledge (the lesson of 18.9). A vivid record keeps its details longer and is told with them.

### 19.5 Order of work

T0 and the format first (this section's record, the kinds, the text round trip, a file per person in `chat`), with
the first three sources; the reader's eight gaps of section 18 in parallel (lane L); then recall with confidence and
its wording, the working memory of the talk, intentions with a reason.

### 19.6 Number

A plural with no number is the legend's quality `Plural` (row 328, `docs/mcl-legend.tsv`) on a `Desc`: `D Apple q:Plural`, and "apples" survives the bytes and the `mcl1` text with no change to either format (a message with no plural keeps every byte it had; the mark costs one quality). The reader marks a bare plural count noun, or one after "some" or "any", of a thing, an animal, a person or a place with no number and no holder; the composer says it as a bare plural ("apples"), or "some apples" under a request; `combine.rs` answers a plural question with the plural. "Here" is `Ent::Place(id)` in the place role when the context has `here`, and "there" is the place last mentioned in the talk (`cx.mentions`); the composer words any such place as "there", so a line read with "here" is checked against its wording with "there". A frequency is the time role holding `D Often` or `D Daily` ("often", "every day", "daily", rows 329 and 330): "Do I come here often?" is `AskIf` of `Come` with `time:D Often`, and "How often do I come here?" is `AskWh` of `Come` with `time:asked` and `a:hab`, the habit aspect that marks the time asked as a rate.

**Round 3 of the reader (2026-12-17).** `Pay` takes its amount as optional (`agent recipient [amount purpose]`), so "Did I pay you?" holds no invented amount. `Hear` may hold an entity topic ("Did you hear about the boar?") and `Say` an asked topic ("What did you say?"); `Know` reads "Do you know who I am?" with the person as topic. "anyone", "someone" and their kin are `D Person`; "anything" in a sale is `unknown`. "Market Square" and other place names are read as places, and the composer says "here" for the place of `cx.here`.

## 20. A language as a graph: dictionaries, valency and constructions as data (design, 2026-12-17)

Asked by the owner: imagine every word as a node of a graph of dictionaries ("Where" is a question, it expects "is", "is" expects a thing or a person, "the house" fills it), and a construction as the order and shape of the whole graph; there are many constructions, they can be metadata of a language plugin, and a language itself can be defined that way. This section writes that out against what exists, and plans the work. It refines section 8 (a language as a module) and fills the rows of section 2 marked missing: constructions as data, both directions from one description, a language as a plugin.

### 20.1 What exists, and why it does not yet add up

Most of the pieces are built, each in its own Rust table:

| Piece | Where | What it is in the graph |
|---|---|---|
| Word forms | `morph.rs`, `irregular.rs` | form to lemma and features (the first dictionary) |
| Lexicon | `entry.rs`, `lexicon.rs`, `general.rs` (about 3,000 lemmas) | lemma to category, concept, mass, register, level (the second) |
| Concepts | `docs/mcl-legend.tsv` (333 rows) | concept to class and signature of roles (the third, language-free) |
| Valency | `frames.rs` (298 verbs, patterns of complements to roles) | what a verb expects after it |
| Groups | `verbgroup.rs`, `noungroup.rs`, read back by `chunk.rs` | the verb group and the noun group, composed and read from one table |
| Clauses | `segment.rs` | how a clause hangs on another |
| Constructions | `languages/en/catalogue/` (281 rows with level and example), `constructions/simple.rs` (`SHAPES`), `joined.rs` | the shapes of sentences, but as a list and as Rust, not as rules a reader runs |
| Formulas | `formula.rs` | fixed phrases with what they do |
| Whole-line readers | `analyze.rs` (the old descent), `frame.rs`, `recall.rs` | the shapes of particular sentences, written as code |

The reader therefore has three paths, and each new form of a sentence costs code in one of them (packets L1 to L3 added a form at a time). The constructions that the composer uses and the shapes the reader matches are separate descriptions of the same thing.

### 20.2 The model

A language is a graph with two axes.

**Down: the dictionaries of one word.** Every word passes through layers, each a dictionary that maps one node to the next:

```
form        "is"            "houses"           "where"
  │ forms
lemma       be +3sg+pres    house +pl          where
  │ lexicon
category    COPULA          N (count)          WH
  │ lexicon
concept     Be              Home (class place) asks the role place
  │ legend
roles       theme, quality|place, [time]
```

Synonyms (16.7) are more edges at the lexicon layer: many lemmas to one concept, weighted per person.

**Across: what each word gives and expects.** A node offers something to the line and opens slots that later (or earlier) words fill. A slot has a direction, a type (category and, for a noun group, the legend class: thing, person, place, animal), features that must agree (number, person, tense, case where a language has one), and whether it is needed.

```
Where   gives: AskWh, role place = asked          expects → AUX | COPULA
is      gives: Be, present, 3sg                   expects → NP subject (agree 3sg), class thing|person|place
the     gives: given                              expects → N
house   gives: Desc Home, singular                fills    ← the slot of "is"; expects → "?" | PP | time
?       closes the line: AskWh Be theme:D Home given place:asked
```

The verbs' slots come from `frames.rs` and the legend's signatures; only function words (question words, auxiliaries, modals, determiners, prepositions, conjunctions, pronouns) need their own rows, a few hundred at most.

**A construction is the shape of a whole graph.** It names a pattern of slots in order (or, for a language with free order, a set of slots marked by case), the features that must agree, and the message it means. Constructions are built of constructions: the noun group is one, the verb group another, a clause takes them as slots.

```
construction  wh-copula-question            level A1   example "Where is the inn?"
  shape   WH(role=R)  COPULA(tense=T, agree=S)  NP:S  "?"
  means   AskWh  Be  theme:S  R:asked  tense:T

construction  wh-do-question                level A1   example "Where did you see me?"
  shape   WH(role=R)  DO(tense=T)  NP:S  V(base, lemma=L)  COMPS(L)  "?"
  means   AskWh  L  agent:S  COMPS  R:asked  tense:T

construction  yes-no-do-question            level A1   example "Do you have bread?"
  shape   DO(tense=T)  NP:S  V(base, lemma=L)  COMPS(L)  "?"
  means   AskIf  L  agent:S  COMPS  tense:T

construction  noun-group                    level A1   example "the two old loaves"
  shape   DET?  NUM?  ADJ*  N  PP?
  means   Desc  concept:N  count:NUM  qualities:ADJ  given:DET.given
```

`COMPS(L)` means "the complements of the verb L by one of its valency patterns": the construction does not list them, the lexicon does. That is how a few dozen constructions cover thousands of sentences: the shape of the clause and the valency of the verb are separate axes.

**One description, both directions.**
- *Reading* walks the graph left to right as a chart parser (Earley's algorithm): every word adds the nodes its forms can be, every node completes the slots it fits and predicts the slots it opens. A construction completed over the whole line gives its message. All in integers and ordered tables: the chart is a vector indexed by position, the candidates are sorted, scores are sums of small integer terms (the shape of 16.3's resolver).
- *Writing* walks it the other way: the message's act and roles choose the constructions that mean it (several, for variety and register), the slots are filled from the roles, the lexicon gives the lemma, the forms give the word. This is what `constructions/simple.rs` does now in Rust; it becomes the same rows the reader runs.
- The round trip, which tests check today for single lines, becomes a property of every construction: its example is read to its message and the message is said back as the example.

### 20.2a Expect lists: the grammar written as for a programming language

Said more plainly by the owner: every next token expects something, as in the syntax of a programming language. The constructions above are productions of a grammar, and the parser keeps, after every token, the list of what may come next. A line that ends early, or a token not on the list, gives the error a compiler gives ("expected a noun after 'the'"), and the villager says it as a question.

**Tokens by class.** The lexicon and the function words give each word its classes: `WH` (where, what, who, when, why, how), `COP` (is, are, was, were), `DO` (do, does, did), `MOD` (can, could, will, would, should, must, may), `HAVE` (have, has, had), `PRON`, `NAME`, `DET`, `NUM`, `ADJ`, `N`, `V`, `PREP`, `ADV`, `TIME`, `NOT`, `CONJ`, `END` (". ? !"). A word may have several classes ("can": `MOD` or `N`; "saw": `V` or `N`; "that": `DET` or `CONJ`); the parser follows each until one fails.

**Productions, in the file's syntax** (a few of the A1 rows; `[...]` optional, `*` repeated, `|` a choice, `:X` binds what the slot means):
```
Line     := Question | Statement | Command | Formula
Question := WH:R  COP:T  NP:S  Adjunct*  "?"                       -> AskWh Be theme:S R:asked t:T
          | WH:R  DO:T   NP:S  V:L  Comps(L)  Adjunct*  "?"        -> AskWh L agent:S Comps R:asked t:T
          | WH:R  MOD:M  NP:S  V:L  Comps(L)  Adjunct*  "?"        -> AskWh L agent:S Comps R:asked m:M
          | DO:T  NP:S   V:L  Comps(L)  Adjunct*  "?"              -> AskIf L agent:S Comps t:T
          | COP:T NP:S   (ADJ:Q | PP:P)  Adjunct*  "?"            -> AskIf Be theme:S (quality:Q | place:P) t:T
          | HAVE:T NP:S  V(participle):L  Comps(L)  Adjunct*  "?"  -> AskIf L agent:S Comps t:T a:done
NP       := PRON | NAME | DET? NUM? ADJ* N PP?
PP       := PREP NP
Adjunct  := TIME | PP | ADV
Comps(L) := the patterns of L in valency.tsv
```

**The expect lists follow from the productions** (the FIRST and FOLLOW sets of a compiler's parser), so they are never written by hand:
```
after  Where             expect  COP | DO | MOD | HAVE
after  Where is          expect  NP: PRON | NAME | DET | NUM | ADJ | N
after  Where is the      expect  ADJ | N
after  Where is the house  expect  "?" | PP | TIME
after  Where did         expect  NP
after  Where did you     expect  V (base form)
after  Where did you see   expect  what see expects: NP | "?" | Adjunct
```

**What an unmet expectation says.** The open slot names the repair: an `NP` missing after `COP` is "Where is what?", an object missing after "see" is "See whom?", a verb missing after "did you" is "Did I what?". An unknown word where the list has only `N` is a thing the hearer does not know ("I don't know what a zorb is."). A token in the wrong form for its slot (agreement, a regular past of an irregular verb) is taken with a penalty, as a slip.

**A construction is a template of such sequences.** It names a sequence of slots once, with parameters, and is used wherever that shape recurs, as a generic type or a macro is in code. One template stands for a family of productions:
```
template  aux-question<A, ASKED>                 # A: the auxiliary class; ASKED: a wh word or none
  seq     ASKED?  A:x  NP:S  V(form of A):L  Comps(L)  Adjunct*  "?"
  agree   A ~ S                                  # "does he", "do they"
  means   (ASKED ? AskWh : AskIf)  L  agent:S  Comps  ASKED.role:asked  x
  level   A1
  example "Where did you see me?"  "Do you have bread?"  "Can I buy apples?"

construction  do-question     = aux-question<DO,   none>     # Do you have bread?
construction  wh-do-question  = aux-question<DO,   WH>       # Where did you see me?
construction  can-question    = aux-question<MOD,  none>     # Can I buy apples?
construction  perfect-question = aux-question<HAVE, none>    # Have you seen me before?  (V as participle)
```
The template carries its metadata beside the sequence: the message it means, agreement, the level a learner meets it at, the register, its examples (each a test both ways), and for writing the order its adjuncts take. The 281 rows of the catalogue (`languages/en/catalogue/`) become a few dozen templates and their instances; a new form of a sentence is usually a new instance or one more optional slot, never code.

**Why a list per state and not one parse.** English is ambiguous where a programming language is not: a token has several classes, and a line can be several productions at once ("Can you see the well?" is a question about ability or a polite request). The parser therefore keeps every state whose list the token fits (a chart, as in 20.2), and the readings that reach `END` are ranked by integer scores. In a line with one reading, this is exactly a predictive parser with its expect lists.

### 20.3 What the graph gives that the present readers do not

- **A line cut short says what is missing.** The chart after "Where is" holds a predicted slot "NP, thing or person": the villager asks "Where is what?" instead of "Sorry, what do you mean?". After "Did you see" it asks "See whom?". The repair is read off the open slot, not written per sentence.
- **An unknown word gets a type from its slot.** "Where is the zorb?": after "the" the slot is a noun, the line completes with an unknown thing, and the answer is "I don't know what a zorb is." rather than an unread line. The word can be learned as a thing in the person's own lexicon.
- **Slips do not block meaning.** "Where is the apples?" breaks agreement; the construction completes with a penalty, and the reader keeps the meaning (8.2 notes the reader does not yet tolerate slips).
- **New forms are edges, not code.** "Have you seen me around?" is the `perfect-question` construction with the adverb "around" as an adjunct row; "What did we talk about?" is `wh-do-question` with a stranded preposition, a feature of the construction, written once.
- **Fragments read against the talk.** "And yesterday?" or "Where?" is a construction `fragment` whose message is the last question of the talk with one role replaced or asked (the working memory of 18.3).
- **Prediction for the chat lab.** After "Where is the" the screen can list the nouns that fit the slot.
- **A person's language is a view of the graph.** The profile of 8.2 filters the graph: the lemmas a person knows, the constructions up to their level, their synonyms' weights. A newcomer at A2 has fewer nodes and fewer constructions, and both reading and speaking narrow together.

### 20.4 The plugin: a language as files of data

A language is a folder of text files, one table each, in the style of the legend (rows of tab-separated fields, comments with `#`). English first:

```
languages/en/
  forms.tsv          paradigms and rules: plural, third person, past, participle, -ing, comparison; irregular forms
  lexicon.tsv        lemma, category, concept, mass, person, register, level (entry.rs, lexicon.rs, general.rs)
  valency.tsv        verb, class, pattern of complements, roles, example (frames.rs)
  function.tsv       function words: category, what they give, what they expect (WH, AUX, DO, MODAL, DET, PREP, CONJ, PRON)
  constructions.txt  shape, agreement, meaning, level, register, example (the catalogue made runnable)
  formulas.tsv       fixed phrases and what they do (formula.rs)
  leads.tsv          the town's set wordings ("As I said, ...", "Yes, this morning.") with their slots (lead.rs)
  spelling.tsv       contractions, capitals, punctuation
```

**How it reaches the game.** A core crate reads no files (FOUNDATION rule). The files are compiled in with `include_str!` and parsed once when the engine is made; a parse error is a test failure, never a run-time one. So a language is data in the repository and still part of the binary, with no external crate. A modder's language is a new folder and one line that names it.

**Checked on load, by tests.** Every concept a row names is in the legend; every construction's meaning is a valid message by the legend's signatures; every example reads to its meaning and is said back as itself; no two constructions with the same shape mean different messages without a level or register between them.

**What stays in the engine.** The chart reader, the unification of features, the composer's walk, the scoring, the round trip, MCL. Nothing English: `Det`, the pronouns, the prepositions move into the data (section 2 notes they are English types in the trait today).

**The test of independence.** A tiny second language early (question e of section 12): about 50 words and 10 constructions of Polish, with case instead of order (`order free` and `NP(case=nom)` in a shape), reading and saying the same messages as the English rows. If it needs engine code beyond what the format allows, the format is wrong. The owner's lexFlex has Polish paradigm tables (16.3); they would be read as data, never run.

### 20.5 Order of work (packets, proposed)

Each step is measured on the same sets: the corpus bench (`lingua-bench --check`, 83 lines read now), the B2/C1 corpus of `b2c1.rs`, the 40-line battery of 19 (one scene a line), the dialogue suites (`talk-memory`, `basic`, `answers`, `gaps`), and the reading pins. A step that lowers a count is not merged.

| Packet | Work | Done when |
|---|---|---|
| G0 | The format and its loader: write the present tables out as `languages/en/*.tsv` (generated once from the Rust constants), parse them at start, and use them in place of the constants | every lingua test and pin unchanged; the Rust tables deleted |
| G1 | `function.tsv` and the first 20 constructions (A1 questions: wh with copula, wh with do, yes-no with do, with be, with can; statements; commands); the chart reader beside the present readers, behind a switch, taking a line only where it completes | the bench and the battery read at least as many lines; no reading pin worse |
| G2 | The repair from the open slot ("Where is what?") and the unknown word by slot ("I don't know what a zorb is."); slips with a penalty | the 23% repair rate of 18.1 falls on the dialogue suites |
| G3 | The composer from the same constructions: `constructions/simple.rs` and `joined.rs` become rows | every composer test and the said-corpus pin unchanged |
| G4 | The rest of the catalogue (`languages/en/catalogue/`): A2 and B1 (clauses, conditionals, passives), then B2 and C1, each row with its example as a test | each row marked read and written by its test, not by hand |
| G5 | Fragments and ellipsis against the working memory of the talk | "And yesterday?" and "Where?" answered in a talk-memory scenario |
| G6 | The tiny Polish module | its 10 constructions read and say the messages of their English rows |
| G7 | The old readers removed: `analyze.rs`, the whole-line shapes of `frame.rs` and `recall.rs` | every count at least as before |

G0 and G1 can run beside the memory work (sections 18 and 19); G3 waits for G1's measure.

### 20.5a The metadata first, compiled when the engine is made; then correctness, then intention (owner, 2026-12-17)

**First the metadata of every construction.** Before any new reader, one file holds every construction the game reads or says, each with its examples: the 281 rows of the catalogue (`languages/en/catalogue/`), the shapes of `constructions/simple.rs` and `joined.rs`, the patterns of `frames.rs`, the paraphrase patterns of `data/intents.txt`, and the whole-line shapes now coded in `recall.rs`, `frame.rs` and `analyze.rs`. While the old readers still run, the file is checked by tests only: every example must read, by the present reader, to the meaning the row gives. That makes the inventory honest before it is used, and the list of examples the present reader fails is the work of G1.

**At run time the file is compiled, not interpreted.** The text is in the binary (`include_str!`, as `data/intents.txt` already is) and is turned once, when the engine is made, into tables: the token classes of every word, the productions as arrays, the expect list of every parser state (FIRST and FOLLOW), and two indexes, by the first token class for reading and by act and event for writing. A line then costs a tokenizer, a lookup of classes and a chart over at most twenty tokens. A few hundred rows compile in milliseconds; if that ever matters, a build script can write the same tables as Rust constants. The chat lab, which is a tool and may read files, can rebuild the engine from the folder on disk (`/lang reload`), so a construction is tried in a talk without a build; the core only ever receives text.

**Then correctness, which the parser gives.** Each line ends in one of three states: correct (a production completed with all its agreement), a slip (completed with a penalty: agreement, a regular past of an irregular verb, a dropped article; a pedantic villager may correct it, by character), or broken (an open slot at the end: the repair question of 20.2a).

**Then intention, a layer of its own above the literal message.** The construction gives what was said: "Can you give me bread?" is a question about ability. What is meant is a second step, also data: rules over the literal message and the context (who speaks to whom, the addressee's trade and stock, the talk's focus and open questions) to the intended act:
```
intent  AskIf Can(agent:addressee, Give theme:X recipient:speaker)          => Request Give theme:X        # "Can you give me bread?"
intent  AskIf Have(agent:addressee, theme:X) when addressee sells X         => Request Buy theme:X         # "Do you have bread?" to the baker
intent  Assert Want(agent:speaker, theme:X) when addressee sells X          => Request Buy theme:X         # "I'd like two loaves."
intent  AskIf Can(agent:addressee, Tell topic:Q)                            => Q                           # "Can you tell me where the well is?"
```
The villager answers the intention, and by character may answer the literal question instead ("Yes, I can." from a joker or a grudging one). The word-level paraphrases of `data/intents.txt` (softeners, respellings) move into constructions with a register; its intents become these rules over messages.

**Order.** G0 the format and the inventory of every construction with its examples, checked by the present reader; G1 the compiled tables and the chart reader beside the old ones; G2 correctness and repair; G2b the intention rules; G3 the composer from the same file; then G4 to G7 as above.

### 20.6 Risks

- **Parity before replacement.** The present readers carry many tuned cases; the chart reader runs beside them and takes a line only where it completes, until G7.
- **Ambiguity.** A chart holds every reading; the choice is by integer scores (a completed construction over a partial one, fewer penalties, the person's synonyms, the talk's focus), and a tie is reported as ambiguous, as the reader does now.
- **Speed.** Lines are short (under 20 words) and a chart is cubic in the length at worst; the bench measures it per line, and a limit on chart size refuses a line rather than slowing the town.
- **The format grows into a language of its own.** Shapes, agreement and meaning only; anything that needs a loop or a condition is a sign the construction should be split, or that the engine lacks one general feature.

### 20.7 The first build (2026-12-17, decision 61)

The first build covers G0 (the inventory), G1 (compiled tables and a chart reader beside the old readers), G2 (correctness and repair) and G2b (intention). The tables of forms, lexicon and valency stay Rust constants; writing them out as files is a later step (G0b).

**The engine is a crate of its own, `grammar`**, with no dependency and nothing of any language in it: a compiler of the description and an Earley chart with integer penalties. The description is text:

```
classes  WH COP ...                  the token classes
features base past ... 3s            at most 64, each a bit of a token's reading
open     N V ADJ                     the classes an unknown word may stand for
rule Np := PRON:h | DET:d? N:h       a sub-sequence; `?` optional, `*` repeated, `:x` a label, `"word"` a literal
template aux-question<AUX, VF>       a block with parameters
construction do-question = aux-question<DO, base>
  seq     ...                        the items
  means   ...                        see below
  level   A1
  penalty 0
  example Where did you see me?
```

**The files of English** are in `languages/en/`: `grammar.txt` (constructions), `classes.tsv` (the function words and their classes), `battery.txt` (the 40 lines of section 19), `examples.tsv` (the inventory: every example of the table of constructions, of the paraphrase patterns, of the battery and of the grammar, with the message the present reader gives; a pin) and `chart.tsv` (what the chart reader gives for the grammar's examples, against the inventory; a pin).

**What a construction means**, in v1:
- `clause tell`, `clause ask`, `clause order`: the message is built by the present clause builder (valency, roles, nodes) from the words of the slots. Unlike the frame reader, the chart does not ask the composer to say the line back; the shape is what the grammar accepts.
- `as <line with {label}>`: the line is read as that canonical line, which a reader already reads.
- `none`: the line is grammatical and carries no message of its own.

**The chart reader is the last reader.** It is asked only when no other reader gives a whole reading (no unknown word, nothing unsupported) of confidence 50 or more. Its readings have confidence 60. A thread switch turns it off.

**A verdict for every line:** correct; a slip (agreement, a regular past of an irregular verb), read all the same; broken (an open slot, an unknown word, an unexpected word); or unread.

**Two degrees of trouble.**
- *Certain*, and it may replace a reading that only looks whole ("Where is" is read today as a question of confidence 92): no construction completes, the parse stops at the end of the line after at least two words, one of them a verb or an operator, and the open slot is structural (subject, verb, predicate, a noun after a determiner, a group after a preposition); or a verb that is not said without an object ends the line without one.
- *Not certain*: a word the reader does not know either, when it is the only one and longer than two letters, an unexpected word, or such a verb with only the one it is for ("Give me"). An order with a preposition ("Go on") is whole, and only an article or "my" leaves a noun open ("Can I buy some?" is whole). It is asked about only where the reply would have been a bare "Sorry, what do you mean?". A role left unsaid by any other verb is how people talk ("Can I borrow an axe?", "I ate.") and is not asked about.

**The question names the open slot:** "Where is what?", "Did I what?", "The what?", "To where?", "Want what?"; "What is a zorb?" for an unknown noun.

**Intention** is a table of rules over the literal message, `crates/town/data/intentions.txt`: `from` a message pattern, `when sells` (the one spoken to would name a price for the thing), `to` the message meant, with `example` lines that are tests; `town/src/intention.rs` reads and applies it (`intent.rs` is the residents' own wills). The first rules make a wish or a question about stock, said to a seller, a request to buy.

**Who it applies to.** The repair question and the intention rules apply to the player's lines only; what residents say to one another, and the recorded hashes of a run without a player, do not change. Two switches of the organic mode, `grammar` and `intent`.

**In the chat lab:** `/parse TEXT` (classes, construction, verdict, message), `/expect TEXT` (the classes that may come next), `/lang DIR` (read `DIR/grammar.txt` from now on; the lab may read files, the game only its compiled text).

**Limits.** A line of more than 24 words is not given to the chart. Fragments ("And yesterday?"), conjunctions, subordinate clauses and the composer from the same file are not in this build.

**State (2026-12-17).** Built as above. Of the 56 example lines of the grammar the chart agrees with the other readers on most; `languages/en/chart.tsv` lists where it differs, adds or does not read, and `examples.tsv` what the readers without it give. In talk it is measured by `docs/dialogs/talk-grammar.txt`.

### 20.8 Reach: every wording of a thing the world can do (2026-12-17, decision 62)

**The measure.** `docs/dialogs/reach.txt` asks for each thing the talk can do in the world (buying, closing a sale, haggling, borrowing, bringing, a promise, a project, leaving, help, work, an escort, waiting, lodging, opening, more talk, a coin, where, who, the time, the one asked, news, stock, a name, the memory) in its canonical wording and in the wordings a player would use instead, one line a scene, on the full profile. A wording reaches when its answer or deed is the canonical one's. Before this section's work 81 of 126 wordings reached; each of the 24 things worked in its canonical wording.

**Where a gap is closed.** Four places, by what is wrong:

| What is wrong | Where it is put right | Why there |
|---|---|---|
| Other words for the same line, whatever the world holds ("Go away." is "Leave me.") | `crates/lingua/data/intents.txt`, a class marked `always` when the line has a reading of its own that is wrong or that nothing answers | the paraphrase table reads a wording as a line the reader already reads, and each example is a test |
| A meaning that depends on the world ("I need a hammer." said to one who owns one and does not sell it asks to borrow it) | `crates/town/data/intentions.txt` | a rule over the literal message with a condition |
| The shape of a sentence ("How many lamps do you have?") | `languages/en/grammar.txt` | constructions are data |
| The answer or the deed | `crates/town/src/reply.rs` and `answers/` | the decision is made there |

**The rule format, extended.** `when` takes one or more conditions that must all hold: `sells` (the one spoken to would name a price for the thing), `lends` (the one spoken to owns a thing of that kind), each of them with `!` before it when it must not hold. `from` may name several modalities (`can may`), any of which the line may have; none named means the line has none. Rules: a wish or a need for a thing the one spoken to sells is a request to buy it; a need for a thing they own and do not sell, or a request to have it, is a request to borrow it.

**"Do you have bread?"** from the player is answered as asked, and by one who sells the thing with the price as well: "I have eight loaves. The bread costs 2 coins." The price is the main part of the turn, so it is the open offer that "I'll take it." or "I'll take two." closes. The rule that read the question as a request to buy is gone: it hid the count.

**Coins offered while a price is open** ("I'll give you one coin.") are an offer for the thing, weighed as "How about one coin?" is. With no open price or with an explicit time ("tomorrow") this is a promise.

**Stock limit.** When the requested purchase exceeds the lot, the seller refuses and gives its available count. The English composer reads the graph `Refuse Have` with the speaker as agent, an unnamed object and a bare numeric amount as "I only have eight." This construction excludes monetary amounts, named objects and explicit time or qualification. The refusal transfers no goods or money.

**A shape the chart vouches for.** A construction may say `means none`: the line is whole and its meaning is the one the older readers give ("I want to buy bread.", "What time is it?"). It keeps a good sentence from the verdict "broken"; it gives no reading of its own.

**State (2026-12-17).** Both waves are integrated. The chart gained fourteen constructions and twenty examples. Thirteen recognise a shape and one supplies a price question for a fragment like "One loaf, how much?" An independent whole reading still takes precedence. Sellers list their wares, give a price with available stock and interpret a counteroffer against the open price. A question about work can point to a person needing help. A reason for a path can name a destination. The read corpus has 85 readings in 120 lines, and the development corpus has 24 unknown or class-only tokens in 1,938. These figures measure reading. The dialogue suites also exercise what the listener does with the reading.

**Not in this section:** deeds for help, work, an escort, lodging, a coin given and a shop opened (they are answered with a reason and change nothing in the world; `docs/gameplay.md` first); the return of a thing borrowed ("I'll bring it back tomorrow."); which place a kind of place means ("the market").

### 20.9 Completing a construction across turns (G5, first part, 2026-12-17)

**Follow-up speech.** The one-turn invitation replaces the reminder and return timers for that grammar question. Other questions still use the ordinary timers. A seller who has just given both count and price records the stock remark for that item and listener in the same daily record as a volunteered count. An explicit time on a promise to give coins keeps it a promise even during a negotiation.

The player asks "What is your proffession?" and the listener asks about the unknown noun. "Profession?" supplies just that noun. "Where is the" followed by "inn" supplies a missing noun. "I want" followed by "bread" supplies the object a verb expects. These are instances of a correction or a completion of the previous construction.

The resident retains the original line and its single slot or unknown span only after asking the corresponding question. Keep it in the conversation, addressed to the player, with organic speech and grammar on. Consume it once, including on failure. Closing the conversation or changing subject discards it. A new complete utterance stands on its own. The player must supply the correction. A near spelling alone never authorises a transaction.

Lingua checks a short fragment against the expected position, replaces one word or supplies the missing part, and reads the resulting line in the listener's context. A one-word spelling repair needs a close spelling and a whole reading, including paraphrases known only to the ordinary reader. An incompatible or ambiguous fragment gets the ordinary reading of the new line. The transcript keeps the player's literal input. Only the chosen reading goes to intention, memory and the usual checks on deeds, once. General ellipsis after a complete answer remains a later part of G5.

### 20.10 Attention over the conversation (2026-12-17)

**Who heard what.** A scheduled remark is an intention. Only a clear delivery to the intended listener establishes shared information. The last stock count given for each speaker, listener and item today, whether in a direct answer or an extra remark, suppresses the same unsolicited count. A change of quantity makes the information new. Recheck a delayed count before saying it. A direct question still deserves an answer.

An audible reply settles the wait for speech even if its wording needs clarification. An answer planned in response does not itself prove understanding. For a directed telling or gossip, the listener must receive a complete reading before acquiring the fact or being marked as knowing it. The speaker can still remember speaking and have expectations about its effect.

**Which question remains open.** Use the analysis of the actual addressee or selected listener to settle question timers. Speaking to someone else leaves them alone. A later answer cancels a pending return. A closed conversation supplies no active references or questions. Episodes can still restore recent topics under their own rules.

**Relevance.** Before adding the new message to focus, check whether a concrete concept is already active or was part of a recent event the listener remembers with this speaker. An understood turn from the same speaker can also keep a topic salient across an interruption. Its bonus starts at six and decays to zero over ten game minutes, below the eight points available for active focus. Use the strongest cue, without accumulating rewards for repetitions. Mood, willingness, fatigue and the existing constraints on knowledge and action still apply.

**Repeated answers.** The episode's record of questions recognises a question asked again. Two different requests, or a statement followed by a question, can also draw exactly the same reply. With episodes enabled, compare the resident's last clearly delivered, single assertion or refusal to this player in this conversation. Check the message including time and quantity and the bare wording. A match can introduce the reply with "As I said" or "Like I said". A repair, a request to repeat, a recalled quotation or a changed answer gets no such introduction from this comparison. The line's meaning and any deed stay the same.

**The other half of a remembered exchange.** With event memory on, an understood question or request can leave one link in the current conversation from its memory fingerprint to the resident's answer as a message. Keep only the latest single assertion or refusal answering such a move. A gap in the input can leave the fact of a talk without establishing what was asked. When "What did I ask you?" retrieves that very record and the player hears the reply, "And what did you say?" can report the answer from its message. A different record, a change of topic or closing the conversation breaks that reference. Recalling a price never reopens an offer. This is a report of what the resident said, even when the answer is no longer true.

A request to repeat the last line ("I didn't hear you.") repeats the description of the remembered question. Only an explicit question about the resident's reply asks for the other half of the exchange.

**State (2026-12-17).** Implemented in `town` with the existing organic speech switches. Ordinary topical continuity adds at most eight points before fatigue and smoothing. Concrete items, materials, places, animals and trades in focus can contribute. A memory of a shared trade or deed with a matching topic contributes less as the event ages, down to zero within one game day. Episodes remember a delivered answer across variations in the player's request. The link to the answer of a recalled question lasts only in the open conversation. The examples in `docs/dialogs/talk-grammar.txt` use the full profile. General ellipsis, a price for lodging and a change to the pause after leaving are outside this work.

### 20.11 Selective listening (2026-12-17)

The listener weighs the new message against concerns that were present before it arrived. A reply can settle a request and still have mattered when it was heard. Only understood player turns participate. Keep the existing listening, focus and memory switches. Hearing range, refusal to listen, knowledge, trust, price and the checks on deeds retain their own rules.

Use the strongest relevant cue. Continuing a concrete topic or recalling an ordinary shared event is worth up to eight points as before. An outstanding request, a promised delivery or a loan awaiting return can be worth twelve for the same pair and item. Check for an actual delivery or return even before the deadline. The listener still has these concerns when episodic memory is off.

The same dictionary match identifies a pending request when hearing the turn and when recording its answer. A broad category can stand for one compatible request in the last ten minutes. Two compatible requests need a more specific answer. Recency alone cannot turn a report of bread stock into an answer about wood. For deliveries and loans require a specific item.

A listener can learn about stock from a clear answer directed to someone else. Only the intended recipient, or a participant in an open exchange, can count that answer against their request. A denial closes an unanswered request once. A price can follow today's positive stock answer or revise today's quote. Yesterday's answer stays in the past.

Several questions in one minute can have equal recall weights. For an unqualified “What did I ask you?”, the current exchange's question breaks that tie. A specific time or topic takes precedence. The cue cannot introduce an absent memory or increase its confidence. A promise to pay coins still counts as a spoken promise even though delivery tracking covers goods.

Match a visitor's delivery by giver, recipient and item concept. A visitor-to-resident ledger move retains the kind at handover (tag 10). Older moves (tag 9) still use the surviving lot. For inventory gifts and direct handling, mark the open promise on the successful transfer. A later meal or use of the item cannot undo the delivery. A category such as wheat accepts a compatible delivery of grain or flour. It does not single out either for a reminder. A promise with no trackable item cannot be judged broken by this mechanism. As before, a promise for an item checks that a handover occurred, without accounting for partial quantities.

On settlement of a promise or loan, the resident appraises the outcome with their temperament and their view of the speaker. A successful inventory gift uses the engine's gift appraisal at half intensity. Only a completed gift operation can leave that impression. With listening and memory on, keep the strongest emotional response as a short-lived cue for that person and item. A full-strength response contributes fourteen points, a weaker one between eight and fourteen. Keep the latest outcome per pair and item, at most eight per listener. The effect fades linearly to zero within a game day. This private impression cannot be retold as evidence and does not apply the social outcome a second time.

Hunger, the need for rest and concern for safety compete. Determine relevance from concepts in the message and their dictionary relations. The strongest relevant need can contribute up to eight points. The strongest unrelated need can divert up to eight points from the contextual increase, never below zero. This avoids charging for the same distraction twice on top of existing hunger, late-hour and anxiety penalties. Do this before fatigue, clamping and smoothing. All numbers are initial deterministic tuning choices.

**State (2026-12-18).** Implemented for organic player turns in `town`. Hunger scales from 40 to 100 and anxiety from 35 to 100. Rest uses the existing late hours, 21:00 through 04:59. Use the higher of the strongest matching need and the strongest contextual cue after diversion. Emotional reminders use the largest absolute channel change in the resident's appraisal. The listening score affects retention and engagement. A strong response to a broken promise does not imply increased trust. The request and delivery bookkeeping is shared with the rest of the town.

### 20.12 Interpreting a turn in context (2026-12-18)

**Observation.** The current reader can accept one analysis before the chart runs. In a release replay, “Did I ask about bread?” scored 92 with an unknown recipient and no past tense. The answer used the trade associated with bread. Repeating the question with “you” could then use the first memory check as evidence. Higher listening scores alone cannot restore the lost roles.

**Boundary.** Lingua supplies candidate graphs and identifies which words support each role. The town considers them against the listener's state just before this turn. A grammatical expectation describes what can complete a construction. A conversational expectation describes a possible next act, such as answering an open question, challenging an assertion, asking for a reason or changing the subject. Keep the two distinct. Attention determines which prior events and concerns are salient. Neither attention nor the expectation of an answer makes an unsupported claim true.

1. Start with the people in the exchange, the last delivered act, open questions, a pending clarification and relevant personal memories. Distinguish an ended conversation from a failed reading.
2. Keep a small set of possible readings when a role, time or reference is unresolved. Allow a new topic. Preserve explicit wording over any default. Record which roles came from the text and which came from the exchange.
3. Check what each interpretation requires before choosing it. For example, a question about an earlier utterance needs an event and participants. A match on the topic alone cannot turn it into a stock enquiry. If incompatible readings remain, ask for the missing distinction.
4. Give the same resolved meaning to reply planning, memory and the open-question tracker. Keep the existing separate checks for hearing, delivery, truth and action. The trace should show why a reading won, what remained open and which memory was used.

**First comparison.** Run the proposed choice alongside the current one without writing its results back. Compare the chosen graphs and subsequent memory in paired dialogues with and without a prior question, an explicit third party, a different topic, a different listener and a closed conversation. Check the existing dialogue suites as well. A useful first change fixes the following exchange without adding a rule specific to bread or Wina.

In the past question “Did I ask about bread?”, the omitted recipient is the current listener. Build the same Ask event as in “Did I ask you about bread?”, with the speaker as agent, the addressee as recipient, a past tense and the actual topic. “What did I ask about?” leaves the topic open. Retain time constraints. An explicitly named recipient, a command to ask someone and a present request are different constructions. A question checking a memory cannot become evidence that the earlier conversation took place.

After a genuine recommendation to ask a person of a given trade, “Why the clerk?” or “Why clerk?” can refer to that recommendation. Match the role against the preceding answer in this conversation. The speaker can explain the suggestion only as far as their grounds allow. An unrelated trade or an absent referral gives no basis to invent a reason.

**Taking the floor.** Resolve one turn per listener against the last reply the other person actually heard. Keep the disposition of the last claim during a challenge, including whether the speaker deliberately misled the other person. Neither a challenge nor an unfinished correction provides evidence of wrongdoing. Keep the meaning and any structural gap through scheduling. Recheck availability, range, the newest line, willingness and possible deeds when speaking. A request to finish or clarify a line continues the existing exchange. Count substantive replies for the decision to go back to work. A delayed departure must still have a reason. During a departure's quiet period an addressed invitation can receive a single brief refusal, without opening a new exchange, making a sale, restoring a price or extending the quiet period. Silence after a grudge, lack of hearing and sleep still apply.

**A competing reading.** After a delivered answer to “Did I ask about bread yesterday?”, “And wood?” can substitute the topic of the preceding question. Use the same event, participants and time. After an inventory question the same fragment can ask about stock. Only an immediately preceding memory check opens the former reading. If attention is too low to bind the fragment or the two topics have incompatible roles, ask for the distinction. An explicit new question always stands on its own. A closed exchange has no such expectation.

**State (2026-12-18).** The organic player path with grammar and intention enabled makes the selection in `speech/interpret.rs`. The grammar offers an optional past Ask graph and a small set of dialogue constructions. A named recipient or unsupported time constraint never defaults to a new question about goods. With focus enabled the listener can substitute a topic of a delivered inventory question or a past Ask question. An attention score below 15 leaves a tenuous reference open. This is a tuning choice. A challenge preserves a disputed claim through a request to clarify. The speaker can dispute the premise or decline to discuss it. A trade invitation can reveal wares and a barter proposal can be declined. Neither authorises a transfer. The lab records the base reading, chosen graph, disposition, attention, grammatical trouble and prior question where available.

### 20.13 Fifty conversations (2026-12-18)

The fixed conversation checker supports a bystander at a specified distance, a whispered turn, and a turn directed to a named resident. The listener-switch control asks one resident a private question, checks that the bystander cannot recall it, then asks the original listener for the question and its answer. The checker verifies the speaker, meaning and unchanged holdings.

Use the release chat lab with seed 1, the full profile and the default clock. Give each conversation a fresh world and one player. Keep its words fixed across iterations. The input is a dialogue fixture in the existing scenario format. Judge each turn against the preceding turns and the scenario's stated purpose. Preserve the first transcript with diagnostics outside the shipped package.

Every player line needs a response that makes sense for the resident. Accept a grounded refusal, an honest limit on knowledge or a precise question about a genuinely missing part. Fail unmotivated silence, unintelligible wording, spurious corrections, answers to a discarded question, mistaken participants, time, quantities or references, repeated stock volunteered without cause, contradictions, leaked facts and unearned actions. A perfunctory acknowledgement cannot stand in for an answer. One bad turn fails its conversation. A count of nonempty replies alone cannot establish a pass.

For each failure compare the actual answer, the chosen act, the roles of the message, the construction that supports each role and any vocabulary gap. In particular distinguish a chart that cannot cover a fragment in isolation from an actual failure to use its place in the exchange. Add reusable local constructions and lexical information at the lowest missing level. Check the same construction with other nouns, people, polarity, times and missing arguments, and check its effect on the whole exchange. Review the resulting code and dialogues again.

**Local graphs.** The English chart can give a whole construction a conversational function and describe its variable parts with named children. Read their roles from the matched tree. A complete new question takes precedence over a possible completion of an abandoned one. The listener can use the current subject, a live quote or a previous delivered response to supply a missing argument of the right kind. A conflicting amount, a different addressee or an ambiguous reference should keep an action open. The lab should distinguish the available construction from the listener's chosen interpretation.

**Accounts and grounds.** In a question about a past purchase, an indefinite article such as “anything” leaves the item unrestricted. An explicit article, amount or time restricts the remembered event. Wheat, flour and bread describe distinct stages of production. Do not silently substitute one for another. Keep a request to borrow an article distinct from an offer to sell it. Explain a refusal from the actual constraint when available. Sufficient funds alone cannot explain a refusal. A follow-up about a reason can refer to a refusal only while that refusal is relevant.

**People and places.** A resident can describe their trade separately from the place where they work. A home, a workplace and the present location need not coincide. Use personal knowledge for family and residence, including a previous answer that there is no such person. Do not create relatives or attribute an occupation to a stranger from outside the listener's knowledge. A question about direction asks for a bearing or landmark. Distance and walking time need their own grounds. Use only locations the speaker can identify. An inability to give an exact distance can coexist with knowing the way.

**Binding.** Separate the destination from the question about it. A named place can replace the last destination, and a short follow-up can change the question from bearing to distance or walking time. For a comparison with the resident's home, measure from that home. Use the door as a landmark and avoid promising a journey time based on a straight line. Keep a family antecedent separate from the place and from the people currently working. A change of domain cuts off these short references.

For a refusal, keep the evaluated constraint with the delivered answer. A follow-up asks why the listener will not lend to the speaker. Do not recompute the lender's attitude using a later relationship. A resident who has turned away may acknowledge a farewell once. The interface must allow the acknowledgement to arrive without advancing time for unrelated things the resident may say later.

**The floor.** A request for another story or another person calls for a different answer, or an acknowledgement of the limit of what is known. A report of someone needing help is distinct from an offer of paid work. A resident may return to work. A parting courtesy can acknowledge a departure without reopening a negotiation. Recent attention belongs to these two participants. A reason, an item or a previous question cannot jump between unrelated exchanges.

**Work.** A keeper tends the store. This trade alone says nothing about title to the building. For a question about a trade, prefer the trade word. For a question about the site, check the workplace and name it. The work of a farmer includes harvesting grain. Say whether the speaker is at work now or works at night from the schedule. The current duties of a host tell us nothing about the opening hours of a different establishment. Name colleagues only when known, and distinguish seeing somebody working from knowing they have a job there.

**Checks.** In the suite, `expect` constrains the response, `reject` rules out a particular error, `chosen` checks the interpretation and `decision` checks the reply trace. A distinctive word can occur in a denial as well as in a positive answer. Read every conversation end to end to check these distinctions and track the identity of the subject.

**Quoting.** The link described in 20.12 retains the actual words of the latest delivered answer alongside the message for that answer. Reporting a direct quote does not draw another synonym or add a new hesitation. The words are local to the exchange. They never enter long-term memory as a new claim, price or deed.

**Explicit evidence.** The town has a daily trade total for each pair, direction and commodity. Filter records by an explicit amount before choosing the strongest memory. A resident may confirm that total. The individual instalments of a combined record are unavailable. Opposite directions stay separate even for the same item on the same day. An unresolved source in a purchase cannot default to the other speaker. In kin questions, an empty group licenses a correction of the next presupposition, without consulting other relatives or naming a home.

**Partial graphs and reading.** Use the same token classes, labelled children and chart penalties as for sentences. A turn can supply an act such as a greeting, an action and object such as borrowing a hammer, or constraints on the event read by a specialist such as a past question. For the latter, accept only the corresponding event with the required participants. Keep the general reader when a more specific interpretation cannot be supported. At a tie between distinct meanings, leave the choice open. A fragment that could fill a pending question needs that question and a compatible slot. A complete new question takes precedence. A likely misspelling in a named role can prompt a correction, never an action. Show the open turn slots next to sentence expectations in the lab. Partial paths do not count as complete parses in the suite.

**State.** The chart in `languages/en/turns.txt` uses the sentence chart's grammar engine, token classes and labelled subtrees. It produces candidates with the parse, the typed move and explicit arguments. In the chat lab `/parse` shows sentence and turn parses separately. `/why` records the MCL chosen in context and the choice of the listener. A delivered price and a unique live offer between the two participants must agree before the listener can bind a plural commitment. Delivery rechecks that offer. A conversation retains up to eight fingerprints of reports actually heard. A request to continue the news is an unfinished exchange for attention, subject to the same pressures as other interests.

**Corrections.** An unknown final word in a question about the listener can be one edit from a unique extension of the chart. Check the completed construction again. A suggestion asks for confirmation, binds no object or price and lasts through one reply. Only the addressed listener who actually made that suggestion can take a short affirmation as confirmation. The player can also ask a fresh question. An unfinished question with a missing noun may receive a nominal fragment in a later turn. Its meaning still depends on the earlier slot and the successful parse of the join. Keep open slots, suggested repairs and complete parses separate in the lab.

**Selecting an offer.** Preserve older quotes for explicit reference and comparison. A pronoun, a bare assent and an offer of coins need one price in immediate focus, between these speakers. A change of subject, a refusal about a different item or an unresolved reference removes this authority. For an explicit noun, look up a quote for that commodity alone. Otherwise ask about that item or quote it first. Carry the selected quote to the decision and check its identity again. A new quantity can use an existing unit price only when the quoted lot divides exactly into units. Never round a lot down to a fictitious unit price. An equal number or an earlier topic does not suffice to select a stack.

**Event questions.** The speaker's choice of a negative question expresses a presumption. Retain the negation on the question and answer whether the event occurred, naming the event where a bare yes or no would be unclear. Keep negative assertions distinct. Record loans on the same successful transfer boundary as sales, under a different event key. An enquiry about past lending cannot request a new loan. Apply the same restrictions on participants, commodity, quantity and time. An absent record under limited knowledge may warrant uncertainty.

**Questions and bargaining.** A resident who is willing to buy can state a bid as an offer. This may lead to discussion of a different commodity, never to an automatic transfer. A reply about the sale price may say that the speaker has reached the floor only if the current calculation warrants that statement. Reuse the price in the meaning so the buyer can take it. Join short lists with a shared seller and predicate when no other role changes. Asking why a resident cannot sell a particular commodity may refer to a just-stated shortage. A bare objection after an unrelated answer calls for clarification. An explicit question about a trade role still tests the suggestion actually heard.

**Challenging a claim.** Track the resident and visitor who heard a claim, its sincerity at delivery and whether the conversation already interrupted it. A question about the earlier exchange can keep its assertion in mind once. One unrelated clarification can interrupt it once. Arguing about that assertion keeps the same target. Another assertion replaces the target. An unrelated answer ends the dispute. This trace gives no topic, quantity or right to close a deal. The inventory, kin, place and negotiation slots are independent of whether the resident's assertion can be challenged.

**Grounds for action.** A resident can be busy without needing a particular hammer. Test the tool required at the next unfinished tile of a live, pledged project. A standing occupation can provide a separate reason. For price revisions check the selected lot before quoting a new sum. For questions about the people who bought an item, use the same event, direction and exact total cues as for an individual. Purchases, gifts and loans must not appear in each other's records.

**Social follow-ups.** A resident can confirm being well, describe the present state or compare it with a previously reported state. Give a comparison only when the earlier report supports it. Repeated questions need an answer appropriate to what they ask. Keep a state separate from the knowledge of a disturbance or recovery. A near-home answer uses the same distance classes as directions and the homes of recorded kin. An origin question can be answered with the known length of residence. The world does not record a birthplace. An owner is a participant in an ownership relation. The occupation of keeper alone cannot establish that relation.

**Time and direction.** Prefer a supported event question to a rule inferred from the same words in the present. In particular a past Buy by the resident from the visitor must use the resident's memory. A visitor offering to sell a measured lot may specify both quantity and price. Carry the item across a reply only in the same negotiation. A statement of future ability offers no proof of actual transfer. Preserve a specified commodity when declining a deal so other commitments can still be described by name.

**Identity in the exchange.** Keep the fingerprint of the question behind a delivered claim. A memory answer can bridge a challenge once when it recalls that very question. A different question, an unrelated event or a failed search does not reinforce the claim. Interpret names in personal memories against the same world and participant roles at each stage. A name with no unique match cannot be substituted for a participant.

**A supplied destination.** A named local landmark in a directions question is the place under discussion. Give that argument the same definite description as the whole question, including when a speaker supplies the place after an unfinished article. Mass goods and articles of trade retain their own noun semantics.

**Meaning of a response.** Wording that uses a named workplace, household, landmark, item or other fact must keep its semantic arguments for focus, challenges and reports. The local response structure also carries details such as the two offsets to a door, the origin used to measure a walk, the list of household members or the type of bid. Lower the part expressible in the shared legend to MCL. Keep the extra structure for wording rather than adding invented events or a name made of a sentence. Use an act without a proposition for greetings, bare acknowledgements and requests for clarification. An account of an earlier answer uses reported speech and must never reopen that answer's negotiation. A negative answer to an invitation to buy, an offered lot and a question about a possible price all decline the deal, but the reply should address the particular question.

**A named participant and a repeated utterance.** A past transaction can name a participant with a given name and surname. Keep both in the same name node so the engine can distinguish people with a shared given name. An ambiguous name stays unresolved. A request to hear a response again addresses a speech event. It can repeat the last heard words or, after a reminder of a question, report the specific answer to that question. The carried place of a direct repetition remains available for follow-up directions. A report creates no transfer, price or obligation.

**An observable transaction.** In the headless chat, measure the visitor's purse and the stacks actually held just before a line and after its replies. Separate owned goods from borrowed ones. Report the signed difference with the trace of the line. The conversation test expects no change by default and names each exception in advance. These observations are local to the test interface and do not enter decisions. Test a reported price, a rejected bid, a topic switch and an accepted offer with the same check. A reply can be courteous and still conceal a wrong transfer.

**Role projection.** A request to borrow an item from the listener has a source, independently of who owns it. A possessive adds the owner only when the construction supplies one. A loan of money carries the sum as the theme of Lend or Borrow. An amount of money offered for goods remains the amount of the sale. Give the same role to the number when composing, reading back and reporting the loan. An amount check about a quoted lot has both the count asked about and a previously stated price.

**Relational nouns.** A word such as owner can supply a predicate with an open role. In a copular clause with an of-complement the subject fills the agent of Own, the complement its theme. The owner of a place need not have the occupation of shopkeeper. Keep the two concepts separate. Do not infer the existence or the identity of an owner from the occupation. Unsupported subjects, missing complements or ambiguous continuations cannot be used to invent one.

**The content of a memory answer.** A resident who says which purchase was made or how much the visitor paid describes a past event, viewed from the present pair of speakers. Reuse that event for the answer plan. The query about an earlier subject can also identify the theme of a question and its two participants. A remembered negative or uncertain search must not be presented as a completed event. Hearing a memory answer never supplies a new offer or a new action. Ask, Know and Tell admit nominal topics when the legend permits them.

**Attention after closing.** A resident who has left for work, is busy or is bored can still acknowledge a direct invitation, a farewell, thanks or a clear new question once. A fragment that depends on the earlier place or deal does not bring it back. Acknowledgement does not resume a thread or make a sale. A departure caused by hunger, a grudge or lateness keeps its stronger boundary. The lab displays that a conversation is closed and clears the active engagement and focus, while its record remains available for explicitly inspecting earlier events.

**Continuing a relation.** Test the arguments of a clarification against the active relation. A reply about the number in a lot can preserve the previously delivered price if the seller, buyer, stack, quantity and sum agree. It may not create a quote or select across multiple open lots. A place referred to by a pronoun in a question about hours must be supplied by an attended destination, with the usual limits on knowledge of another person's work. Describe dependence on earlier turns in the language form itself. Mark repeated factual speech as quotation, including a request to repeat a price.

**Negative scope in a request.** “I have nothing to sell” denies the availability of wares for this customer. It does not assert a sale of an unknown thing. Reserve a proper name for a real name. For a general question use the type of the thing, including a job as the topic of knowledge. The reason for an empty list is limited to goods the speaker could spare for this customer. The absence of a particular stack is a narrower statement. Do not infer universal poverty or disclose private inventory.

**Compound answers.** The price in an answer giving stock and price can govern a purchase. Remember the heard answer separately from this operative plan. Build one conjunction from two to four asserted propositions only when they have the same communicative participants, source and certainty and the complete graph, with room for its report, validates. Reuse the clause composer's numbering for names, reference edges and shared speakers. Quoting that group has no deed, no current offer and no power to restore focus on goods. An interrupted or partly repaired group cannot stand for a fully heard fact.

**Referring to a person.** A named question that fails to identify a known person must not turn into a referral about a different person with the same given name. Keep a supplied surname intact. One given name can suffice only for a unique known match in the listener's social knowledge. Personal transaction records additionally check the participants in the remembered event. With no supported answer or referral, keep the supplied name in the statement of ignorance. A profession is not evidence that the speaker knows an unencountered person.

**Relations at a site.** An ownership question has an asset and a possible or missing owner. A known workplace supports an answer about work there only if it matches the asset. A person cannot infer the owner from a worker. Explicit or supplied destinations can also support questions about current opening, work at night or opening time. The speaker knows their own working hours. No other site's access policy follows from that schedule. Track the type of the question as well as the site when carrying it to a new destination.

**Shared names.** Each statement numbers its names independently. Renumber their references against one table with one entry per spelling before comparing participants or sources. A fifth distinct name remains outside the legend's limits. Repeating the same name must not count twice. A report preserves the roles of the inner clauses.

**Permission, price and work.** A question about whether the visitor can pay a sum addresses one current offer. Bind the item and quantity, ask about its proposed total, and consult the same pricing rule as an actual counteroffer. No payment occurs without a distinct commitment. With no unique offer ask for the goods. A question about earning money or looking for a job seeks evidence of work, not an arbitrary person in need of help. Distinguish the speaker's own job offer from knowledge of work elsewhere.

**Two readers and one lexicon.** A relational noun such as “owner” names an event role. It need not have a stand-alone occupation sense. Before asking for an unknown word, admit the chart's reading only when every unknown span is licensed by a relation and the message contains that relation's predicate. Retain the gap for a genuinely unknown noun or an unsupported complement. A recognised capitalised place name also supplies a name reading for the common noun at its end.

**Repetition.** A typed response with a specific surface form still answers the question. Treat it as eligible for the same reminder as any other single assertion or refusal. Keep unplanned repairs, quoted reports, recalled answers and side effects outside this comparison. For an immediate repeated answer compare the semantic message and the unprefixed wording after successful delivery to the same person. An earlier answer about one place is not a reminder about the next.

**Deictic places.** “Here” refers to the place of the conversation. “There” requires an attended site from the delivered answer. A question about living there calls for a comparison with the resident's home, with the home id retained even where the printed address is not a proper name in the legend. Asking to open a recently mentioned site is directed at that site. A host cannot open a different shop. A question about coming from this town supplies a possible source. The world knows length of residence and has no birthplace field.

**A price is attached to one lot.** The price rule may read total stock, but the offer and a deed name one stack. On a new request by kind the seller may pick a stack large enough. A remembered price cannot switch stacks. The same eligibility rule covers personal goods and goods the seller represents at work. Check inventory again at delivery because the world can change between hearing, deciding and acting. An invalidated offer is no permission to pay or transfer stock.

**Reported places and missing news.** A named location such as a family house has a public label and a world id. If the label cannot be a proper name in MCL, the message uses that id and the surface keeps the label. Never discard a place merely because its last word is lowercase. Follow-up requests for additional reports are relative to the facts already shared. When those run out, negate hearing new trouble or news, never the existence of the people already named. The job construction covers a job or paid work. General work keeps the existing need construction, including referrals to people who need help.

**Opening hours.** Public access uses one timetable in town, including the store keeper’s routine and the existing public defaults. The game reads that timetable before applying any door override. A worker can report scheduled hours for their own workplace even between shifts. Questions about a different site stay about that site. Keep the id from the delivered direction through “it” and reset it when an explicit new site replaces the old one. A request to open a different building gives no authority to open it. Clock hours are retained on the response and projected to the matching day part in MCL. A schedule is independent of temporary locks.

**Access before a sale.** Stock can belong to a person without being available for handover. Use the same non-mutating Take check as the ledger before attaching a price to a lot. This includes the existing privilege to access a workplace’s closed container. Count possession separately. A budget can buy no more than one deliverable stack per transaction. Keep rechecking the selected id even if the speaker can offer an alternative on a later request.

**Scope of a challenge.** Keep one challengeable proposition with the speaker, listener, question fingerprint and sincerity already tracked. Only assertions heard by the same interlocutor qualify. Preserve a whole stock-and-price answer as a single conjunctive topic. Change speaker and addressee inside the topic when the listener asks the question. Use the original perspective for the reply. A missing, unsupported or oversized proposition leaves the topic slot unresolved. A question with no qualifying prior assertion calls for clarification and an actual lie cannot elicit an honest denial. The topic never authorizes a transfer or a new price.

**Bounded names and offers.** The chart recognises a three-word site label when all three words form a valid name, ending in a place kind. A separate determiner is outside that span. Do not extend ordinary personal names to arbitrary capitalised strings. Before reporting an offer of work, check the recipient of the held fact. A private addressee must match the person asking. This does not turn a report into a new job or a deed.

**Baseline review.** Re-record the two speech samples, the eight-line state and the reader table together after checking the differences. The new material concept changes the starting vocabulary in all modes. The first changed utterance in each of the five simulation traces calls grain by the right name. The reader retains the loan amount and the topic role and distinguishes ownership. In the scripted sample an indivisible lot price is re-quoted when the requested size changes. A truthful loan refusal no longer cites a sufficient purse as a shortage. The occupation answer describes the job. No game or world hashes are approved by this decision.

**Meals, beds and refusals.** A question about food at an inn names that type of place. Preserve it in a polar question rather than sending it back as a generic request for directions. A request for a bed tonight carries a sleeping event and night. Both use the same known-site search as the corresponding full questions. If a departing person defers an independent question they stay unavailable for a transaction. A resident unwilling to share a name refuses to tell it, without contradicting their identity or exposing the withheld name.

**Departures have an order.** A resident leaving for work or from distraction may defer one independent question, then still acknowledge a closing thank-you or goodbye. If the thanks or farewell comes first it is final. A fragment cannot recover the old topic after departure. Repetition never resets the timeout. A stronger reason for leaving remains final.

**Sites and acquaintances.** A named public site binds by its complete label among the places the resident knows. A question with no matching name cannot silently inherit a shift or the nearest workplace. Keep a bound address through a follow-up. For a manager or boss, report a known shop duty only when the question identifies the workplace. Do not invent a superior or owner. Undated questions about having met a named person use the same acquaintance evidence as questions about knowing them. A dated meeting requires an event rather than familiarity or a last known location.

**Qualifiers on a suggestion.** The current night is one given Night on the Time edge. The English adapter carries that distinction through the place question and its recommendation. A polar question specifying where to eat can receive an offer with a meal as its theme, even when the previous open question received the same destination. These are suggestions about use of a known site, with no promise of stock, booking or payment.

**One public name, several relations.** A named site can be the theme of ownership or the place of work, as well as the subject of an hours question. Carry its exact label on that role. The shopkeeper can report their own duty for their workplace. An unknown site or an owner absent from the model cannot be identified by substituting the current workplace. A follow-up about a known site keeps its ID.

**A named encounter.** For a question about a meeting, first look for a retained talk between the listener and the named person. Resolve full names or a unique given name. Limit the search by the day in the question. A sighting, a conversation with someone else and general familiarity establish no dated encounter. In the absence of a retained event an undated question may still be answered as acquaintance. A dated one calls for uncertainty. Keep the existing exclusion of the current visitor conversation for questions about the two interlocutors.

**Checks from the world.** Across a lab turn compare the resident’s own purse and owned goods separately from the workplace till and stock. A paid sale requires the matching change on the correct side. For refusals, also observe the changes in the chat counters for loans, returns, overdue loans, promises, fulfilment and broken promises. They describe the entire interval, so use those checks in isolated scenes. Test a refusal with both the wording and the polarity of its decision graph. These observations influence no game decision.

**An affirmative answer with a fact.** When a resident answers a polar question with a remembered sale, payment or loan and actually says the details, keep the same event under the affirmative act. Word the detail once from that event. A weak memory that offers no detail supplies no proposition. A recalled transfer has past tense and no deed. Check the visitor, seller and workplace balances again after a confirmation.

**Participants of a remembered conversation.** A cue for a meeting constrains the agent and recipient of the stored Talk event, before ranking the results. The topic and any other mention of the person cannot satisfy that constraint. Exclude the current conversation. Preserve the broader name search for questions that actually ask for a mention. A statement of acquaintance without a date remains a Know assertion, never a confirmation of a meeting.

**Checking the checker.** A passing control and one change at a time test what the replay actually enforces. Remove a negation, switch the till, lose a unit, invent a loan, omit or duplicate a trace field and change a recalled sale into a present event. The corresponding check must fail. Check the original list of prompts and resident roles independently of the patterns added later. These tests run outside the game.

**Between sites.** A request to identify others working here needs a current site. While walking outside, the resident can ask which place the visitor means. A nearby workshop alone cannot ground the question.

**State on 2026-12-18.** The fixed suite in [conversations-50.txt](dialogs/conversations-50.txt) has 20 dialogues about context and recall, 15 about trade and 15 about people, places and the town. There are 23 five-turn cases, 26 six-turn cases and one ten-turn case. The 281 turns have 1,390 checks in the release replay. Each checks words, visitor holdings, the other party's balances and the six obligation counters. Selected turns also check a particular local construction, the chosen interpretation or the answer graph. A separate check for distinct reports and a human reading of the exchanges cover repetition.

For 121 turns the sentence chart found a complete construction, 47 of these also had a turn construction. Another 155 had only a turn construction. Four incomplete inputs exposed slots and one spelling error prompted confirmation. A chart match says what is available, not which interpretation won. In the 281 reply messages, 55 carried an act with an unknown root. They include greetings, acknowledgements, requests for clarification, refusals and some replies with information present only in the words. An act without a proposition cannot supply a missing fact later. These counts describe the fixed conversations and do not measure unrestricted English.

**Reproduction.** Build the release headless binary. From the repository root run `python -I scripts/test_check_talk.py` and `python -I scripts/check-talk.py --engine <path-to-uknown-headless.exe> --out <new-directory> --jobs 3`. The latter runs one chat process per case under the default full profile, seed 1 at 10:00. It saves the fixture, exact command files, transcripts including both traces, checksums, a turn table and a short reading copy. Read `replies.txt` alongside `turns.tsv` after the mechanical checks. Compare the prompts hash across runs even when the fixture hash changes as checks grow stricter. The standalone `/parse` verdict describes the sentence. Inspect `turn`, `chosen` and `choice` to see the conversational reading and the listener's binding.

### 20.14 Composing a turn (2026-12-18)

A rule may expect a constituent which itself expects a constituent. Use the existing chart for prediction, scanning and completion. For inspection, follow live predictions back to the requesting construction, preserving the roles along the path. Keep this optional so ordinary readings do not have to enumerate paths. The end of a complete input is distinct from the point at which a child may return to its parent.

`/expect` reports outer chart positions, packed items and alternative edges. For the controlled grammar with eight readings per token, four tokens use 5 items and 32 edges, and eight tokens use 9 items and 64 edges. A second fixture enumerates all lexical pairs and compares the optimal trees and tie order for 16 penalty combinations.

At the outer level let an opening, an address, a request for information and coordinated questions share a turn. Keep a local graph with the source spans and relation of the constituents. A direct question and its embedded counterpart can project the same issue with different English word order. A report, negation, hypothetical premise or unanswered fragment must not acquire the authority of a separate request. A question about age has a person and an unknown value in years. Remember the property being asked about. Use the existing town evidence for the answer. Preserve competing readings at a conjunction until the words on both sides support a boundary. The listener's attention can rank supported interpretations.

Check fifty fixed complex player inputs in fresh release sessions. Inspect meaning and the whole response, including every requested answer and any unexpected effects. Preserve initial transcripts outside the package. Run the existing fifty conversations separately.

Bind up to two questions against the same prior exchange. Carry each earlier reading and its dialogue choice to delivery. Preserve separate wording for answers which need a local place, household or trade decision. Keep the final question in focus. A greeting can be worded alongside the answer without changing the remembered proposition. A request to defer payment has a time, either unspecified later or explicitly tomorrow. Both ask about credit and leave the ledger unchanged.

When two local questions bind to the same complete MCL meaning and dialogue action, answer the final form once and keep both syntax spans for inspection. Different participants or times keep separate answers. Collapsing the repeated issue cannot give an informational construction authority to perform a deed.

A place reference in a coordinated schedule or route question can use the typed site supplied by the preceding child of the same candidate. Project that question over the original source range. A route continuation can inherit a route kind or repeat a workplace query, so it retains its separate interpretation until those cases are compared.

Recognize contextual schedule and route forms from the labelled child and its classified words. Preserve every form at the same grammar rank. When a child needs a site from an earlier exchange, keep the direct-question surface for the existing comprehension and attention check. A dummy subject in a time question supplies no place role.

Use the matched place form for an explicit proximity question and the matched meal form for a modal meal question. The qualified sleep question retains the existing present-day `Today` role and the original source range. Borrowing and deferred payment rely on separate participant and transaction checks inside informational wrappers.

A modal question about a named loan keeps the lender and owner roles from the child form. A deferred-payment question keeps the payer, recipient and future time. An unresolved loan pronoun still requires contextual binding. Projecting any of these questions supplies meaning for the reply policy and gives the wrapper no authority to perform a deed.

Normalize question order over labelled, classified child words before matching dialogue forms. A form with all the language roles present can supply its reading directly. A form with a role that depends on a world entity, a previous event or an unresolved reference still goes through the listener's binding policy. Preserve the normalized completion used in pending conversation state when adding a direct projection.

A first question about a named kind of place may bind a site pronoun in the second. Its place is evidence for reference only. Keep the town's checks on ownership and knowledge. If a projected answer to an indirect or coordinated question would move goods or make a commitment, ask for a separate instruction. An age unknown to the resident cannot become a trade suggestion.

An unqualified request to repeat the previous pair can quote the original words while both question records are still available to the same participants. This is local to the delivered exchange and requires an answer to both questions. A quotation can survive a loss in the meaning of an answer such as a number word. It supplies no new proposition, price, permission or claim.

**Inspection.** [The outer rules](../languages/en/complex.txt) use labelled constituents. `/parse` shows their names and the original byte ranges of the questions beside their direct forms. The verdict above them still describes the standalone sentence chart. `/why` shows the listener's selected composition, the earlier question when present and the final binding. In `/expect`, a path names the construction, its successive labels or unlabelled rules and the next terminal. The lab shows up to 24 paths. The optional grammar inspection bounds parent traversal at 65,536 visits, depth 64 and 4,096 distinct results.

The outer grammar's `Connector` rule lists the words that separate questions. The same list excludes those words from the clause body and supplies connector predictions for direct and embedded questions. The adapter checks the first question, optional second question, join and request labels when compiling the grammar. Connector spellings do not enter MCL.

A local placement question uses the same destination grammar whether it appears directly or in a reported word order under a request for information. The adapter projects the route query from the classified tokens and keeps the original span. Town receives the query and destination together and still checks the listener's knowledge of the place.

The wording port accepts a clarification request for a word span, reference, ambiguity or partial line. Its response says whether the result asks the listener to fill a gap. The English adapter recognises unmodelled names in the compatibility vocabulary. Town decides whether the current stock question calls for a denial and requests that wording explicitly.

Game and headless wiring select the adapter passed into Town for age wording and clarification. The ordinary compatibility wordings still receive their existing per-character settings. A replacement wording adapter can change the order and vocabulary of a migrated reply without changing the engine's evidence or decision.

A direct age question may also be read by the selected port. Town requires a single complete reading that asks for a person's age in years and keeps its disclosure rules. A partial, ambiguous or differently scoped reading does not enter through this bridge.

A direct location question can use the same bridge when the message identifies a concrete destination. Town's route policy supplies the answer and can use the destination for a later reference such as “Is it nearby?”.

The composer uses a quantity with the unit Year to word the speaker's age. A numeric complement in “I am 47” or “I am 47 years old” gives a measurement. Exclude that complement when collecting mentions so that “he” can still refer to a previously mentioned smith. Apply the same rule to a clause inside a pair. Keep the original reply for quotation.

**Clarification.** Town decides when to ask for a repair and whether the unresolved word concerns stock. The English adapter interprets the span and supplies the repair wording, including articles, pronouns, and phrases recovered from partly heard lines. The compatibility vocabulary for unstocked goods remains in this adapter. This is one step toward replacing the direct English dependency at the language port.

**Reproduction.** Use [complex-50.txt](dialogs/complex-50.txt) through `python -I scripts/check-talk.py --complex --engine <path-to-uknown-headless.exe> --out <new-directory>`. The original command without `--complex` still requires five to ten player turns per case. The new suite has ten addressed openings, twenty requests with embedded questions, ten direct pairs and ten mixed inputs. Seventeen inputs ask two questions. Test the answers to both parts and the earlier reading independently. A greeting alone, an ungrounded refusal, swapped referents or a change to the inventory, counterpart or obligations fails the relevant case.

**State on 2026-12-18.** The fifty complex cases passed 337 checks on the release chat engine. The selected graphs were ten opened questions, 23 single indirect questions, twelve coordinated direct questions and five coordinated indirect questions. All fifty used the outer turn grammar. None had a complete standalone sentence parse for the entire input. The original fifty conversations passed all 1,390 checks on the same build. These are fixed seed 1 results. The outer grammar accepts at most two questions and 24 words, with a restricted set of English introductions and embedded forms. A conjunction inside a noun phrase, a report and a conditional premise do not independently authorise another move. The existing readers still interpret the local direct forms. Only explicitly supported place references carry over inside a turn.

**State on 2026-12-19.** The integration commit passed 1,402 checks across 281 conversation turns and 337 checks across fifty complex cases. All complex cases had a construction graph. Five conversation turns had no complete graph: a misspelling that prompted confirmation and four intentional incomplete inputs that exposed open roles. The follow-up Town release run passed 194 speech tests, including coordinated schedules and proximity questions with a candidate-local site and the repair for a schedule question with no site. These are separate runs of their respective snapshots.

## 21. Discourse constructions (proposal, 2026-12-19)

The campaign's optional `/digest` look reports the simulation tick, world hash and town domain hash. Take a digest before and after a matched input path to check the effects of diagnostics. Hashes summarize the existing domain state. The trace still carries delivered words and selected meanings separately.

A construction may contain phrases, clauses, sentences or other discourse moves. One move can span turns and several moves may share a sentence. Keep source ranges and stable references to the original meanings. Label links for time, cause, purpose, result, condition, contrast, elaboration, evidence, evaluation, correction, clarification, resumption and topic change. Record which links are explicit, inferred or unresolved. Ordering alone supplies no cause.

The first request for a daily account carries a past action query, the addressee and today or yesterday. English recognizes the question through the turn grammar. A bounded account can realize up to three past destinations using the current multipart reply. It establishes chronological order with no causal link.

The first release checks covered the possessive name fragment, the addressed work-location follow-up and both daily questions. The legacy declarative renderer preserves explicit past tense for a completed action earlier today. The story plan still uses separate sentence graphs. Cross-sentence expectations and resumption remain part of the wider proposal.

### Contextual continuations by action family

The same word may describe a profession, a capability, a habit, a present intention or a completed event. For trade, keep the worker's profession, accessible goods, authority to sell, willingness toward this buyer, open offer and completed transfer as separate facts. Town already checks saleable lots, stock and price eligibility independently of the occupation answer. A personal sale and a workplace sale also credit different accounts. Language should be able to ask about each state, with a refusal or a referral when that fits the evidence. These requirements describe dialogue coverage. They do not grant any resident new powers over stock or property.

Two reported sequences expose different failures. The place reader can look up known public places and the route grammar recognizes types such as the forge. The general place answer maps a named target to a person. Add a location construction that preserves a title as a place candidate and bind it to a known place ID within the resident's knowledge. A title recently spoken by that resident gives evidence for the binding. Normalize case and an optional leading article. Keep duplicate titles ambiguous. After “Ask the host” and “The host is at The Ember Plow”, “Where is ember plow?” and “Where is the Ember Plow?” should ask for the location of that inn. “Bread” supplies an item and may leave the conversational act open. An open request for an item can supply the act. Without that context, a targeted clarification can ask whether the player is looking for bread. A spelling repair such as “bred” needs evidence from the construction and the current topic.

“I am a trader” supplies an occupation and a possible topic. “What do you sell?” requests present wares, while “What do you usually trade in?” asks for a habit. “Who do you trade with?” requests a partner, and “What do you take in exchange?” requests the other side of a barter. “What do you trade with?” can be clarified between these roles using the preceding exchange. A role label alone supplies none of the goods, partners or terms.

Keep the lexical relations precise. “Sell” and “buy” present the same transaction from different roles. “Lend” and “borrow” similarly reverse the point of view. “Barter” narrows an exchange to consideration in kind. “Have”, “offer” and “sell” describe different facts. “The inn”, “The Ember Plow” and “there” can refer to one place within a scene. Only the name is a title, while “there” needs a contextual binding. Treat a typo as a competing reading and aliases as possible references to the same entity.

A seed-one replay with a farmer reproduced both title failures. The lowercase form kept a location question with an unknown target. The capitalized form produced no selected graph. The same resident used the locate-place construction for “Where is the inn?” and gave the bearing to The Ember Plow. The fragment “Bread” was recognized as a nominal construction with no chosen meaning, and the next line recovered “bred” as Bread. A parallel keeper replay classified the verb “trade” as unknown in the questions with “in” and “with”. The explicit goods-list question selected a Sell graph and received “I have nothing to sell right now.” That answer leaves the reason open. The evidence is in reported-place.txt and reported-trade.txt in the repeat validation archive.

The engine inventories have different scopes. Daily routines label sleep, home, work, meals, social time, errands and worship. World-object interactions expose looking, felling, picking, opening, closing, sleeping, sitting, drinking, warming oneself, putting down and taking. The reply path records sale, loan, promise, project support and departure as possible deeds. Those inventories describe execution or schedules. The catalogue below describes what a conversation should be able to ask, explain, clarify or recall across those systems.

| Family | What a follow-up can refer to | Representative probe |
|---|---|---|
| Identity and address | Person, name, alias, description, intended listener | “Which Bedre?” |
| Occupation and skills | Profession, habitual activity, learned capability, service | “Can you mend this even if you don't work at the forge?” |
| Possession and ownership | Item, holder, legal owner, personal or workplace source, quantity | “Is that yours or the inn's?” |
| Availability and stock | Item, available lot, retained portion, current access, expected replenishment | “Have you any left today?” |
| Offer and willingness | Actor, recipient, item, condition, reason for refusal | “Would you sell one to me?” |
| Price and negotiation | Lot, unit or total, currency, counteroffer, validity | “Three coins for both?” |
| Buy, sell and barter | Buyer, seller, goods, consideration, location, completed transfer | “What did I buy, and what did I pay?” |
| Give, share and receive | Giver, recipient, thing, permission, delivery | “Did she give it to you or to the host?” |
| Lend, borrow and return | Lender, borrower, object, due date, return evidence | “Can I borrow it until tomorrow?” |
| Payment, debt and obligation | Debtor, creditor, amount, cause, deadline, balance | “Do I still owe you the two coins?” |
| Referral and finding a supplier | Need, goods or service, recommended person, known workplace, basis | “Who sells bread, and where would I find them?” |
| Named places and occupancy | Place ID, title, type, person present, time | “Where is The Ember Plow?” |
| Directions, distance and proximity | Origin, destination, landmark, direction, relation, viewpoint | “Is the forge near the well?” |
| Motion and company | Moving actor, planned destination, actual arrival, companion | “Where are you going? Can I come with you?” |
| Work and production | Action, material, output, tool, workplace, completion | “What are you making there?” |
| Access and opening hours | Place, door or service, time, permission, owner | “Is it open now, or should I come back later?” |
| Looking and object interaction | Observer, object, location, operation, tool, permission, result | “What’s inside? Can I open it?” |
| Food, rest and shelter | Need, item or place, available service, cost, duration | “Can I stay here tonight? What does it cost?” |
| Requests, help and projects | Requester, beneficiary, action, resources, progress, decision | “Which part do you need help with?” |
| Plans, commitments and conditions | Actor, intention, due time, prerequisites, completion or cancellation | “Were you going to bring it, or did you promise?” |
| Daily accounts and earlier actions | Actor, event, date, place, participants, sequence | “What happened after you got there?” |
| Perception and reported knowledge | Observer, teller, source event, hearsay, certainty | “Did you see it yourself?” |
| Reasons and consequences | Target claim or action, cause, purpose, evidence, result | “Why did you leave before she arrived?” |
| Selection, comparison and correction | Alternatives, ranking, contrast, mistaken referent, replacement | “The other shop. Is that one cheaper?” |
| Relationships, feelings and privacy | Person concerned, relationship, emotional state, willingness to disclose, audience | “Are you worried about him? Can we talk privately?” |
| Conversation and narrative control | Addressed pair, delivered part, unresolved question, topic, suspended story | “What did you mean by that? Go on.” |
| Quotation, denial and hypothesis | Attributed speaker, quoted event, polarity, hypothetical world, actuality | “Did she say she'd sell it, or did she actually sell it?” |

Use the same control set on each family. Compare explicit wording with paraphrases and a short follow-up. Change the speaker, recipient, time and available evidence while holding the words fixed. Interrupt with another voice, switch topics, and return after a wait. Test both a unique binding and a plausible tie. Check settled facts against proposals and quoted or hypothetical actions. Questions and descriptions should not execute a deed. For commerce in particular, compare a farmer selling a surplus, a trader with no bread today, and an employee who can sell on the workplace account. Repeat the same inquiry before an offer, after a sale, and after the stock or permission changes.

### Composing concepts with prepositions

Wave 2 rule (2026-12-20, audit v2 D-09): the generic arm that gives a place to any other preposition first asks the table of families for the role that preposition attaches to the deed (`families().role_of`, the same lookup `for` and `against` use). Only when the table names no role does the arm read a place. The built-in prepositions `for`, `to`, `from`, `with` and `about` keep their arms.

The English grammar should describe a phrase once and offer its possible semantic attachments. The MCL event signature constrains which roles an event can carry. An action frame describes more specific slot types and admissible combinations. The listener binds the surviving candidates against the current utterance, its delivered context and what this resident can know. The same phrase construction works as a child of a clause, a question or a larger turn.

| English construction | Complement | Candidate edge and constraint |
|---|---|---|
| with + noun phrase | Person or group | Counterparty for exchange, companion for travel, collaborator for work. The frame must admit that participant. |
| with + noun phrase | Tool | Instrument for a method that admits the tool. A named axe may also be goods if a different licensed construction makes it the subject of exchange. |
| with + noun phrase | Currency or goods | Consideration for a payment or exchange frame that admits the phrase. The question alone does not establish a price. |
| in + noun phrase | Place or container | Location or containment. Check whether it modifies the event or an object inside the noun phrase. |
| in + noun phrase | Commodity | Goods in a habitual-trade frame, as in “trade in flour”. |
| in + noun phrase | Period or duration | A temporal bound where the frame and construction agree on its meaning. |
| at + noun phrase | Place, time or rate | Three separate alternatives. “Trade at the market”, “meet at noon” and “sell at two coins a loaf” exemplify the distinction. |
| on + noun phrase | Surface, date or stated terms | Support surface, a time constraint, or a lexicalized condition such as on credit. The last requires a credit frame. |
| from / to + noun phrase | Place, person or account | Origin, destination, source or recipient according to the event signature. |
| into + noun phrase | Container or region | Goal with containment after a successful movement. It does not imply permission to put an object there. |
| for + noun phrase | Person, amount, purpose or duration | Beneficiary, consideration, goal or duration. “Bread for Elna” and “bread for two coins” attach differently. |
| about + noun phrase | Entity or proposition | Topic for asking, telling, remembering or speaking. |
| of + noun phrase | Owner, material, whole or measure | A relation inside the noun phrase. “A loaf of bread” does not fill the buyer, seller or instrument. |
| by + noun phrase | Actor, location or deadline | Agent in a passive clause, proximity to a landmark, or an upper time bound. |
| until / before / after + expression | Time, condition or event | A bound or a temporal relation between phrases or events. Which edge is allowed depends on the construction and available evidence. |

These are shared patterns with local lexical exceptions. The table does not enumerate every concept and preposition pair. A phrase can have more than one attachment. “I saw the guard with a lantern” can describe a guard holding a lantern or the instrument used to see. Preserve both when the evidence leaves a genuine tie. English owns token order, morphology, preposition senses and the language used to ask for a missing role. MCL owns the validated meaning, and the world owns the bound identities.

For example, “Who do you trade with at the market?” builds an exchange query with Agent=Addressee, Counterparty=Asked(Person) and Place=market. Resolve “market” to a known candidate or ask which market. The counterparty is the open slot. In “What do you trade with?” the question type and attachment leave consideration, instrument or an underspecified colloquial counterpart reading. A preceding mention of a buyer or an explicit barter can help. A preceding occupation alone may justify “Do you mean who I trade with, or what I take in exchange?” “What do you trade in?” asks for the goods, and “What can you sell me here, today?” adds buyer, place, time and possibility without saying that a transfer occurred.

A construction expectation is a role requirement paired with a type constraint, cardinality and a completion rule. It can ask for a child construction, such as a noun phrase with an owner, or receive a type constraint from its parent. An omitted role can be optional, a variable for a question, or a gap that needs clarification. An explicit complement narrows the available bindings. A recently delivered referent can rank bindings and cannot satisfy an incompatible type, change the polarity, or become evidence simply because it is salient. Keep all equally supported material readings until a useful distinction can be made. A reason trace records the input span, lexical sense, attachment, slot, binding evidence and rejected alternatives.

The shared matcher can join four small tables or indices. A phrase offers an attachment, the parent frame allows a role, the child meets the role's type constraints, and no existing binding conflicts. Index by construction and frame so the matcher visits only compatible edges. Collapse equivalent meanings before ranking them. Head words can be verbs, nouns or adjectives. “Bread in the basket” can bind a container to a noun, while “close to the inn” binds a reference point to a spatial relation. Lexicalized expressions can select a frame as a whole when their parts would give a different meaning.

```text
frame     = Exchange(Agent = addressee)
fragment  = With(child = Asked(Person))
attach    = With(Person) → Counterparty
complete  = frame + Counterparty(child)
question  = request the value of Counterparty
```

In the next turn, “At the market?” can add a place to that same question if the earlier event is still in focus. It does not answer the counterparty slot. A complete parse is also independent of permission. “I sold a loaf I do not own” can be read as a claim about a sale. It cannot authorize the sale. Validation of the claim and execution of a new act are different consumers of the graph.

The attachments can compose in one line as well. In “I traded flour with Elna for a sack of grain at the market yesterday”, each supported span fills one edge of the same exchange event. Record where a clause puts each edge and let the English syntax decide allowed orders. The semantic graph has one canonical ordering for equivalent readings. There is no separate action or construction definition for each ordering of the five complements.

The small English role reader and chart already expose phrases, expected tokens, gaps and constructions. MCL already has typed person, thing and place identifiers and a closed role inventory. The first implementation should reuse those boundaries. Counterparty and consideration in the examples are conceptual roles. Map them losslessly to existing messages where possible and propose a representation change when the current encoding would collapse them. Avoid altering the canonical numbering or treating a new spelling as a new world operation.

An expectation specifies a role, allowed child types, cardinality and completion condition. Required semantic constraints reject incompatible bindings. Optional continuations rank the next move and can be interrupted, abandoned or satisfied later. Bound depth, alternatives and repetitions, require progress, and test cyclic input. English owns lexical senses, inflections, valency, connectives, ellipsis and pronoun realization. The same role structure supports reading a player's account and expressing a resident's plan. See masterplan §9 for acceptance cases.

## 22. The path of a turn (contract, 2026-12-19)

How a typed line becomes an audible answer, and what each stage owes the next. Stages S00, S07, S08, S10 and S11 exist in `town/src/speech.rs` and keep their order there. The language side of S01 to S03 and S09 is behind `LanguagePort`; its types are in `lingua/src/plan/turn.rs`.

| Stage | Where | Gives | Must hold |
|---|---|---|---|
| S00 Route | `Chat::route` | What this listener heard, and whether it is addressed | Blur, whisper, distance and sleep act before any reading |
| S01 to S03 Read | `LanguagePort::read_turn` | Turns of moves with scope, links and open roles | Byte ranges of the heard line; a tie stays a tie |
| S04 Bind | `Chat::interpret` | The open roles filled from this pair's talk, each with its source | No other talk, no hidden fact, no guess between two |
| S05 Ground | `town/src/answers` | Evidence with its standing | Only what this resident may know; a missing fact is not a denial |
| S06 Decide | `reply::respond_to` | A response, a question back, a refusal or silence | Meaning only; asking never opens an offer |
| S07 Schedule | `Chat::engage` | One pending reply with the line, the reading and the hour it was heard | The preview changes neither the world nor the shared talk |
| S08 Recheck | `Chat::speak`, `Chat::apply` | A fresh decision, then at most one deed | The existing validators decide; nothing is retargeted |
| S09 Word | `LanguagePort::word_turn`, `word_in_turn` | Text per part, and the roles it lost | A lost role is reported, never hidden |
| S10 Deliver | `Chat::speak` | Who received and understood which part | An unheard price is no offer |
| S11 Keep | `Chat::speak`, memory | The talk's state, changed by delivered parts alone | One writer for each field |

### 22.1 Moves

A turn has up to eight moves. A move has a byte range, an MCL message, a scope and a list of open roles. Links between moves carry what a message cannot: a restatement after "No", a cause, a condition, an order in time, and whether a word said so.

Scope protects. Only a `Direct` move may lead to a deed. What is asked about ("I am asking if ..."), reported, supposed or quoted can be answered and can be remembered as said, and nothing else.

An open role says why it is open: left open on purpose, asked for, pointing back, an unknown word, or missing. These never turn into one another. "Something" is an answer to the question which good: it takes nothing from the talk before it, and it is no gap to ask about until terms are needed.

### 22.2 The spelling of "something"

MCL already has it: a description of `Thing` or `Person` that is not given, with no count and no quality. The reader of past events writes it and the search of memory takes it as "any". `Plural` marks only a plural that was said ("apples", "some apples"). "Something", "anything", "someone" and "anyone" must not carry it. No new concept or role is needed, and the legend stays as it is.

### 22.3 Outcomes of reading

| Outcome | Sign | What the listener does |
|---|---|---|
| One best turn | `only()` | Binds and decides |
| A tie | Two turns of the same confidence | Asks which, when the answers differ |
| A gap | `gaps` | Asks about that gap |
| Search cut short | `truncated` | Asks; never acts |
| Not covered | `declined` | The older reader is asked, and the fallback is counted |

Only the last outcome may reach an older reader. An unclear line must not find a more permissive route.

A coordinated question can carry three independently bound requests. Keep one answer per request before adding optional reply parts. No action may come from any of the questions in that turn.

### 22.4 Evidence

A fact used in an answer has a standing: seen or held in the hand now, believed with its age, told by someone, unknown, withheld, or in conflict. A shopkeeper's empty shelf, a shelf not looked at, a good never sold and a good kept back are four answers. A trade gives no stock. A resident knows its need from what it believes its workplace lacks, and its means from its own purse; it can say that it would buy, and it does not say how much it has.

### 22.5 Buying and selling in a question

In `Buy` the agent gets the goods and the source gives them. In `Sell` the agent gives and the recipient gets. A reader fills the other side only when the line names it. "Do you want to buy something?" has a buyer, an open good and no seller: that the asker might be the seller is the listener's guess, and belongs to the answer. There is no deed by which a resident buys from a visitor, so such talk stays talk.

### 22.6 What a talk keeps

| Kept | Set by | Ends when |
|---|---|---|
| The anchor: what the last reply left to point back at | A delivered reply | The next delivered reply |
| One question about goods, set aside | A reply on another subject after "What are you offering?" or a wish to buy | Two replies, five minutes, another reply about goods, a refusal, a farewell |
| The account of a day: which memories were told, in order | Delivered parts of the account | A new account, or five minutes for "Tell me more." |
| The question just answered | A delivered answer to one question | The next reply; it is what "You, not me." puts right |
| One question back to the visitor about a gap | A delivered clarification | The visitor's next line, whatever it is |
| Open prices | A price the visitor heard | A sale, a withdrawal, a lot that is gone |

All of it belongs to one pair. A bystander has none of it, and nothing of it is written by a planned, cancelled or unheard reply. The plan made when a line is heard and the plan made when the answer is spoken read the same open prices.

### 22.7 Two readers side by side

In the dialogue lab each line of the visitor is also read as a turn of moves (`speech/observe.rs`). `/why` shows it as `turns`: `same`, `differs`, `several`, `gap` or `declined`, with the moves. No answer depends on it. A family may go from Observe to Selected when its lines are `same`, or when every difference has been explained.

### 22.8 Ways and consequences

`town/src/methods` answers two questions for one resident. `how` goes back from a goal to the ways of reaching it: what is held, bought, given, lent or made, each with its steps and for each step whether it holds, is blocked or is unknown. `after` says what a supposed step would change. Both have fixed limits (three goals deep, 32 goals in all, four ways for each goal) and say when a limit ended the search. Felling, harvest, walking somewhere and barter are no ways here: no function of the engine carries them out for a resident on request.

A stock belief can suggest whom to ask. It gives no sale terms. For affordability the quoted lot must match the requested quantity. The forward evaluator applies only supported steps and checks that the inputs are present before adding a recipe's output.

### 22.9 Questions answered from evidence

A question about the name a speaker previously gave keeps the owner inside the Name relation and keeps the original speaker and listener on the outer speech event. Choose from matching utterances the resident heard. Respect a request for the first answer and a later correction when their order is known. A same-time tie without further evidence stays open. (Decision 545.)

`answers::families` reads the message of a question: the act, the root event, who fills which role, the tense. It never reads words. Each row has one function that gives the plan, the memory it rests on, and fixed words where the composer has none for the meaning. `None` means the question is not one of these and the older answers go on; a question that is one of these gets an honest answer even when nothing is known.

| Module | Answers | Rests on |
|---|---|---|
| `going` | Where to next, what can be seen, reached or opened, who is here | `movement`, `reach` |
| `owing` | What is owed either way, what is carried, how well somebody is known | Promises and loans of this pair, `holdings` |
| `caring` | What is made, what it takes, what was made today, the last meal, who is looked after | The engine's runs, the recipe, the resident's own memory |
| `common` | The road, who works on it, what it needs, orders and deadlines | `works`, `tasks` |
| `social` | Trust, waiting, going away, the last talk | `opinion`, `presence`, episodes |
| `ways` | How goods could be had, and "What if I sold you ...?" | `methods` |
| `quarrels` | Who fought or quarrelled with whom, where, when, and what it was about | `conflict`: the deeds and quarrels the resident remembers |
| `sources` | "How do you know?", "Who says so?", "Does Tom say the same?", "Who else knows?" | The thing told last in this talk and the sources `know` keeps for it |

A question that names a third person is not a question about the one asked. Every matcher reads the roles first and names the look-alike it must leave alone: "What is Yora making?" is not "What are you making?".

The leader's tasks belong to the game, not to the town's life, so the game shows the talk a copy when they change (`Life::show_tasks`). An order's author is named only when its record names one.

Each answer family has a mode. Selected uses the family answer when available. Observe records the family's decision and uses the older reply. Legacy skips the family answer. The chat lab sets these modes with `/families family=mode` and reports them through `/why`. Family outcomes describe reply planning at speech time. An absent observation means planning did not reach that family, and a recorded answer is separate from the delivery receipt.

Use `/time +N HH:MM` to play N additional days before the first lab line. The town advances through those days with its ordinary routines and memory. `/time HH:MM` keeps the original startup day. `/wait next day` takes the clock time of the scene on the next day.

In dialogue, day one is the first day. A numeric MCL time remains a zero-based game day, including in older memory records. The English reader and both worders convert at the text boundary.

### 22.10 One reply of several parts

Each part of a reply carries what it is to the part before: the first, the next, against it, the reason for it, a correction, or a return to what was said earlier. The decision sets this link; the order of the parts never implies one. An account taken up after something else returns to what was said earlier.

When every part has its whole meaning as a message, the parts are worded together, and a thing named in one part is a pronoun in the next. An earlier part never hints at a later one, so a listener who hears only the first has heard it whole. Persons keep their names: a message has no sex to choose a pronoun by.

### 22.11 Taking back

"No, not bread. Flour." corrects a reading, and "I was wrong about that." takes back a claim. The second reaches `know` through `Chat::take_withdrawn` for each listener who understood it. Which claim falls is not in the words: it is the last one from that speaker, and when two came at the same moment nothing is withdrawn.

### 22.12 Where a resident has it from

"How do you know?" and the three questions like it are about the thing told last. After an account that is a memory: what the resident did, had done to it or saw is answered "I was there.", and what it was told names the teller. After a piece of news it is the held claim that would be told with the same meaning now; nothing is stored beside the line for it. When neither stands before the question, the resident asks which part is meant. A teller the visitor could not know by name stays "somebody", and two reports that disagree are told as two reports. No answer reads the world to say whether a claim is true.

An explicit truth question carries its own proposition. Bind its people and time as heard, then look up that proposition in the resident's evidence. The question itself adds no testimony.

"What did you quarrel about?" is answered only when the record names the matter. An unnamed follow-up can refer to the conflict actually delivered in this talk. A withheld or absent record receives the same wording. A resident may disclose a public attack it suffered or saw. Own aggression and a conflict at a private place stay private.

An account can be started again, stopped, and asked for the part about one thing. "Tell me about the axe." refers to a matching delivered part of the current account. More than one match calls for clarification.

### 22.13 What a line may lead to

The reader of turns tells for each move under what it was said. The compatibility planner does not yet link a deed to its authorizing move. While that is the case, a conditional, report or quotation in any best reading closes the whole turn to deeds, even when the line also contains a direct request. A blurred line or a truncated search cannot authorize a deed. A direct proposal by itself ("Shall we build a road?") stays a proposal and must pass the existing validators.

### 22.14 Taking up a posted request by speech (design, 2026-12-19)

A visitor may take up a request a resident posted on the board by saying so: "I will kill the boar.", "I can do it for 15 coins.", "Yes, I will kill the boar." The line reads as one `Promise` (simple future, agent the speaker) or one `Offer` (`can`) of the posted event, with the price as the coins of the same event. A leading "yes", "ok" or "well" before a statement is dropped; a bare "yes" stays an acceptance. The model only words; the engine decides.

The reply is decided by one function over the request book, shared with the menu and the board screen so that no second draw is made. A request is taken up only when the addressee backs it, it is open, its event matches the one said (verb and patient) and the visitor may offer today. A pronoun with no antecedent, no match, or two matches never takes up a request: it is asked about. The answer is Agree, a counter with a sum, or a refusal with its reason, and the deed enters the book through the same call as the menu's. A bare "yes" after a counter accepts the counter.

"Is there any work?" and "Do you need help?" are answered from the open requests the resident backs, said as the work to be done and its reward; "I don't know of any jobs" is said only when there are none.

State on 2026-12-19: written (`answers/takeup.rs`, `answers/news.rs`, `request.rs`). The take-up, the counter and its "yes" were tested before the owner held all builds; the later repairs (a bare "yes" only right after the counter, "I can do it" after the work line, the thanks for a deed told as past, the meat held out) were built and tested later the same day.

### 22.15 No line about the world without an answer (design, 2026-12-19)

Every line a visitor can say about the world gets one of three things: an answer from what the resident knows, an "I don't know" that is true, or a refusal with its reason. The whole contract of what a resident says, with its state, is [overmind.md](overmind.md) section 19 (decision 390). The parts:

- **The words.** The legend ends with `Notice`, `Reward`, the seven days of the week and `Animal`; `Post` takes a topic or a thing and may leave out its place. A villager's frozen 115 words do not change.
- **The requests.** The one who posted a request remembers posting it and can say what the work is and what it pays. A resident who backs none names one who does. The taker's word that the deed is done is met with thanks and the sum, or with doubt when the listener holds the contrary; the payment stays with the settlement of the request book.
- **The last question.** "What did I just ask?" says the question back, also one that names no thing ("What do you do?"). With no question in this talk the answer says so.
- **The calendar.** Seven days from Monday, day 0; the week runs on through the seasons. The date is told as the weekday, the day of the season and the season. The status bar and the resident read the same function.
- **The future.** "What will you do tomorrow?" is answered from what the resident is bound to (a request it took up, a task, a loan to give back), then from its routine. Nothing is foretold that no record holds.
- **The refusal.** A name or a family matter withheld is withheld with a reason, chosen by the seed. A visitor who gives their own name is given one back.
- **The last resort.** Before "I don't know" one query over the resident's beliefs, memory, requests and what the visitor said of themselves may still answer (`answers/query.rs`).

State on 2026-12-19: all the parts are written, built and tested. Open: "arrive at noon every day" (two times in one clause), "Will you make a bowl?" (read as a favour), "What day is tomorrow?" and "Is it Friday today?" (no reading), feeding and hens (no word), distrust as a reason of a refusal (no verb in the realizer), and the resident's own memory as a source of the last query.

The state of it is measured by two files: `docs/dialogs/owner-2026-12-19.txt`, the lines of the owner's complaint (what must hold is in `owner-2026-12-19.expect.txt`, checked by `scripts/check-owner.py`), and the matrix of act, event family, tense and person (`scripts/gen-matrix.py`), whose score no change may lower in any cell.

### 22.16 What a resident knows, rests on, promises and learns (design, 2026-12-19)

Four switches of `features.rs`, all off by default and on in `full`: `canon`, `norms`, `learning`, `basis`. With them off no hash and no golden file moves.

**Meaning.** A message can name a kind as a kind (`K Dragon`: "dragons live in the mountains"), an entry of the world's canon (`C 4`) and a legend as its source (`s:Legend`). A message that holds one of these is written as version 3 of the bytes and every other as version 2, so no fingerprint moves; both are read; the text form keeps its tag. The reader never makes a canon entry: it reads "the king" as a description, and the town binds it. A telling of an old story is a statement with another source, not an act of its own. New legend entries, at the end: `Dragon`, `King`, `Sea`, `Capital`, `Mountains`, `Legend`, `Exist`, `Grandfather`, `Grandmother`, `Refuse`, `East`, `South`, `West`.

**Canon** (`world::canon`, `genesis::canon`). What lies beyond the simulation is a set of typed facts made from the seed: the capital, its king, the sea, the mountains, the dragons that live there, a few legends, and forebears of some of the old who saw a dragon. It is a pure function of the seed, so it is in no save and no digest. An entry can become a real person without a contradiction (`canon_claims::instantiate_person`); whether a rare creature ever appears is a pure draw that nothing calls yet.

**Who knows it** (`lore_seed::seed_canon`). Nobody knows all of it. Each fact reaches a person with a chance made of how widely it is known, the person's trade and age; a fact about one's own forebear is always known. Each further telling between the source and the holder wears the claim and lowers the confidence. A resident speaks of the canon from such beliefs only, and names where it has them from: a grandparent, the old stories, or "they say".

**Basis** (`basis.rs`). Every part of an answer carries what it rests on: a formula, the self, the world in front of the speaker, a belief, a memory, the canon, a teller, a named inference, or a lie with its motive. A statement with none is a defect; the dialogue judge counts them. A refusal also carries its reason as a message. The memory keeps the refusal with its reason as a `Decision`, so "Why did you refuse?" is a lookup and the answer is the reason that was held then, never one made up afterwards.

**One query** (`answers/query.rs`). A question is a message with one role asked for. An answer is a record of any store that shares the event, agrees in every role the question gives and fills the one it asks for. The stores are looked at in a fixed order: the self (`selfmodel.rs`), the memory, the beliefs, what the visitor said of themselves, requests and duties, orders and talks. Families of answers move to it one at a time under `Modes`; the older arm stays as `Legacy`.

**Duties** (`norms.rs`). A promise, or a plain statement of what one will do, made to a person, makes a duty toward that person. It ends as done when the creditor comes to hold that it happened, as broken when its last day has passed. When the promise meets an open request of the listener, it takes the request up through the same call as before (22.14), and the author owes the reward once the deed is done; payment stays with the request book. A resident may remind the debtor once a day.

**What is likely** (`plausible.rs`). How far a telling is believed is the trust in the speaker times how likely the content is, by a fixed list of rules: against what one saw oneself, carried proof, a rare creature out of its place, a beast already gone, a kill told with no proof while the trouble goes on. A telling no rule speaks of is reckoned as before (60 percent is the neutral value). A telling that falls below a fifth is doubted aloud. A kill without proof is met with "Do you have the meat?", and with `norms` on the request book pays only for a deed held at even odds or more. When a liar is found out, everything held on that person's word alone loses half of its confidence, and what has another root a quarter (`know::Minds::discredit`).

**Two levels of minds.** "Alta thinks Tom stole the bread." is held as Alta's opinion on the visitor's word: evidence `Opinion`, the weakest of all, at most 40%, and it never settles a request. A third level is refused. The variant stands last in the enum, so stored codes stay, and its order is written out by hand, because the order of `Evidence` is its strength.

**Learning** (`repertoire.rs`, `english/learn.rs`). "A crossbow is a kind of bow." gives this one resident a word with a known parent kind; it is theirs, not the town's, and never enters the legend. A question whose first word is unknown but whose thing is readable ("Fancy a drink?") is met with a guess at its meaning; a yes makes a rule of paraphrase, kept for that person, from the line to one the reader already has. After enough use the resident says it too. Others do not pick it up from them yet. The grammar is never changed at run time.

**Trace** (`trace.rs`). The lab's `/why` shows what each stage made of the last line: reader, construction, message, intention, dialogue, source, plan, text.

State on 2026-12-19: every part above is written on `main`, and the whole workspace builds and passes its tests; of the 37 checks of the scenario suites `docs/dialogs/v4-*.txt` 14 fail, and the matrix and the owner's lines have not been run on it. Left out so far: the families of places, news, time, holdings and plans still answer through their older arms (only the canon, the one asked, other people and the requests go through `answers/query.rs`); a word taught is read by the older parser and not by the graph reader; the stock list, the combined tool answers and the answers to "Is that true?" name no ground yet, which the totals of a dialogue suite show; a scene cannot yet kill the boar, so `v4-norms.txt` ends with the claim without proof. Nothing calls `canon_claims::instantiate_person`.

### 22.17 The graph of concepts (wiring, 2026-12-19)

The crate `worldgraph` and the files of `world/` (manual: `world/FORMAT.md`) hold what is true of the kinds of things in the world: what they are, what they are made of, what they do and what people call them. One line in a file adds a concept; no code is needed. Decision 283.

- **Names (C2).** `world/packs/core/game.txt` says which entry each name of the code means. A test holds the tables of `crates/town/src/concepts.rs` to it; three differences are meant: the thing Grain is `wheat` in the files, Stew is its own entry, and a basket is of reed.
- **Switch and view (C3).** `worldgraph` is the 22nd organic switch, off by name only; `crates/town/src/graph_view.rs` shows the town to the graph through the trait `Town`.
- **Messages (C4).** `Ent::Entry(u32)` holds the `key_of` of an entry, written in version 4 of the byte form and refused in versions 2 and 3. An entry that has a name in the legend is always sent as `Kind`.
- **Reader and writer (C5, C6).** With the switch on, a word or a phrase that no reader understood goes to the graph; an entry is said by its word, or described when the speaker has no word, and is read back as the same message.
- **Belief and teaching (C7).** A claim is weighed also by the graph, never raised above today's weight; a taught word may have any entry as its parent, kept as its key.
- **Work questions (C8).** "Who bakes here?", "What do you need to bake bread?" and "Where does flour come from?" are answered from the frames of the files.
- **Numbers (C9).** `Item::base`, `Item::effect` and the room, surface and opening of `things::Kind::info` are read from the files once, into a table; the numbers are the same as before, so no hash moves. The rows of `mcl/dict.rs` are still written by hand and are held to the files by a test.

State on 2026-12-19: written, built and tested (3,308 tests pass in the workspace after repairs; `gate.ps1 -Full` ok); `golden/profile-full.txt` is recorded again because the switch is on in the full profile. `mcl/dict.rs` is still a written table, held to the files by a strict test: 504 of its 631 rows are stated in them and 127 are listed with a reason in `dict_meant.tsv`. The binaries grew by about 480 KB.

### 22.18 Words of talk: one layer that takes them off (design and code, 2026-12-19)

People wrap a question in words that do not change it: "So, what do you do then, mate?" asks what "What do you do?" asks. Before this section each such word was known by hand in several places (the patterns of `intents.txt`, the stripping in `analyze.rs`, the fillers of `recall.rs`), and a word known in one place was unknown in the next. Decision 284.

**The layer.** `crates/lingua/src/english/peel.rs` takes the words of talk off a line and returns the core and a list of marks. The words are in `languages/en/peel.txt`, one wording a row with its conditions; a new word is a new row. At least two words always stay, so "So what?" is left alone. The kinds:

| Kind | Example | What becomes of it |
|---|---|---|
| Open, Address, Tail, Middle | "well,", "mate", "then", "actually" | nothing: the core is read and the mark is kept |
| Soft | "could you tell me", "..., thanks" | the same; the reader of classes takes these off too, with the switch on or off |
| Greet | "Hello, what do you do?" | the greeting is a sentence of its own, said first |
| Again | "What do you do again?" | the resident does not open with "As I said," |
| Tag | "You are a baker, aren't you?" | the statement is a question |
| Often | "usually", "most days" | the event has the aspect `Habit` |

Since 22.22 every row of `peel.txt` has a sort (`filler | focus | time | place | hedge`); only filler and hedge go silently, a focus, time or place word taken off is a reported loss that keeps the reading below a deed.

**What must hold.** I1: noise changes neither the reading nor the answer. I2: social words change how the answer is given, not what it says. I3: a frequency gives the reading of the bare line with `Habit`. I4: a line that is read cleanly without the layer is read the same with it, with two exceptions: a frequency in a question counts, and a tag makes a statement a question.

**Several sentences.** A line of more than one sentence is peeled sentence by sentence (`peel_each`), of noise only: a greeting, a tag or a frequency speaks of its own sentence, so a sentence with one of these stays as typed.

**Order of the readers** (`read.rs`): names, memory questions (a line that is only noise round one is read by its core), references, leads, classes of paraphrase, then the core of the peeled line, then spelling, learned ways of asking, the graph (22.17). The layer runs after everything that reads the whole line as it stands, so it can only fill a gap. `reader_of` names the reader that took a line; `Analysis.marks` holds the marks.

**Stock gaps** (`constructions/answers-1d.ron`). "Out of X" ("We are out of bread.", "I am out of bread.", "The town has run out of bread.") is a row that says the negated Have, with the one who lacks it as agent and an optional place left out; the past ("We ran out of bread.") is the past of the same. "There is no X" is the existential of the chart: a lack with no holder that keeps its place.

**Switch.** `peel` is the 23rd organic switch: off in the default, on in `all()`. With it off the list is not read and nothing else moves.

**Habits** (`answers/own.rs`, `answers/habit.rs`). "What do you usually do?" is the routine of the day, at most two parts of it: "I work at Woldley Farm in the morning. I am at the inn in the evening." A yes-or-no question about a habit of the one asked is answered from the routine (being, going, working, sleeping, eating) or from the trade (making, selling); a no says what they do instead when the routine holds it. Another deed (fighting, carrying, giving) is held by neither source, so no yes and no no is said, only where they work. The legend has no word for the afternoon, so the afternoon is not said. A meal in the routine is said as being there, because the routine does not say what is eaten.

**Who are you.** With the switch on the answer opens with the trade or the workplace, always; the name follows under the old condition, or the refusal to give it. "What is your name?" is as before.

**Measures.** `dialogs --invariance` says a sample of lines bare and in eight groups of wraps and gives one number and one for each group: how many wraps got the answer of the bare line (for "often": another answer that is not blind). `tools/peel-probe` measures the layer alone, without the game. In the lab of talks `/row` prints one row for each line of the player (the line, the reader, the core, the marks, the family, the answer), and the same rows are kept in `rows.tsv`.

**One list of words (K5).** The wrappers of courtesy are the section `[soft]` of `peel.txt`, written out (49 wordings); `intents.txt` has no list of them any more, and its patterns no longer hold "then", "please" and "and what do you do", which other readers take off. The reader of one sentence (`analyze.rs`) asks the list whether the last word is an address. Its own stripping is not removed: it also reads parts of lines, which the layer never sees, and with the switch off it is the only one.

**Classes filled from the world (K6, `classes.rs`).** With the switch `worldgraph` on, `@placen` holds every place of the town and its country and `@goods` everything with a price, beside the words the file writes: "Which way to the tannery?" is then asked as "Where is the tannery?", and a place added to `world/` needs no new row. `@job` stays a written list: the words the lexicon holds for work would add "task" and "toil", so only "craft" and "employment" were added by hand.

**Not done.** A verb the language knows only by its class ("feed") is still asked about. Patterns whose optional words carry a place or a time ("what is for sale [here]") stay as they are.

**Known to lose meaning.** "Just" ("Do you just sell bread?") and "in general" are on the list although they can change a line; the measure will say whether they stay.

The first workspace check on 2026-12-19 found that a complete reading could swallow a greeting or treat a trailing address as part of the question. A recognized wrapper on a question should preserve its core and its greeting. The thresholds and measurements are in `docs/measures/peel-2026-12-19.md`.

### Immediate transaction projection

A total, unit or quantity question about an open offer responds from its fixed lot. When the terms are still valid for those speakers, give the exact total and quantity or an exact integer unit share. A fractional share is worded as the full price of the lot. Preserve the existing offer for later explicit assent. Changing the quantity reuses the quoted unit price only when the old total divides exactly. (Decisions 544 and 546.)

A bare quantity keeps the amount as an information-only move. An outstanding question about a named ware can bind that ware. A unique open quote of the addressed pair can bind its lot. Recheck the quote and stock when delivering a price. Repeating the quoted quantity keeps its exact total, while a changed quantity uses the seller's price for that lot. Ask which item when the reference is missing and bound repeated repair. A separate affirmative acceptance of the live offer can settle.

A direct question about the listener wanting to buy unspecified goods can be selected from a complete, validated move of the language port. It retains the original MCL graph through planning. A prior mention of merchandise supplies no missing lot.

Town can bind a direct commitment to one delivered quote, a request to the addressed lender, a delivery promise to the listener or a work offer to an open request. Each binding permits only its own operation, subject to the live validators. A farewell closes the conversation independently of material permissions. A question about wanting meat leaves ownership unchanged.

The order of the legend TSV defines persisted concept ordinals. Cargo generates the compact Rust entries from those rows at build time. Existing concepts retain their ordinal when new entries are appended. The wire roles Beneficiary and Side retain participant identity through exchange and conflict messages.

The family package classifies an event by concept, polarity, tense, aspect, modality and temporal roles. Town applies this projection to the purchase event inside the listener's desire or to a direct purchase question before selecting the bid policy. The addressee, seller and goods are checked separately. A projection match grants no permission to transfer anything. The visitor deed guard and the diagnostic observer share the same turn reading for the perceived line.

### Graph migration v2 (2026-12-20)

Use the existing LanguagePort listener reading, TurnReadings alternatives and source spans. A move index is local to one alternative in one listener turn. Retain the Message with its operators, participants and unresolved roles through recall and wording. Steal uses the existing event 40. Append its lexical concept after Fight. Older Take records keep their meaning. A partial wording must report loss or decline. Missing or tied readings cannot authorize a deed.

A gift requires a directed request and personal stock. Its transfer shares the ledger operation with a sale but has a distinct receipt. A quoted price of zero alone cannot establish gift intent. Delayed acceptance rechecks the latest answer for that pair and updates only its mark.

The lab compares every available sentence in order. A changed message or count is a difference. Missing projection evidence, links, unresolved slots and scope beyond the available comparison stay unobserved. Truncation still blocks a unique verdict. This diagnostic never supplies authority.

Steal has its own English Handling view and a person source introduced by from. It has no converse and cannot authorize Take. Family ordering is internal. MCL numbers remain stable.

A missing participant inside a report does not invalidate its outer Says node. Keep the report frame so the teller remains in the utterance. A delivered request for the identity of an item supplies a clarification slot to the next reading even if the old projection could not encode the question.

Explicit contrast keeps both moves in source order, linked by But. Each clause owns its own source span. Open references in a report remain local to the reported content. The listener commits a fragment binding only after checking that its plan retains the rebound message.

### 22.19 A line over the length limit (design, 2026-12-20)

The graph readers refuse a line with more than `MAX_WORDS` (24) content words. Until now another reader could still read a part of such a line and the listener answered the part as if it were the whole, with no sign (audit v2, defect D-03). The rule: a line over the limit is not read in part. The analysis has no reading and its `unsupported` span runs from the first byte of content word 25 to the end of the line, so the listener's ordinary repair asks for the line in parts. Words are counted as the graph readers' guards count them (`content_words`): every word of the line except the end mark, function words included. A line of exactly 24 such words reads as before. The limits of the vocative and of the peel reader are their own and stay.

### 22.20 Lines about oneself (design, 2026-12-20)

A visitor says who they are: a name, a trade, where they come from, that they are new, why they came, how they are, kin and friends, age, what they can do and what they plan. A sample of 300 such first lines (seed 1, the inn, profiles `dev-talk` and `full`) got 54 answers with content in `full`; the rest got silence, a bare "I see." or a clarifying question (decision 307).

The reader gives each of these lines one reading or several, with the speaker as agent or owner:
- **Name.** "My name is X", "I am X", "I'm called X", "Call me X", "You can call me X", "People call me X", "The name is X", "Name's X", "X is my name", "My first name is X", "My full name is X Y", "This is X speaking", "It's me, X". A word after "my name is", "I am", "I'm", "call me" or "name's" that the lexicon does not know is a name, written with a capital whatever the typing; a known word ("tired") is not. "Let me introduce myself" and its kin are an opening and read as nothing.
- **The other facts.** Trade ("I am a baker", "I work as a miller", "By trade I am a mason", "I used to be a soldier"); origin ("I come from Varn", "I was born in Varn", "My village is ..."); arrival ("I am new here", "I just arrived", "This is my first day here", "I'm passing through"); purpose ("I'm here to trade", "I came to find work", "I'm looking for X"); state ("I am tired", "I feel sick"); kin and friends ("My brother lives here", "I'm a friend of Mira", "Mira sent me"); age ("I am thirty years old"); skill ("I can build", "I know how to bake"); plan ("I will leave tomorrow", "I plan to stay").
- **Joined lines.** Clauses joined by a comma, "and" or a full stop, and an apposition ("I am Tomas, a carpenter from Varn"), give one reading per fact in their order; a greeting in front is a reading of its own. The 24-word limit (22.19) holds for the whole line.
- **Typing.** "im", "i" and "u" are read as "I'm", "I" and "you"; "my names" as "my name's".
- **An unknown word** that resembles no concept closely is asked about ("What is a surname?", "What do you mean, worried?"), not guessed as another concept.

The test is the suite `docs/dialogs/v4-intro.txt`: the 300 lines, each after a greeting, with the class of answer expected, the fact kept and, for names, trades, origins and joined lines, a question ten minutes later.

### 22.21 The R5 dialogue batch (code, 2026-12-20; R5.1 tests and fixes 2026-12-21; not compiled and tested as a whole)

The construction CLI discovers the bundled chart, composition, question and dialogue grammars at their Rust include sites. Source validation reads the two dialogue fragments as one grammar in runtime order and reports locations in the original fragment. Family and verb data contribute to the source digest. Source validation describes the static grammar and leaves semantic and runtime checks open.

The shortage pilot starts with the existing existential parse. Its typed binding must accept a direct subject noun phrase with a single head and the negative determiner, and at most one supported place complement. The result is a negative Have assertion with an unknown holder. A personal shortage, an ordinary existential, an unsupported complement and a quoted assertion exercise different contracts. The binding is input-only until independent generation proves that wording conveys the holder and place faithfully. Town interprets a shortage as evidence under its existing policy.

- **One standing.** `TurnReadings::standing` (`plan/turn.rs`) is the only rule of read, refused or passed on; `ListenerReading`, `english::graph::standing` and the town's choice read it. A turn of valid shape reads the line; turns of none, any other gap, or a cut search refuse it, and nothing revives a refusal; a `Gap::Conversion` alone (a reading that MCL cannot state without loss) passes the line on with its English reading. A line of 25 or more content words is refused whole at every public entry, with a `Gap::Unsupported` over the words from the 25th (`MAX_WORDS` = 24; tested by reading only).
- **Budgets.** Parse, alternatives and expectation search run under a `SearchBudget` (`grammar`); a cut chart gives `Gap::SearchLimit(range, SearchStop)` and a `Note::Incomplete` with the work done. Defaults are frozen after measurement.
- **Constructions added in data.** Repair requests (`reference::repair_request`: Repeat for "Pardon?", Reword for "I don't follow"); back-references ("About the bread you asked…", "Back to the price…", topic and asker from the construction's slots); task outcome ("What happened to the bread?", `Form::TaskOutcome`); `run-site` ("who runs it" asks for the keeper); a verb overlay in `languages/en/verbs.txt` ("hand" is Give), applied by `build.rs` since 22.22.
- **Noun groups.** A compound subject is one `NounGroup` with a coordinated second head (`and`), plural in agreement and of the earlier person ("Mira and I were"); two uncoordinated subjects stay an error. A mention may carry a quality ("the red one") that tells two of one kind apart, or ask which. On the reading side (decision 310; written in R5.1, untested) "X and Y V" becomes two clauses joined by And; "together" is refused with a typed gap.
- **Families both ways.** `families/binding.rs` rows bind roles for reading and wording alike; "to" and "from" with a place or goods bind Goal and Source and keep the flat place.
- **Learning.** `learn::describe` makes a local name from the namer's own facts and refuses an unneeded, ambiguous, colliding or invented one; `learn::bind` ties a taught question form to a safe family and changes only its filler, never polarity, modality, role order or quantity.
- **Measured and untested.** Measured once, on 1d4e71f5: 4230 of 4333 tests passed; reader, grammar and form coverage was not measured separately. Written and unverified (R5.1): tests for search budget edges, the standing table, partial turns, past and modal tense in short rules, the open participant of a said line, word variants (gotten, lain, learnt, proven) and repair requests. Untested claims: that "See you later!" is read as a farewell again, that "who runs it" gives the keeper (data missing), that "Who asked you?" is answered.

### 22.22 The language package, meaning and speech from rows, and the bridge (2026-12-21; compiles, tests partly red)

**Package.** English is one package of RON files in `languages/en/` (decisions 313 and 314): lexicon and valency (one row per word; the game part keeps only what differs, `check` refuses a repeat), morphology rules, 89 word lists, grammars, catalogue of constructions, formulas (`formulas/ui.ron`: 19 Stock lines and 10 item names), variation (`variation/wording.ron`) and the pinned cases. `manifest.ron` names every file in reading order; order has meaning (the first word of a concept is the one said; of two constructions that tie, the earlier wins). `crates/lingua-compiler` checks it against the MCL legend and emits constant tables and grammar texts, so a core crate reads no file; `ron` and `serde` live there and in the tool `lingua` only. `crates/lingua/build.rs` loads it. The CLI: `validate`, `stats`, `compile`, `words [add]`, `constructions [add]`, `levels`, `features`, `en catalogue|coverage|expect|generate|explain|graph|test|parse` (`generate` reads its wording back; `explain` shows construction and verdict, not the binds; `add` takes `--dry-run`). `lingua-bench --dump forms|tables|lookups` and `--shadow` compare routes. Words of the world packs reach the lexicon through `worldgraph` at run time. `english::pack::load` gives a thread other chart texts (chat lab `/lang DIR`).

**Meaning from rows.** A construction states its meaning in the grammar text; the English adapter (`graph/bind*.rs`) checks roles, classes, events and each capture path against the legend, and a bad recipe keeps the previous grammar. A `means` may stay beside a recipe.

```
meaning  ACT EVENT [neg] [t=past|now|fut|@x a=.. m=..]   act, root event, attributes (t=@x: a captured auxiliary; t=@x? none for plain present)
meaning  ACT @PATH:verb:base|past|any                    the event of any verb naming one (roles fit one valency pattern or the family view)
meaning  ACT graph TEXT                                  an MCL graph with holes
bind     ROLE <- PATH : CLASS[|CLASS] | Ref | Ref(C) | Word(C) | Lot | Anaphor | Back(C) | Coins | Name | Poss [opt]
fixed    ROLE = unknown|speaker|addressee|asked|desc CONCEPT [given]
require  PATH = "a"|"b" [opt]        ignore LABEL...        direction input|output|both|lossy REASON
agree    PATH ~ PATH : FEATS          (sides may be `x|L`: the first path that captures a node)
```

- **Recipes:** 144 in the dialogue grammar, among them 14 any-verb templates (no recipe for modal statements and questions or the agentless passive), the question templates, and six pronoun recipes (`Back(C)` resolves "it" against the newest heard message of the class: `english/port/back.rs`). An event takes the roles its legend signature names (`mcl::edit::takes`), not a closed table. Legend events are appended at the end only, by one owner at a time.
- **Result.** A meaning, no match, a conflict (never the first candidate), an incomplete meaning, or a refusal. One account per listener turn; composition depth 2; clauses under if, quotes, reports and relatives get a non-direct scope.
- **Engine.** `agree` lines are checked by `grammar::broken` (penalty 2; 16 lines in `chart-1.ron`; `slips` reads it). `@NAME[:label][?|*]` nests a construction inside another, inlined as a hidden rule in the same chart; `MAX_NESTING = 2`; cycles, unknown names and `@` in a rule are compile errors with a line. No English construction uses nesting yet.
- **Switches (thread-local).** On: `dialogue::set_message`, `realize::set_from_grammar`, `set_scope_pass`, `graph::bind::set_native`, `composition::set_graph_children` (the chart reads children first; "it" kept by `reference::needs_mentions`). `read::set_graph_first` is on in the game (`Switches::constructions`, set with `peel`; 22.24) and off for a bare engine. Off: `graph::set_turn_account`, `answers::projection::set_native`, `typed_trade` through the port, and `speech::set_implied` (implied defaults; decided on, merged after its Town fixes and pin re-recording; the code default is still off).
- **Speaking.** A row with `direction both|output` is spoken from a message (`constructions::spoken`). `lingua en test --speak-check`: of 137 examples 56 said as written, 12 differently, 1 unfilled, 3 no message, 64 rows without direction. Plural or mass lost in `Ent::Desc` blocks four rows.
- **Variation and Stock.** Greetings, openers, hedges, item synonyms and safe synonyms are data; the idiom sizes `[5,5,5,5,6,2]` are computed and the build fails if they differ. The 19 Stock lines and the item names come from `formulas/ui.ron` through `Answering`.

**Town.** `town`, `phrase`, `talk` and `app-game` reach the language through `lingua::bridge::Tongue: LanguagePort + Plans + Reader + Lines + Words` (the lane traits `Plans`, `Reader`, `Lines`, `Words`, and `Speaking`, `Hearing`, `Answering` beside them), implemented by `english/tongue.rs`. `lingua::tongues` is the one door (`english()`, `english_owned()`, `direct_question`, `graph_read`); `Chat.language` is a `Box<dyn Tongue>`; `Tongue::apply(&Switches)` writes the thread switches (`None` leaves one alone). Neutral modules hold the data types (`say`, `speech_plan`, `acts`, `concepts`, `marks`, `response`, `asked`, `voice`, `turn_parts`, ...). The rule `names-english` of `scripts/check_layers.py`: town, phrase, talk and app-game name no `english` module; app-headless is allowed in a short list of files.

**Limits and open.**
- A new concept needs Rust (the `Concept` enum, `KindOf` rows, `world::Item`, pinned counts); a word of an old concept does not. Zero-Rust trial: a noun and a verb event done in data; a ware, a fifth greeting (`below(4)` in app-headless) and a second wording of one concept (`variation` holds one alternative per primary) not.
- The older reader's 26 shapes stay: removing them turns about 15 pinned tests red, and the turn reading gives another message for the lines they pin. Three recall helpers are gone.
- `default_tongue()` has 93 uses in 39 Town files where no `Chat` or `Ask` reaches; not threaded. `Say::message` and `lossless` stay in `english`.
- Left: 37 recipe rows (grammar labels missing), 16 pronoun recipes, graph-first, the Town reds and pins to re-record, `explain` binds, a public word listing.

### 22.23 A talk that lasts and answers (2026-12-21)

Measured on `main` before the work, in the chat lab (seed 1, the keeper, every switch on): of 161 plain lines a visitor types, 63 got no answer (silence, "I see.", "I don't know.", a question about a word, "Do you want the X?"); of 27 questions about kinds of things, 24; five of six talks of ten lines ended in a leave line, then silence. The rules below repair the causes (decisions 351 to 379; decision 364 is in docs/gameplay.md).

- **Waiting.** While a talk is open a game second is a tenth of a real second. The prompt ("Well?") comes `200 + patience * 2` game seconds after the resident's own question and the closing ("Never mind.") `300 + patience * 3` later (three quarters when hungry); a line being typed holds both. Each line of the visitor shortens the next wait to 92 percent, never under 12 desk seconds.
- **Leaving.** One who serves at their own workplace is not busy to a customer. A resident leaves for work after `8 + patience / 8 + listening / 10` lines, and out of boredom when the listening is under 20 after six lines; open terms of a request hold them. A leave is said with a parting, and a line after it gets a short decline, never silence. A long talk tires by `2 + (100 - sociability) / 25` percent a line, at most eight steps.
- **No answer found** (`answers/fallback.rs`). "Do you want the X?" is asked only of a thing that can be had (the class of the legend and the relations of the dictionary). "I don't know" says what is not known, from the question's own roles ("I don't know where the boar is."). An acknowledgement ("I see.") is said only when nothing else is. A hesitation is said at most once in a turn, drawn from anxiety and neuroticism; stress changes how a line is said, never what it says.
- **A word of the world's files** is read as its entry before the table of words known by class, so it is neither class-only nor unknown and the town does not ask what it is. A line with a finite verb, an auxiliary, a pronoun subject or a question word is never read as "I am speaking of X".
- **Kinds** (`answers/kinds.rs`). A question about a kind, not about one thing of the world, is answered from the graph of 22.17: what it is, whether it is a kind of something, whether it has a quality (`legend <Name> = <dimension>:<value>` of `game.txt`, weight 50 or more), and what it does to what, by one table of relations and legend events (eats, hunts, lives_in, sells, makes, uses, works_at, steals, owns). At most three values; an entry of reality story or belief is said as hearsay. Each answer is a message worded by the writer.
- **What is held answers** (`answers/query.rs`). The beliefs of the one asked and what the visitor said of themself are sources of the one query, for question words and for yes-or-no questions: a deed answers a past question, a state a present one, and a told belief names its teller. With no record role for role, the belief about the person or kind asked after is said, the resident's own sight first. Its own wrong is not offered.
- **The self model** (`answers/selfmodel.rs`) also gives what the resident wants and needs, how it feels, what it fears, whom it likes and trusts, what the routine had it do yesterday, whether the town is safe and what it likes, each from a number or record of the world with the bar the engine uses.
- **The town** (`answers/townmodel.rs`) is a source of the one query too: its name, its places by kind, who works where, who leads, how many live there; "Is there an inn here?" is answered from it.
- **Work** (`answers/offers.rs`). The list of work the town offers (`opportunity::listed`, the board's list) is handed to the talk with the visitor's line. One who seeks work is told the first open offer the resident may tell, with its place and its pay; what the offer says (who needs what, where, the pay, by when, whom to ask) answers the questions that follow.
- **The writer** words every event of the legend that has a verb in the lexicon, says an entry of the world's files as what a thing is ("A wolf is a beast."), and joins up to three fillers of one role ("Wolves hunt sheep and deer.").
- **A question meets a fact** (`answers/query.rs`). A fact has the shape the reader gives its plain sentence. A yes-or-no question is asked of every source and answered with the agreeing record under its own sign; "anything" and "anyone" are open slots; a kind agrees with its parent by the world's files; a question about what one did is answered by any deed. A resident's knowledge of itself is whole (`selfmodel::complete`): "Do you need bread?" with no such need is "No. I need flour.".
- **A statement** (`answers/telling.rs`) is confirmed or corrected when the query can check it, known when the resident holds it, and asked about once when it is a deed with its doer or place untold ("Where did you kill it?"). Only the bare acknowledgement gives way.
- **A follow-up** (`answers/followup.rs`) is answered from the line it follows: a bare question word asks a role of the event last said, "Who told you?" its source, "Tell me more." the next fact about its subject.
- **Shapes read first** (`languages/en/constructions/chart-0*.ron`, `english/graph/shape.rs`, decision 365). A construction row marked `first` reads a line it covers whole before any older reader and carries its meaning in the row; the compiler refuses such a row with no meaning and two that cover one example (`lingua-compiler/src/check/first.rs`). Everyday shapes of talk are added as such rows. A verb that names no event of the legend keeps the act of its sentence and is reported as a word known by class, so a question about it is never taken for a statement.
- **A quality is data** (decision 366). A quality the legend names, with an adjective in the lexicon, is read into the message and said from it with no variant of its own in Rust; its side (good or bad) and its opposite are rows of the dictionary. A new everyday verb or adjective is a row of the legend and a row of the lexicon (decision 372), measured against a list of 681 everyday words kept with the wave's evidence.
- **A line of several parts** (decision 367). A typed line is cut at the ends of its sentences and after a lead-in that reads alone as an act with no content of its own (a greeting, thanks, an agreement, a name called). Each part is read and answered as if typed alone, in at most three parts of reply; a question is answered first, the plain acknowledgement gives way to any other part, and nothing is said twice in a turn.
- **Its own life** (`answers/selfmodel/{habits,daily,kin,day}.rs`, `answers/own.rs`, decision 371). A yes-or-no question about a doing of the one who answers is always answered: yes with the fact (the routine, a skill over the bar, the trade) or a plain no. Its day, hours, meals, likes, friends and household are said from the simulation; friends are the people it likes at or over the bar, told as far as the trust in the asker allows. What it is like (decision 368) comes from one table that pairs a quality of the legend with a number of the person.
- **A statement is weighed like its question** (`answers/statement.rs`, decision 370). What a visitor states about the listener, another person, a place or a kind is put, dry, through the path its question would take: an answer that denies it is the correction, one that agrees is acknowledged as known, and anything else leaves the statement to the other reactions (a value with a good or bad side is thanked or met curtly; a held fact is known; a deed with its doer or place untold is asked about once).
- **A word does not stop the talk** (decision 373). A line that is read is answered whatever word of it the resident lacks: a thing it knows nothing of is not in stock when asked for as a ware and a named don't-know when its place, holder or kind is asked. The question about the word is the reply of last resort, once per word and visitor a day. A word that adds no content is taken off before the reading (the rows of 22.18).
- **A slip of the hand** (decision 374). A line that is not read whole and holds a word nobody knows is tried once more with that word respelled as a known form one slip away (a dropped, added or swapped letter before a changed one); the chart and the meaning choose, and two readings of one rank leave the line as it was. A name, a word of the world's files and a line that reads whole are never respelled.
- **An edge phrase** (decision 375). A line that is not read whole is tried once more without a phrase of place or time at its start or end. When the rest reads whole the phrase becomes the place or the time of the event where the legend allows the role and the line gives none; otherwise it is noted and the rest is answered.
- **A place however named** (`answers/place`, decision 376). A question about a place is answered alike for its kind, its name and a word that points back ("there", "it") at the place last named: the reference is resolved first to the place the resident knows, and one answerer gives the way, the distance, the hours, who works there, who runs it and what can be done there.
- **The source of what was said** (decision 377). "Who told you that?", "How do you know?" and "Did you see it?" ask the basis of the last part the resident said: seen, told by a named teller, its own life, its acquaintance, or common knowledge, which has no teller. A denial is met by standing by the fact with that source, or by saying it is not sure when the fact is hearsay. A line that is read is never met with no reply: a wish and a kind word are answered by their class.
- **The weather and the light** (`answers/time.rs`, decision 378). A statement and its question about the weather or the light read as one event of the impersonal "it", answered from the weather of the day, the season and the part of the day; cold, warm and hot follow from season and weather by one table. A true statement is agreed with and a false one is met with the weather as it is.
- **Going on and why** (decision 379). A request to continue asks for the next thing of the kind just told that the resident holds and has not told in this talk, and with none left it says so; the reproach for a repeated question is never said to it. "Why?" after a reply asks for the reason of that reply. To be told about a place or a thing is at least to be told what it is.

### 22.24 The language as constructions with exchangeable parts (2026-12-22)

A line is read and said by a construction, and a construction is made of parts that can be exchanged. "Nice day.", "Lovely bread." and "Terrible inn!" are one row with a quality and a thing, not three lines. The rules, kept by the compiler of the package where it can keep them:

- **A meaning of its own.** A row says what it means (`meaning`). A row that hands its line to an older reader (`means: "as ..."`) gives the reason in `older`; `lingua-compiler/src/check/parts.rs` refuses one that does not.
- **A slot or a reason.** A row of fixed words only is a formula and says why in `formula` ("Good luck."). Any other row has at least one slot of a type: a noun group, a quality, a place, a time, a number, a verb with its valency.
- **A part is written once.** The files under `parts/`, named by `parts` in the manifest, hold rules and parts for every grammar of the package; a grammar takes the ones it names, directly or through another part. A rule equal to a shared part is refused.
- **A part carries meaning.** `Part(name, alts: [(say, gives)])` pairs each phrase with a concept of the legend. It is emitted as a rule and `gives` lines, and `read: "Part(CLASS)"` puts the concept into the role; when speaking, the first phrase that stands for the concept is said.
- **A noun group is read whole.** `Ref`, `Given`, `Held` and `Anaphor` keep the number, the qualities and the owner of a thing ("my two old knives"; `graph/bind_group.rs`). A quality is any adjective of the lexicon that names one.
- **Both ways.** A row of the chart or of the turns that says `direction: Both` is also what a resident says, whether it names its event, takes any verb of a family, or is a graph (`graph/bind_speak.rs`, `constructions/spoken.rs`). The first row of a message is the one said; other wordings of it are `Input`.
- **First means first.** A turn marked `first` is read before the paraphrase classes and the older readers, as a row of the chart is. The classes of `paraphrase/` give way to such rows; what stays there is spelling (`casual`, `lead`, `words`).
- **Whole beats part.** A reading of an older reader that loses a part of the line on the way to its message gives way to a construction that reads the line whole. A word nobody knows is no gap where the construction is itself written with it ("Who runs the mill?").
- **Constructions read first.** In the game a line goes to the constructions before any older reader, in this order: a row marked `first`; the recipes of the dialogue and the chart, for a line of one clause; things told in a row (`read/joined.rs`: "I sell bread, cheese and ale." is read item by item and joined with `And` or `Or`); reported speech and conditions (`read/reported.rs`); and a line of several parts, whose parts are read alone and put together (`read/composed.rs`). The older readers take what is left, and `lingua en readers FILE` lists for each line who read it in both orders. The town's constructions are always on (decision 386). A question with a wrapper ("I wonder whether the shop is still open.") that one row reads whole is answered as that row says, when it leaves nothing unsaid.
- **An older reader goes when its lines have rows.** Gone since 2026-12-23, with no reply lost in the talks: the readers of recall questions, of the paraphrase classes, of respelled lines and of questions about oneself (`recall`, `class`, `respelled`, `about`). `UKNOWN_READERS_OFF` names others to compare the talks with and without them. `lead` and `worldread` do what no row does, and stay.
- **What is told by the way binds nobody.** A promise or a request inside reported speech is news of what was said, a name told in a line does not block a deed of the same line, and a promise with a part left open is heard and not written down as a duty.
- **A thing the plan has no word for is still understood.** "I have a horse." keeps the horse in its message; the plan of the town gets the event without the thing and does not ask back for a role nobody left open.
- **The cost of a line** follows the constructions that fit it and not the size of the grammar: the chart opens only the productions the next word can start (`crates/grammar/src/chart/first.rs`), and what may come next is still listed whole at the furthest word.
- **"Why?" keeps the question.** It asks for the reason of the last line said: `moves::why_said` keeps the content of that line and puts the question into the message; a borrowed content never keeps the message of the line it came from.
- **The job just told is what is asked about** (decision 388). After an offer of work a question or a promise belongs to it when its thing is the work, the help, what the offer wants, or an "it" nothing else took (`answers/offers.rs`, `asked_of`). What only the giver of the work can say is sent to them. "How many people live here?" asks about the town, wherever it is said.
- **The substitution test.** `lingua en test --swap` exchanges one word of each example for another of its class and reads it again: only that part of the message may change. `lingua-bench --speak-check` says each example back from its message.
- **A question has its answer** (`crates/town/src/answers/unanswered.rs`). A line read whole that no other step answers gets one from its own message: from the skills, the trade, the needs and the routine of the one asked, else an honest no, or a don't-know that names the slot asked for.

### 22.25 General clauses, indefinite words and the short answer (2026-12-24)

- **A general clause carries its meaning** (decision 402). The general statement, question, modal and passive rows of the chart build a message from the clause (`meaning` with the word `clause`); an object takes the role the verb's valency gives it (`graph/bind_object.rs`), for a plain head and for a graph head alike.
- **The verb's valency binds what follows it** (decision 405). A row with the word `clause` gives the act, the tense, the modality (`m=@x` takes both from the modal) and the negation. It does not list what may follow the verb: `graph/bind_clause.rs` reads the phrases and `graph/bind_valency.rs` gives each a role, as a complement of one valency pattern of the verb (a noun group, a second one, a phrase with its preposition, a particle: "talk to him about it", "tell her the news", "come back") or as an adjunct any verb takes (a place, a time, a duration, the one a thing is made for). An adverb the function words mark `stance` ("still", "already", "else") and one marked `degree` before an adjective have no place in the message and are dropped; the person of a pronoun, the modality of a modal and what a question word asks for are features too, never words in Rust. "Long" after a verb is how long (`time:Duration`, and in a question `amount:asked`). A question word in front fills the role its gap leaves ("Who can I trust?": the one trusted is asked). In a passive the one after "by" is the doer; the subject of "be" is its theme, and "be back" is "come back". A verb with no event whose noun is a relation is the having of it ("trust him"); a person believed is what they told. A phrase that is none of these refuses the reading, so nothing is guessed; so does a bare number ("Will you take five?"), a habit ("every day"), a preposition the table of families keeps from the role (one buys from a person, not from an inn) and a line cut short ("Give me"). `graph/by_recipe.rs` then sets the act of the speaker's own deed under a modal and the place "here" or "there" stands for, and leaves a line to the older readers when the listener does not know a concept of it. The `means` of a row (`graph/means.rs`, the older clause reader) is asked only where the clause refuses; it goes when the clause reads what is left to it: "shall" and "would", a verb with "to", "home" and "tonight", the quality after "feel", "What is that house?", "What happened yesterday?", an amount or a phrase with "for" or "from" that the verb has no pattern for, two phrases of place after a motion, "often", and what a line cut short lacks. A quality in a degree is the quality with the degree on it, `Better` or `Best`, and its `of` is what it is measured by ("bigger than the shop": `D Big q:Better of:Shop`; "the oldest": `D Old q:Best`; "how big": `D Big of:asked`); the degree is the form of the word, or "more" and "most". A thing with an owner points to it by `of` in any role ("the mayor's name"). A clause or a deed after the verb is a phrase `Told` (`graph/bind_told.rs`): with a subject it is read alone, as a line; a deed with none, and a question within the clause, is bound by its own verb over the nodes of the line (`graph/bind_inner.rs`), with the doer, tense and modality set there. It stands as a complement of the kind the valency names (`That`, `ToInf`, `Ing`, `BareInf`); the doer of the deed is the person named before it, else the subject. Knowing, believing, wanting and what another one said become the operators of the legend; an infinitive the verb has no place for is what the deed is for (`SoThat`). A condition before or after its clause and two deeds joined by "and" are two lines read alone, and so are clauses in the order of their times; the row names the operator (`halves op=if|and|before|after|because`): "since" is `After` with what has been so, and `Because` with what is or will be done ("I will help you since you asked"). A clause with "when" or "once" beside a main clause, before or after it, is its time (`After`), never a question. A question within a clause ("I know where it is") leaves what it asks unknown. What the line leaves to the talk is unknown too (`graph/bind_open.rs`): a bare auxiliary is `Do theme:unknown` ("Who does?"), a thought left open is that something is so (`Believes` over `Be theme:unknown quality:asked`: "What do you think?"). A passive with no doer has `agent:unknown`, under a modal as well. "Which axe", "what kind of bread" ask one of a kind: `Rel` of `Be theme:X quality:asked` and the clause about X. What is one's own or belongs to one is `Belong theme recipient` ("mine", "whose is it"). Time left, like the time a thing takes, is `Have agent:unknown theme:Duration amount:asked`, with `until:X`. "All of you" is `D Person q:Plural of:addressee`; a wish may hold a quality with no verb ("I want it dead"). Not bound here: "since" with a time, and a degree of a deed ("the most"), for which the legend has no role. A row written for one line is a formula with its reason; a row the general clause reads is deleted.
- **Days and places as people say them** (decision 406). A past day is said by its distance: "today", "yesterday", then "two days ago" to "seven days ago" (`Time::Ago`, worded and read), and only further back by its number. A resident's news to another resident says the day by the same words as an answer to the visitor. A place that is only "a place near X" is said and read as "near X"; the town of the talk is "in town". A part of the day or the weather with a quality takes "it" ("It is a fine evening."). After an opener only "I" and names keep their capital.
- **Indefinite words are a class.** `someone`, `anything`, `everybody`, `nobody` and their kin are `PRON` with the features `indef`, `all` or `none` and `person` or `thing` (`function/classes.ron`); no Rust word list names them, and "nobody" denies the event.
- **Two clauses.** A trailing condition is read as the fronted one, "I promise ..." as a promise of its clause, "but" after a comma as a mark.
- **The short answer** (decision 394). `Lines::short_answer` gives the one part of a sure statement that the question did not give ("A farmer.", "Baskets, candles and cups.", "Yes."); for a question about a deed the verb stays ("Worked at Sarner Goods."). The town decides who speaks so.
- **No word decides in Rust** (decision 414). The person of a pronoun, the modality of a modal, the stance and the degree of an adverb are features of the function classes (`function/classes.ron`); a connective's operator is named by its row; an inner clause is bound as a message, never composed as text and read again. `en validate` fails on a feature no class declares.
- **State (2026-12-24).** The general clause reads statements, questions, degree ("How big is this town?"), an owner in any role, a clause as complement, purpose and two clauses joined; of 42 yardstick sentences 33 give the right message. Of the constructions' examples 2,798 are read and 31 are not. About thirty tests of a word are still in `graph/**` (pronouns, prepositions, `means`, `verdict`, `wish`) and go the same way; "Maybe." and "soon" have no reading; "manage" has no verb entry.
- **Names and hearsay inside a sentence** (decisions 439, 442). A capital inside a sentence marks a name: beside a sure name a word of the lexicon reads first as the name's other half ("I helped Win Haskley today."), and at the head of a sentence the word of the lexicon stays first (`graph/classes.rs`). "I heard that A insulted B at the mill yesterday." keeps the deed of its clause under the certainty heard (`read/reported.rs`). The graph of the world is asked about the name of a thing only, never about a phrase with a word of the grammar in it, and "ago" is a function word: "... at Sarner Goods two days ago" keeps its place and its day (`worldread.rs`).
- **A line heard with gaps** (decision 438). `clarify::wording` asks about the hearing ("Pardon?", "The bakery, you said?") when the line holds lost words and the word in question is one the language holds; a word it lacks is still asked about by itself.
- **Doubt over a clause, and a formula** (decisions 445, 448). "I do not know if", "I have no idea whether", "No idea if", "I am not sure if", "Not sure whether" and "I am not certain if" give the clause after them under the certainty of not knowing (`analyze/sentences.rs`); `reported::condition` and the binder of two halves (`graph/bind_told.rs`) leave such a line alone, since "if" after a word of asking or after being sure says of what and is no condition. A line that is a formula ("Hello.", "Thanks.") is never a name said alone (`graph/classes.rs::named_alone`).
- **The last reading of a clause** (decision 450). When no reader reads a line whole, `graph/bind_loose.rs` lets the binder leave out one or two phrases beside the deed and `read/reading.rs` takes the reading at confidence 60 at most. The feature `limits` (`function/classes.ron`) marks the words that forbid it. "never" carries `none` and denies its deed, "last week" and "last night" are times, "how" before a clause asks by what means, and how much a thing is done ("a lot", "very much", the rule `Extent`) has no place in the message.
- **Everyday words** (decision 451). `lexicon/words-1.ron` to `words-3.ron`, the end of the legend and `world/packs/core/concepts/94-everyday.txt` and `95-everyday-more.txt` hold them; `constructions/sentences-asked.ron` holds only the builds of talk that go beyond the plain clause ("Is there anyone you don't like?", "What are you going to sell?"). Company is no build: section 22.26.
- **Concepts.** `Threaten` (event), `Lair` and `End` are new; a new thing, place or person of the legend needs a reader concept, an event does not.

### 22.26 A rule, never a case (2026-12-25, decisions 454 to 457)

- **Why.** Of 595 fresh lines 120 had no reading and 56 a reading with a hole: 42 fitted no construction, 43 fitted one and got no meaning, 33 held a word not placed, 20 a pronoun not settled. The constructions that fix the content words of one sentence, and the repairs tuned to the measured lines, did not carry over to new lines.
- **Roles any deed takes** (decision 455). `mcl/valid.rs` allows `side`, `instrument`, `beneficiary`, `purpose` and `cause` on every event, with time, place and until (`english::any_deed`). `graph/bind_valency.rs` binds a phrase the verb's valency does not list by its preposition (the lists `ADJUNCT_COMPANY`, `ADJUNCT_FOR`, `ADJUNCT_CAUSE` of `function/lists-2.ron`) and the class of its thing: a person after "with" is company, a thing the tool; a person after "for" the one it is done for, a thing what it is for. No legend row lists these roles.
- **Around a clause** (decision 456). `analyze.rs` takes the first word of a line for a name only when the talk knows the name; `peel.rs` takes openers, closers, tags and words of address off every clause by the rows of `discourse/peel.ron` (the switch `peel_enabled` no longer gates it in `read/composed.rs`); an adverb that no pattern of the verb takes as its particle and that neither limits nor denies is left out of the claim (`bind_valency.rs::unsaid`). "Sorry" with a thing, a deed or a clause is one construction of apology.
- **Agreement before a clause.** `read/parts.rs::lead_in` reads an acceptance or a refusal with a clause after the comma as two parts ("Fine, I'll take two."); a tail that only strengthens it adds nothing ("Yes, exactly."). Doubt of what was said ("Are you sure?", "Really?") and the question for its source ("How do you know?", "Did you see it yourself?") are two constructions (`constructions/turns-source.ron`).
- **Noun groups.** Words that only say how much (the class `QUANT`, the list `GROUP_AMOUNTS`), a closing "else", "one of the ...", "each other" and "the others" are read by `graph/bind_thing.rs` from the lists of `function/lists-2.ron`.
- **Verbs of two words.** A valency pattern may name its own event (`concept:` in `valency/verbs-*.ron`, checked by the compiler against the legend): "give up" is `Stop`, "run out of" `Lack`, "come back" `Return`, "look after" `Protect`, "make up with" `Reconcile`. The complements `PpOver`, `PpOf`, `PpAfter` and `PpLike` exist.
- **Pointing back** (decision 457). `reference/record.rs` keeps the records of a talk by kind (the last question or request of the speaker is `Kind::Asked`), `reference/resolve.rs` gives a pronoun the newest record of its kind, `reference/fragment.rs` reads a part of a sentence as the last question or request with that part replaced and marks a correction (`Content::replaces`). A line leaves its records whether or not a clause of it is read: `reference::note_people` finds the people it names (a full name, a first name, a possessive) and `graph/named.rs::named_things` the noun groups the chart finds; the sentences of one line are recorded one after another (`reference::note_sentence`), and an opener that names a topic ("Speaking of Fana, ...", the section `topic` of `discourse/peel.ron`) leaves it as the newest record.
- **Short wordings.** A denial that fills the asked role with nobody, nothing, nowhere or never is said in one word (`constructions/simple/short.rs`); the plural of a word made of two comes from its last part (`morph.rs`).
- **State (2026-12-25).** Written, read and compiled (a release build of the headless engine); not tested. Of the verbs without an event 151 got one, of the adjectives 7; 26 nouns got an entry of the world; every `concept:` of the valency rows and of the 1,080 lexicon words that name one is a row of the legend of the right class (checked by script). To be measured on the 197 held-out lines, which no repair of this round was written from. Open: an entry of the world cannot have an owner in a message (`Ent::Entry` has no `of`), so "my window" needs a legend noun (`Window`, `Floor`, `Fence`, `Gate` were added for that) until the format carries it; a predicate of several words after "be" ("be in charge of") has no complement kind in the valency format; a noun group with an infinitive ("something to drink") cannot be held, since a description takes only entities; a third-person owner of a noun group is left unknown ("her cart").

### 22.27 What a listener holds, and what it catches (2026-12-25, decisions 489 and 495)

A short question for other or more news uses the same notice request as “Anything else?” after a report. A request to repeat remains a separate act. The next-item request uses the conversation's delivered news, and an exhausted list gives an honest reply.

A held answer must fill the role requested in the current clause with a referent of the expected kind. A who question accepts a known person or a personal role. A where question accepts a place. A written name can be used when the world identifies a unique referent of that kind. The ranking of evidence happens after the kind check. An unresolved filler remains open.

A binary contrast may keep a canonical conjunction in the message while presenting its clauses in reading order. An explicit “but” and a unique marker of negation can identify which child is denied when exactly one child is negative. The recovered children keep their own roles, source spans and polarity. When the markers leave an ambiguous assignment, the existing joined reading stays available.

Like, love, dislike and hate keep separate events. The event may name a person, a thing or an activity, and retains the time and sign of the clause. Saying that a person does not hate someone leaves affection undecided. A strong preference does not establish a relationship or how anyone else feels. Love and dislike have appended rows so earlier concept numbers keep their meanings.

A pair of copular clauses can bind the second clause's “there” to the first clause's place when their independently read meanings verify the joined reading. A bare nominal reply can fill one open role of the addressed question, retaining the supplied word and switching speaker perspective. Further clauses and ambiguous replies keep their own reading.

A marked focus modifier keeps its original span even when the main construction reads without a slower pass. Under strict reading, an understood question with a missing filler keeps its question act and failure information. The explicitly loose pass retains its independent result.

- **Invariant I1: a word the language holds is never asked about.** `clarify.rs::held` is the one test: a form of the lexicon or of the general table, a word of the grammar or of talk, a name by its capital. A question that would name such a word asks for what was not caught, or gives way to a short line; a denial still names the thing ("I don't have saddles."). A word known only by its class is read as its concept and raises no question.
- **Short lines.** "Sorry?", "I lost you there.", "How do you mean?", "I don't follow.", "What do you mean by that?": none names a word or a part, and none is said twice running by one resident (`Conv.manner.short`).
- **One rule for the capital after an opener** (`lead.rs::lower_first`): only a common word loses it; "I" and names keep it.
- **Given.** "these", "those" and the possessives mark a thing as given, as "the" does, so that "those apples" is not the kind.
- **A partial reading** (`salvage`, decision 495). Of a line with no turn and no reading `partial.rs` gives in `ListenerHints.partial` the concepts and qualities of its words, the names, whether it asks and whom it is about. No role is guessed and no message is made. `town/src/salvage.rs` answers from it with an answer that exists (a quality or the trade of the one asked, a named place or person, a good in stock), said as thought, and never does a deed.
- **Rows.** `constructions/people-talk.ron`: "Are you two friends?" has the listener as its theme and the other in the role `side`, unknown when not named. `constructions/orders-talk.ron`: a measure and a good is the good ("A cup of your ale, please."), and coins handed over ("Here are the coins."). "And?" after news asks for more.

### 22.28 What the reader keeps, and what it costs (2026-12-25, decision 498; packets V1 and V2 done)

- **Measured (2026-12-25, `talk/nt` at `fe1aa167`, stack samples of a town of 30 people for three days).** With organic speech 91 to 92 percent of the processor time of a simulated town is `english::read::analyze`: 48 to 53 percent the listeners reading a resident's line, 23 to 27 percent the composer reading its own wordings back (`realize::wording::dress`), 11 percent the learning of words (`town::speech::Chat::concepts_heard`), 5 percent the topic of a candidate line (`town::motive::candidates::about`). A line said costs 100 to 150 ms. In those three days the reader is called more than 8,000 times on 1,458 different texts.
- **The rule.** Nothing but the time may depend on what is kept. A step whose result depends only on its input is computed once for that input on a thread (`lingua::kept::kept`): the key is the whole input, the arguments with the grammar and every switch the step reads. The chart already works so: `graph/noted.rs` keeps the last searches by grammar and tokens and debits a kept answer as the search itself was debited.
- **Settings.** `lingua::kept::Keeping`: `Off`, `On` (the default) and `Checked`, where every answer from a store is computed again and a difference stops the run. A thread starts from the environment variable `UKNOWN_KEPT` (`off`, `checked`). A store is bounded, emptied when full, in no hash and no save.
- **What a listener's vocabulary decides.** The reader asks whether the listener knows a concept in five places, one concept at a time (`read.rs::known`, `analyze.rs::make_word`, `frame.rs::message_known`, `partial.rs`, `moves/lookup.rs`). A reading could therefore serve another listener who gives the same answers to the questions that were asked, when the rest of the context is equal. Measured and not built: of 1,978 readings by listeners in two days of a town 1,962 differ by text and whole context, and 1,959 still differ with the vocabulary left out of the key (4,817, 4,698 and 4,686 in five days). The context differs, not the vocabulary, so a key of that kind would hit sixteen times in two thousand.
- **The yardstick.** `lingua-bench --read-lines FILE` prints the whole analysis of every line under three listeners; two builds must print the same bytes. A town of each standing seed must keep its state hash, and every talk of `docs/dialogs/all.txt` its replies.
- **State (2026-12-25, branch `perf/checks`).** Kept by their whole input, each through `lingua::kept` or the chart's own memory: the chart searches by grammar and tokens, first-only and with all derivations, in an ordered store of a thousand (`graph/noted.rs`; a search read for its parses alone lists nothing else, and a rule predicted twice at one set is only counted); the classes of a line and of a word (`graph/classes`); inside one reading, a wording and its parts read once (`read/call.rs`, the key holds the loose pass and the clause depth); the cuttings of a line by its words and the world-graph switch (`segment/assemble.rs`); the tokens of a text (`token.rs`). Made cheaper outright: a name is found by an index (`frame::is_name`), a join that was refused is not tried again, words are found by indices in the lexicon, the general table and the intents, the spelling repair runs only when its result is used, the chart's buffers are reused and derivations are made only when asked for. Measured on the branch, one run each: two days of a town of seeds 1 to 5 take 9.3 to 12.2 processor seconds (47.8 to 63.5 before), twenty days of seed 1 62.2 (411.8), the corpus of 3,846 lines 35.9 (135.3); all six state hashes and every byte of the readings equal, with the kept results on and with them checked. The reader is still 78 percent of a town run, now of a run four and a half to six and a half times shorter.
- **Measured and left.** A store of what the composer reads back (`realize::wording::dress`) was built and taken out: on the reader above it saved 4.3 percent, and a whole key needed every setting of the reader and the frame of the last utterance. The topic of a candidate line and the learning of words hardly repeat (287 of 287 and 704 of 712 different in two days). Lowering a parse (`graph/bind::lower`) is not kept: a store of it hit 68 percent of 36 thousand calls and moved no time. Building `lingua` and `grammar` fully optimized in the test profile saved 11 percent of the quick tests of `town` for four more minutes of building, and is not done.
- **A search lists what is asked for (2026-12-26, epic #210).** A look at the shapes read first lists the tied derivations of those shapes alone (`grammar::parse_alternatives_where`), a search for parses opens no production that needs a word or a length the rest of the line has not (`chart/first.rs::Needs`), and a row that only a pause sets apart is not looked for in a line without one (`graph/shape.rs`). Measured once, side by side: two days of a town of 30 people take 11.9 processor seconds, 29.0 without these.
- **Open, for the owner.** The cache `READ` of `graph/bind_told.rs` outlives a reading with a key that lacks the loose pass and three depths, so a reading can depend on what was read before it. With a whole key one reading of the corpus of 3,846 moves (line 3646, "Hed Cordham told me that Heta Venn give Bedre Harlley meat ...", gains the reading of the telling), so by decision 498 the repair is proposed, not made; with it, lowering a parse would be a function of its input. `constructions::introduced::by_clauses` is 12 percent of a reading and could be skipped for lines without a name word, but that is not proved exact for every line.

### 22.29 Parts, edges and clauses (2026-12-26, decisions 514 and 515, epic #210)

A preference with *would rather* puts the bare deed under Wants in a statement or a question. Any reporting or condition keeps its scope. The compatibility adapter keeps a determined or counted duration noun in the theme when the event accepts one. A bare duration measuring an action stays in the time role. (Decisions 542 and 543.)

- **Groups are made of parts.** The verb group is one part of every clause and question: a modal, a deed gone by, one under way, one that goes on till now. The noun group carries whose a thing is ("a friend of yours"), a measure, "a small one", a house by its family, and prepositions of more than one word. The rows are in `constructions/chart-*.ron`; a new sentence shape is a new part, not a new sentence.
- **The edge of a line.** A lead, an opening, a tag ("do you think?"), an answer offered, one named again and a topic named first are rows of the chart (`chart-2b.ron`), set apart by the pause. What such a piece leaves out is a mark of the analysis (`graph/bind_edge.rs`). An empty "it" (weather, hour, a deed) is bound to nothing.
- **Joined parts.** A clause, a verb phrase, a noun group and a phrase are joined by "and" and "or" as operators of the message.
- **A phrase without a role** is left out of the clause and told so, and a noun that is kept loses only its quality. A phrase that carries what is asked is never left out.
- **A line taken by its clauses** (`read/clause.rs`). Where no reader takes the whole line it is cut at its marks and joining words, each piece is read as a line of its own, and the best piece stands for the line, at most as a guess, with the rest marked unread. Thanks, sorry, a greeting and a farewell stand beside it. A piece in a condition, in a denial, or one that is no harmless act is never taken; nor is one that asks of another time than the line did. A piece is read again only when it is shorter than its line.

