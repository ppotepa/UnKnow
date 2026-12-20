# Lingua

Lingua compiles between English and meaning, in both directions. Memory, listening and town behaviour: [overmind.md](overmind.md). World, graphics, interface: [gameplay.md](gameplay.md).

## Purpose and boundary

Three things stay apart: **MCL** (the notation of meaning, independent of any language), **lingua** (text to MCL and back) and **a language** (data and rules for one language, English first).

```
mind --MCL--> composer --> English text --> the air --> each listener's reader --> MCL --> that listener's mind
```

- **The model never decides.** Lingua words a plan and reads a typed line. Outcomes, facts and memory belong to the engine ([FOUNDATION](FOUNDATION.md#rules)). A reading never authorises a deed: the listener binds it against its own context and the validators decide ([Turn path](#turn-path)).
- **Text is the source of truth between people.** A listener gets the words and reads them again. The MCL a speaker emitted goes to the chronicle only (decisions 44, 45).
- **Whatever the composer says, the reader must read back as the same MCL**, or villagers misunderstand each other through a fault of the software ([Round-trip gate](#round-trip-gate)).

## Crates and code

| Crate | Holds |
|---|---|
| `crates/lingua` | `mcl/` (message, legend, forms, context, answer, dictionary, profile, ladders), `english/` (the English module), `plan/` (the port and turn types), `acts.rs`, `concepts.rs` (English acts and concepts with total maps onto MCL) |
| `crates/grammar` | A language-free grammar engine: a compiler of a text description and an Earley chart with integer penalties |
| `crates/worldgraph` | The graph of the world's concepts, from `world/` (manual `world/FORMAT.md`). Lingua uses it as the last reader and as a word for an entry (`english/worldread.rs`) |
| `crates/lingua-bench` | Corpus reports in `golden/bench/`; `--check` prints each differing line |

The game's boundary is `plan::LanguagePort` (`crates/lingua/src/plan/mod.rs`): `read`, `read_direct`, `read_turn`, `read_listener`, `word`, `word_in_turn`, `word_turn`, `led`, `clarify`, `unmodelled_goods`. `english::port::English` implements it. `plan::Language` states the abstract trait of a language module; only the test `EchoLanguage` implements it. `english::LanguageEngine` (`analyze`, `realize`) is the older door the town still uses beside the port.

## MCL

### Channels

| Channel | Holds | Made by |
|---|---|---|
| L0, the legend | Closed vocabularies: acts, concepts with the roles they take and need, attributes, operators; one version | Fixed per build; `languages/mcl-legend.tsv` |
| L1, the context | At most 64 numbered records for one decision of one mind (`mcl/context.rs`) | The engine |
| L2, the answer | At most 12 operations that point at records by number (`mcl/answer.rs`) | The mind |

The context fingerprint hashes its records sorted by content, so order changes nothing. References are ids, never positions.

### Message

A header and a table of at most 32 nodes, depth at most 6, at most 4 names. One meaning has one form; knowing less is the same shape with vaguer parts, and blurring never adds; the act stands apart from the proposition (what was said is not thereby so); a part may be marked not understood (`Nx`, with its byte span).

**Acts (37, `mcl::Act`).**

| Group | Acts |
|---|---|
| Social | Greet, Farewell, Thank, Apologise, Introduce, Praise, Comfort, Tease, Insult, Exclaim |
| Information | Assert, Report (proposition under `Says`), Confirm, Deny, Correct, Warn, Announce, Doubt |
| Questions | AskWh (one role marked `asked`), AskIf, Clarify |
| Directive | Request, Order, Permit, Forbid, Advise, Invite, Dismiss, Threaten, Insist |
| Commissive | Offer, Promise, Propose, Accept, Refuse, Cancel |
| Meta | NotUnderstood |

Every act has a certainty (Sure, Think, Heard, Guess, DontKnow) and a source (Saw, Did, Told(entity), Inferred, Rumour, None, Legend). A tag question is AskIf with certainty Guess. The sincerity of a deceit (`town::admit::Intent`) rides beside the `say`, not in the message.

**Roles (17, canonical order):** agent, patient, theme, recipient, source, goal, place, time, instrument, cause, purpose, amount, quality, topic, until, beneficiary, side. `topic` holds a proposition; `Know`, `Remember`, `Ask`, `Tell`, `Talk`, `Hear`, `Say`, `Fight`, `Attack` and `Quarrel` may hold a person or thing, `Happen` and `Talk` the asked or unknown, `Say` the asked (`mcl/valid.rs`, decision 55). `until` holds a time node. `time` and `place` may be added to any event. A role appears once per event.

**Attributes of an event:** tense Past, Now, Future (with a day relative to today, `t:past@-1`); aspect State, Ongoing, Done, Habit, DoneOngoing; `neg` (the event's own, not the operator `Not`); modality None, May, Can, Must, Should, Intend.

**Operators:** `Not`; `And`, `Or` (2 to 4, sorted in canonical form); `If` (Open, Unlikely, Counter: condition, consequence); `Because` (effect, cause); `SoThat` (action, purpose); `Before`, `After`, `While` (the first argument of After and While is the later event); `Says`, `Believes`, `Knows`, `Wants`, `AsksWhether`, `AsksFor(role)`, `Wishes`, `Causes` (holder, then proposition); `Rel` (main, relative), `Although` (fact, fact against it), `Result` (cause, result), `InCase`, `AsIf`. An operator carries no tense.

**Entities**, most to least known: a record of the context (`#n`); a world id (`P`, `L`, `T`); a description (`D concept` with an amount, up to three qualities, a holder `of:`, and `given` when the hearer is expected to know it); a kind (`K`, "dragons"); a canon entry (`C n`); a graph entry (`Ent::Entry`, sent as `K` when the legend names it); `name:k` (the k-th of the message's names); `speaker`; `addressee`; `unknown`; `asked`. A number is a node (`Nu 3`, `Nu 3c` for coins).

- A bare plural is the quality `Plural` on a description. "Something", "anyone" and kin are a description of `Thing` or `Person` that is not `given`, with no count and no `Plural`. Frequency is the time role holding `D Often` or `D Daily`.
- Ladders of knowing less (`mcl/ladder.rs`, `rungs.rs`): name or id, then description by trade or kind, then "a person", then unknown; likewise for place, thing, time, amount, event and source.
- `Gist::of` (`mcl/gist.rs`) reads a message as who, to whom, what, where, when and how held. It is derived and never the source of a claim: a claim is equal and hashed by its message's canonical bytes. `compare.rs` covers, merges and contradicts messages; `edit.rs` builds and edits them.

### Legend

`languages/mcl-legend.tsv`: a header (`concept class signature joins legend version 2`) and a row per concept, compiled by `crates/lingua/build.rs` into `mcl/table.rs`; a mistake stops the build with file and line. 357 concepts in 13 classes (things 82, events 75, qualities 70, times 27, places 27, trades 17, persons 16, feelings 16, skills 6, needs 6, animals 6, materials 5, relations 4).

- A signature lists the roles an event needs and, in brackets, those it may take; `a|b` needs one of two.
- `joins` lists the codes the concept stands for: English concept, engine verb or deed, kind of thing, place, trade, feeling. A verb is held in memory only if the world makes it (a deed, a speech act or a state): decision 58.
- Append only: a row keeps its ordinal, which is persisted. The byte form carries `VERSION` 2.
- Adding a concept, in order: the row; the English concept in `concepts.rs` (`Concept::MORE`, with its `mcl()` row) or the quality in `english/mod.rs`; its spelling in `english/lexicon.rs` (the composer writes from it, the reader reads back from it); the reader's shapes (`roles.rs`, `read.rs`); a test that spells and reads it.
- `Concept::ALL` (115) is frozen: the town draws a villager's vocabulary from it, so a longer list would move every draw and hash. `Concept::MORE` (151) holds the others. A concept outside `ALL` is understood always; one inside needs the listener's vocabulary. Natives know and say every concept.

### Text and byte forms

Text (`mcl/text.rs`), one line, total in both directions; the tag `mcl1` names the grammar, not the legend version:

```
mcl1 Assert sp:speaker ad:addressee c:Sure s:Did | n0 Ev Eat agent:n1 theme:n2 t:past@-1 a:done | n1 En speaker | n2 En D Bread
```

Header: act, `sp:`, `ad:`, `c:`, `s:` (speaker, addressee and `Told` take a simple entity). Then nodes `nK Ev|Op|En|Nu|Nx ...` and ` | names A,B`. Operators are spelled `If.open`, `If.unlikely`, `If.counter`, `AsksFor.place`. An event writes roles in canonical order, then `t:`, `a:`, `m:`, `neg`; the parser accepts any order.

Canonical form (`mcl/canon.rs`): nodes numbered by a walk from the root, an event's roles in role order, an operator's arguments in order, `And` and `Or` arguments sorted by their own canonical text; a node reached twice keeps its first number.

Byte form (`mcl/bytes.rs`): little-endian; version (2 bytes), act, certainty, source, speaker, addressee, node count, tagged nodes, numbers as 7-bit varints. A message with a kind, a canon entry or the source `Legend` is version 3, one with a graph entry version 4, every other version 2 (no fingerprint moves); all are read. Operators `Rel` to `Causes` have codes 32 to 38 (`AsksFor` and its roles keep 16 to 31, `AsksFor(Side)` is 39); `DoneOngoing` is aspect code 5. An invalid byte string is refused.

Validity (`mcl/valid.rs`): every node is reached from the root, no cycles; an event has the roles its signature needs (a needed role may be `unknown` or `asked`); only AskWh holds `asked`, exactly one; a role holds a node of a class its signature allows; a name is one to three capitalised words, at most 32 bytes (`good_name`). `languages/mcl-examples.txt` holds worked examples, checked by `scripts/mcl-check.py`.

### Context and answer

Records (`mcl::context::Record`, 13): `self`, `facing`, `near`, `thing`, `place`, `heard` (a line as the reader gave it, with clarity), `memory` (proposition, source, sureness, day), `relation` (eight parts), `open` (offer, request, question, promise, pledge, loan), `need`, `feeling`, `now`, `candidate`. What the town gives each decision is in overmind.md.

Operations (`mcl::answer::Operation`): `Say` (to a record or all near, a message, manner, delay), `Silent` (with a reason), `Hold` (at most 1 minute), `Believe`, `Doubt`, `Remember`, `Relate`, `Feel`, `Intend`, `Deed` (give, pay, sell, lend, take, store, use, practise, wound), `Promise`, `Pledge`, `Cancel`, `Leave`, `End`. Manner is how a mind speaks, never what is meant: register (plain, warm, curt, polite), brevity 0 to 3, broken, cut off. A mind proposes, the engine disposes.

### Dictionary of concepts

`mcl/dict.rs`: a constant table over every legend row, with a `KindOf` and a sorted list of relations from a closed set: `KindOf`, `UnitOf`, `MadeFrom`, `SoldBy`, `MadeAt`, `FoundAt`, `UsedFor`, `Eases` (a need), `Opposite`. Functions: `relations`, `related`, `inverse`, `is_a`, `ladder_parent`, `neighbors(concept, hops)`. A test holds it to the files of `world/`; rows meant and not stated there are listed with a reason in `mcl/dict_meant.tsv`. The graph reader, `learn.rs`, `worldread.rs` and the town's recall and interest read it.

## Reading a line

`english::read::analyze` (through `Engine::analyze`) reads typed text into an `Analysis`: readings with act, content and confidence; unknown and class-only spans; missing roles; an unsupported span; an ambiguous reference; peel marks; and a `Sequence` (a message per sentence, and choices between readings with the feature that tells them apart; a tie within 8 is asked as `Repair::Ambiguous`).

### Readers and their order

`read.rs` asks in order: names; questions about a talk (`recall.rs`); references to the context (`reference.rs`); leads (`lead.rs`); paraphrase classes; the core of the peeled line; spelling; learned ways of asking (`learn.rs`); the chart reader ([Chart reader](#chart-reader)); the graph of the world (`worldread.rs`). The peel layer runs after every reader that takes the whole line, so it only fills a gap. `reader_of` names the reader that took a line.

- Tokens (`token.rs`): words, numbers, contractions expanded, emoticons as cues, multi-word entries joined ("notice board"). Forms (`morph.rs`, `irregular.rs`): rules plus listed irregulars; an unknown word is reported, never guessed.
- Clauses (`segment.rs`, `chunk.rs`): a line cut into clauses with span, linking word, head clause and verb group, read back from the composer's own tables. Roles (`roles.rs`, `frames.rs`): valency gives each complement's role and, in a question, the one asked.
- The frame reader (`frame.rs`, `frame/b2.rs`): tense, aspect, modality and negation from the verb group, the event from the verb, roles from valency, the act from the wording. A reading stands only if the composer says it back as the line (loosely: articles, "please", contractions). It reads joined clauses, conditionals, reported speech (backshift undone), indirect questions, passives, relative clauses and tags. Pronouns bind to the listener's referents; one spoken of by none stays unknown.
- Slips (`constructions/errors.rs`, `mend`): a line not read whole is read again with one slip mended ("goed" to "went", "he go" to "he goes", a missing article).
- Stock gaps (`read.rs` `stock_line`, reader `stock`): "there is no X" and "out of X" read as the negated Have of the full line ("We have no bread."); "We ran out of bread." as "We didn't have bread."; a whole reading at confidence 50 or more stays.
- `analyze.rs` is the older hand-written descent, kept for lines the others leave.
- **Length.** The graph readers refuse a line of more than `MAX_WORDS` (24) content words. No reader may read part of it: the analysis has no reading and its `unsupported` span runs from the first byte of content word 25 to the end, so the listener asks for the line in parts. Every word but the end mark counts.

### Words of talk

`english/peel.rs` takes the words of talk off a line and returns the core and a mark for each. Words are rows of `languages/en/peel.txt`, one wording a row with conditions (`~q`, `~c`, `~p`, `~now`, `~wh`, `~free`, `!` not before, `<` not after, `= N`); `[soft]` holds courtesies. At least two words always stay; the longest wording wins.

Kinds: Open, Address, Tail, Middle ("well,", "mate", "then": core read, mark kept); Soft ("could you tell me", "..., thanks"); Greet ("Hello, what do you do?": a sentence of its own, said first); Again ("... again": no "As I said," in the reply); Tag ("..., aren't you?": the statement is a question); Often ("usually": aspect `Habit`).

Invariants: noise changes neither reading nor answer; social words change how an answer is given, not what it says; a frequency gives the bare line's reading with `Habit`; a line read cleanly without the layer is read the same with it, except a frequency in a question and a tag. Switch `peel`, on in `--organic all`.

### Paraphrase classes

`crates/lingua/data/intents.txt` (`english/intents.rs`), read once into ordered vectors. Sections: `[casual]` (spellings to words), `[softener-start|any|end]`, `[words]` (classes `@job`, `@buy`, `@stock`, `@goods`, `@placen`), `[intent NAME [always]]` (canonical line, `reads:` act and verb, `e:` examples, patterns with `(a|b)`, `[x]`, `@class`, `{slot}` of 1 to 3 words, `{slot:class}`, `{n}`). The whole line must match; most own words wins, then file order. A class's canonical line stands in for the typed reading when that one is not clean, or always for a class marked `always`. 55 classes, each with at least two examples that a test reads as its canonical line. With switch `worldgraph` (on in `full`), `@placen` and `@goods` also hold every place and priced thing of the world.

### Verdicts and repair

Every line has a verdict: **correct**; **slip** (agreement, regular past of an irregular verb, dropped article; read all the same); **broken** (an open slot, an unknown or unexpected word); **unread**.

- *Certain trouble* may replace a reading that only looks whole: no construction completes, the parse stops at the end after at least two words, and the open slot is structural (subject, verb, predicate, a noun after a determiner, a group after a preposition); or a verb not said without an object ends the line without one. *Not certain*: a lone unknown word, an unexpected word. A role left unsaid by another verb is not asked about.
- The repair names the open slot: "Where is what?", "Did I what?", "To where?", "What is a zorb?". It applies to the player's lines only and is kept for one reply. A fragment ("Profession?", "inn" after "Where is the") is checked against the expected position and the completed line read in the listener's context; a near spelling never authorises a deed.

## Composing a sentence

**Plan.** The English clause plan (`english/plan.rs`) is the language's abstract syntax: a clause type (statement, yes-no, wh with the role asked, command, exclamation); subject and complements by function; a verb group; adjuncts; joined and embedded clauses; noun groups (determiner, up to three adjectives, noun, "of" phrase or possessive, number, quantity, or a pronoun chosen from the context). Determiners, pronouns and prepositions live here and nowhere else.

**Path.** Message -> plan (`english/constructions/`, `adapt.rs`) -> words (`order.rs`, `verbgroup.rs`, `noungroup.rs`) -> text (`compose.rs`: capitals, end mark, commas, contractions). The verb group has tense, perfect, progressive, passive, modals, negation and "do" where needed; a progressive of a stative verb is refused by a table of verb classes.

- The composer is a process-wide switch (`realize::set_composer`, off at start): the town's first `answer::old_composer()` turns it on, `UKNOWN_COMPOSER=old` keeps it off; a lingua test that realizes without that call gets the older wording. `UKNOWN_COMPOSER_STATS=1` prints counts of composed and older wordings.
- The default path (`realize::realize_by`) takes the used-and-lost check from `coverage` and the text from `composed`; the older realizer in `realize.rs` runs only for a plan the composer has a gap for. A speaker who lacks a concept says the event without those roles; the realization reports what was `lost`.
- `Say` (`say.rs`) states a line in a few words and gives both the message and the plan. `english/speech.rs` is the one door from the town's plans and readings to a message.
- Constructions: `simple.rs` (clauses, indirect and tag questions, the passive when the agent is unknown), `joined.rs` (conditionals including mixed and "unless", "even though", "so ... that", "in case", "as if", "I wish", causative "have", perfect continuous), `register.rs` and `voice.rs` (acts and certainty by register), `challenge.rs`. The reader mirrors them in `constructions/read/` and `frame/b2.rs`.
- Reference form by givenness: a pronoun when the referent was mentioned in the last turn; "the" when in focus or shared; "a" or a unit when new. Persons keep their names. A plural is said bare ("apples"); a plural question is answered in the plural.
- A day above twelve is written in digits; a number that is not coins is said alone; a count of a name goes inside the name ("3 sacks of flour"); an age is a quantity with unit `Year`.

**Several parts.** `LanguagePort::word_turn` words the parts of a reply together, one wording per part, each whole sentences, so a listener who hears only the first has heard it whole. Each part has a `Link` to the part before, given by the decision and never inferred from order: First, Next, Contrast, Reason, Correction, Resume. A part that cannot be said wholly leaves the turn unsaid; a lost role is reported.

**Profile and slips** (`mcl/profile.rs`). `Profile`: level of understanding and of speaking (A1 to C2), vocabulary and accuracy in per mille, wordiness (0 to 2), depth of embedding (1 to 3), a seed. `Profile::default()` is the full speaker and changes no line.
- `level_of(message)` is the highest level of its constructions (the `level` column of `languages/en/lingua-constructions.tsv`); `depth_of` counts operators on the deepest path (`Not` excluded).
- `simplify(message, profile)` returns the message when it fits; otherwise, in order: drop a perfect above the level; drop an ongoing aspect; lower a modality; `If(Counter)` to `If(Unlikely)` to `If(Open)`; a holder or joining operator deeper than the depth gives its inner clause or separate messages. Meaning is lost, never added.
- Slips: at most one a line, by the profile's seed. A draw below the accuracy leaves the line whole; above it, one slip is chosen among those whose `up_to()` reaches the speaking level: agreement (A2), dropped article, tense, irregular past made regular (B1), preposition (B2). C1 and C2 make none.
- Town (`town/src/speech.rs`): natives keep the default, a newcomer is B1, a non-native gets A2 to C1 by openness. A heard line above the listener's level or depth is not understood (`Profile::reads`).

**Variation.**
- `voice.rs` says the bare acts in plain, warm and polite and takes the person's `Idiom` (`town/src/idiolect.rs`: opener, yes, no, thanks, farewell, hedge); an opener ("Well,", "Er,") is kept on about one line in five.
- `lead.rs` words what a resident puts before or in place of a line when it remembers the other ("As I said, ...", "You asked me that yesterday.", "You again."). The message never changes; a lead-in reads back as the same act and content.
- A person's word for a concept is stable by person and concept, never by line number, and only from words the person has learnt. Spellings that are not synonyms (drink and eat, wait and stay, stew and meal, flour and wheat) are concepts of their own.

### Small model

`english/choose.rs` ranks the composer's variants of one message; switch `--lingua-choose` in the headless program, off by default. Masked words and word pairs hashed into 256 buckets, 8 hidden units, integers only; weights `crates/lingua/data/choose.weights`; training pairs come from `--pairs PATH` (read-only); held-out pair accuracy 92.6 percent. Candidates are the plain wording and the variants that read back as it; none passing gives the rules' wording. `lingua-choose-train BASELINE OUT PAIRS...` retrains the weights from `--pairs` files. Decisions 47 to 50: a model's English comes only from lingua's output and typed lines; it decides among what the rules propose, and the rules check and fall back.

### Round-trip gate

`english/roundtrip_tests.rs` builds messages (every act, every legend event with its needed roles, 181 attribute sets, a seeded sample of operators), says each, reads it back with `Engine::analyze` and compares. `gate_report` (every eighth attribute set) fails below `READS_BACK_AT_LEAST` (5,076 texts; 5,093 were counted when it was set). `gate_report_full` and `the_gate_has_no_exception` (`#[ignore]`) hold the strict gate of zero differences, not met.

## Language data

Core crates read no files: the files are compiled in with `include_str!` and parsed once when the engine is made; a parse error is a test failure. The chat lab may read a folder (`/lang DIR`).

| File | Holds |
|---|---|
| `languages/mcl-legend.tsv`, `mcl-examples.txt` | The legend; worked examples |
| `languages/en/grammar.txt` | The sentence chart: classes, features, rules, constructions with examples |
| `languages/en/classes.tsv` | Token classes of function words and of verbs not said without an object |
| `languages/en/turns.txt`, `complex.txt` | Constructions of a turn addressed to another person; outer rules for a request that governs up to two questions |
| `languages/en/questions.txt`, `families.txt` | One construction per kind of question about families of events (`means` names a template in `english/questions.rs`); the families with their views, senses, converses and attachments |
| `languages/en/peel.txt` | Words of talk |
| `languages/en/lingua-constructions.tsv` | 282 rows: level, area, construction, example, marks read, written, composed |
| `languages/en/examples.tsv`, `chart.tsv` | Pins: every example of the tables and grammar with the message the readers give; what the chart gives against it |
| `languages/en/battery.txt`, `chat-english-baseline.tsv` | 40 scene lines; 120 baseline lines with reading and reply |
| `crates/lingua/data/intents.txt`, `choose.weights` | Paraphrase classes; ranker weights |
| `crates/lingua/src/mcl/dict_meant.tsv` | Dictionary rows meant and not in the world files |

**Switches** (`--organic NAMES`, `town::features`; off in `dev`, all on in `full`): `wide-memory` (a claim holds any valid message), `focus` (one focus store per talk), `listening` (a level per listener), `synonyms` (a word per person), `memory` (events in `UK-MEM-1`), `grammar` and `intent` (chart reader; rules over the message), `canon`, `norms`, `learning`, `basis` ([Contracts of reading](#contracts-of-reading)), `worldgraph`, `peel`. `--lingua-choose` is off in `full`.

**Lexicon and valency (Rust tables).** `english/entry.rs` (1,025 entries: lemma, category, concept, marks, register, level), `lexicon.rs` (words by concept, `alt` spellings), `general.rs` (classes of general vocabulary, read only for a word the lexicon does not know), `irregular.rs`, `frames.rs` (valency), `formula.rs` (fixed phrases). The tokenizer joins a multi-word entry.

**Constructions by level** (`lingua-constructions.tsv`): A1 31, A2 36, B1 49, B2 46, C1 39, C2 27, FAM 54 (formula families for acts, certainty and source). The marks read, written and composed are kept by hand; C1 rows are marked `no`, `no` and blank, FAM rows are blank.

## Language graph

**Down and across.** Form -> lemma and features (`morph.rs`) -> category and concept (lexicon) -> roles (legend signature); synonyms are more edges at the lexicon layer. A word opens slots that other words fill (direction, type, agreeing features); a verb's slots come from `frames.rs` and the legend, only function words have rows of their own.

**A construction is the shape of a whole graph:** a pattern of slots in order, the features that must agree and the message it means. `COMPS(L)` stands for the complements of verb `L` by one of its valency patterns, so a few dozen constructions cover thousands of sentences. Reading runs from data (`grammar.txt`); the composer's shapes are still Rust (`constructions/simple.rs`, `joined.rs`).

### Grammar files

`crates/grammar` compiles a text description and runs an Earley chart (`chart.rs`, `spec.rs`). `#` starts a comment; an indented line is a field of the block above.

```
classes  WH COP ...                      token classes
features base past 3s ...                at most 64
open     N V ADJ                         classes an unknown word may stand for (penalty 5)
rule Np := PRON:h | DET:d? ADJ:q* N:h    a sub-sequence; ? optional, * repeated, :x a label, "word" a literal
template aux-question<AUX, VF>           a block with parameters
construction do-question = aux-question<DO, base>
  seq / means / level / penalty / example
```

An item is `SYMBOL`, `SYMBOL(f1,f2)`, `SYMBOL:label` or `"word"`. `Grammar::parse` gives, per construction, the least-penalty tree, the minimum-cost alternatives (an `incomplete` flag when enumeration is bounded), the classes or literals that may come next and the open slots there. Expect lists follow from the productions and are never written by hand.

`means`: `clause tell|ask|order` builds the message with the clause builder from the words of the slots; `as <line with {label}>` reads the line as that canonical line; `none` says the line is grammatical and carries no message of its own (it keeps a good sentence from the verdict "broken"). Turn grammars name a template of the adapter.

### Chart reader

- Every word gets classes from the lexicon and `classes.tsv` (a word may have several: `can` is MOD or N). Readings that reach `END` are ranked by integer scores (a completed construction over a partial one, fewer penalties); a tie is reported ambiguous. Readings have confidence 60. The sentence chart is asked only when no other reader gives a whole reading of confidence 50 or more. Switches `grammar` and `intent`.
- The turn readers (`english/composition.rs`, `turns.rs`) read `turns.txt` and `complex.txt` with the same engine and labelled subtrees. The outer grammar accepts at most two questions and 24 words; its `Connector` rule lists the words that separate questions, and connector spellings never enter MCL. Two questions bound to the same complete meaning and action are answered once, keeping both spans. Competing readings at a conjunction are kept until the words on both sides support a boundary.
- A grammatical expectation says what can complete a construction; a conversational expectation says what may come next in the talk. They are kept apart. `/expect` follows predictions back to the requesting construction (bounded).
- Fragments: `quantity.rs` reads bare quantities ("Five bags."); `moves.rs` offers candidate meanings that need the conversation. A fragment that could fill a pending question needs that question and a compatible slot; a complete new question takes precedence.

### Prepositions and attachments

The grammar describes a phrase once and offers its attachments. `families.txt` says, per head, preposition and kind of child, which role the phrase fills (`attach.rs`); the generic arm that gives a place to any other preposition first asks `families().role_of`; `for`, `to`, `from`, `with` and `about` keep their arms. "With" a person is counterparty or companion, a tool the instrument, goods or coins the consideration; "in", "at", "on", "by" give place, commodity ("trade in flour"), period, time, rate or actor, each a separate alternative; "from", "to", "into" origin, destination, source, recipient or goal; "of" a relation inside the noun phrase, never buyer, seller or instrument.

A phrase may have several attachments ("a guard with a lantern"); a genuine tie keeps both. English owns word order, morphology, preposition senses and the wording of a missing role; MCL owns the validated meaning; the world owns identities. Buy and Sell are two views of one family, joined by `converse` rows. Steal has a view of its own and cannot authorise Take.

## Turn path

From a typed line to an audible answer; the last column is what each stage owes the next. Route, Schedule, Recheck, Deliver and Keep are in `town/src/speech.rs`; the language side of Read and Word is behind `LanguagePort`, with types in `crates/lingua/src/plan/turn.rs` (`CONTRACT_VERSION` 2).

| Stage | Where | Gives | Must hold |
|---|---|---|---|
| 1 Route | `Chat::route` | What this listener heard, and whether it is addressed | Blur, whisper, distance and sleep act before any reading |
| 2 Read | `LanguagePort::read_turn` | Turns of moves with scope, links and open roles | Byte ranges of the heard line; a tie stays a tie |
| 3 Bind | `Chat::interpret` | Open roles filled from this pair's talk, each with its source | No other talk, no hidden fact, no guess between two |
| 4 Ground | `town/src/answers` | Evidence with its standing | Only what this resident may know; a missing fact is not a denial |
| 5 Decide | `reply::respond_to` | A response, a question back, a refusal or silence | Meaning only; asking never opens an offer |
| 6 Schedule | `Chat::engage` | One pending reply with the line, the reading and the hour it was heard | The preview changes neither world nor shared talk |
| 7 Recheck | `Chat::speak`, `Chat::apply` | A fresh decision, then at most one deed | The existing validators decide; nothing is retargeted |
| 8 Word | `LanguagePort::word_turn`, `word_in_turn` | Text per part, and the roles it lost | A lost role is reported, never hidden |
| 9 Deliver | `Chat::speak` | Who received and understood which part | An unheard price is no offer |
| 10 Keep | `Chat::speak`, memory | The talk's state, changed by delivered parts alone | One writer for each field |

### Moves and scope

A `Turn` has up to 8 moves (`MAX_MOVES`); a reader hands over at most 16 turns (`MAX_TURNS`). A `Move` has a byte range, an MCL message, a scope and open slots. `Link`s carry what a message cannot: a bond (Restates, And, Or, But, Because, SoThat, If, Unless, Before, After, While, Although, Resumes), and whether a word said so (`explicit`) or the reader supposes it.

- **Scope** (`Scope::of`): Direct, Asked ("I am asking if ..."), Reported, Supposed (conditions), Quoted. Only a Direct move can lead to a deed; the others can be answered and remembered as said. A joined line is as far from direct as its farthest part.
- `Move::can_act`: Direct scope, an act among Request, Order, Offer, Promise, Propose, Accept, Refuse, Cancel, and no open slot. A conditional, report or quotation in any best reading closes the whole turn to deeds while the planner does not link a deed to its authorising move. A blurred line or truncated search never authorises one.
- **Open roles** say why they are open and never turn into one another: `Indefinite` (left open on purpose: "something", "anyone"; an answer, not a gap; nothing from the talk may fill it), `Asked`, `Anaphor` (a pronoun or bare "the"), `Unknown` (a word the reader does not know), `Missing`.
- A missing participant inside a report does not invalidate its outer `Says`. Explicit contrast keeps both moves in source order linked by `But`, each clause with its own span; open references in a report stay local to it. A fragment binding is committed only after the plan retains the rebound message.
- **Buy and Sell.** In `Buy` the agent gets the goods and the source gives them; in `Sell` the agent gives and the recipient gets. A reader fills the other side only when the line names it ("Do you want to buy something?" has no seller).

### Outcomes of reading

| Outcome | Sign | What the listener does |
|---|---|---|
| One best turn | `only()` | Binds and decides |
| A tie | Two turns of the same confidence | Asks which, when the answers differ |
| A gap | `gaps` | Asks about that gap |
| Search cut short | `truncated` | Asks; never acts |
| Not covered | `declined` | The older reader is asked, and the fallback is counted |

Only the last outcome may reach an older reader: an unclear line must not find a more permissive route. Gaps (`plan::Gap`): Unknown, ClassOnly, Unsupported, Conversion, SearchLimit, Missing(role), AmbiguousReference, AmbiguousReading. A coordinated question carries independently bound requests; one answer per request comes before any optional part.

`read_listener` builds the turn and its compatibility `Analysis` from one listener context. A port may supply one validated meaning for the whole turn; the English chart is used when it is unavailable, under the same span, gap, confidence and loss checks. The listener binds candidates before choosing. An unsupported or unbound child confers authority on nothing else.

### Contracts of reading

- **Canon** (switch `canon`, decision 277): what lies beyond the town is typed facts made from the seed (`world::canon`), in no save and no digest. A resident speaks of it only from beliefs seeded by `lore_seed` and says where it has them from (grandparent, old stories, "they say").
- **Basis** (`basis`, decision 278): every stated part of an answer carries what it rests on: formula, self, world, belief, memory, canon, teller, named inference or lie. A part with none is a defect. A refusal keeps its reason as a message; "Why?" is a lookup of that record.
- **Duties** (`norms`, decision 279): a promise in talk makes a duty that ends done or broken; the request book pays.
- **Likelihood** (`town/src/plausible.rs`): belief is trust in the teller times how likely the content is, by a fixed list of rules; below a fifth it is doubted aloud.
- Taking up a posted request: "I will kill the boar." is one `Promise`; "I can do it for 15 coins." one `Offer` of the posted event with the price as its coins; a leading "yes", "ok", "well" is dropped; a bare "yes" stays an acceptance.
- Learning (`learn.rs`): "A crossbow is a kind of bow." gives one resident a word with a known parent kind, never the legend. A guessed reading of an unknown word ("Fancy a drink?") that the person confirms becomes a paraphrase rule for that person. The grammar never changes at run time.
- A message may name a kind, a canon entry and a legend as its source. The reader never makes a canon entry ("the king" is a description; the town binds it). "Alta thinks Tom stole the bread." is Alta's opinion on the visitor's word; a third level is refused.

## Talk memory

Decision 56: memory holds meaning (MCL concepts and world ids), never words. Synonyms live only at the two edges: reading maps many words to one concept, speaking picks one word for a concept by person. No answer reads ground truth the speaker neither perceives nor holds in memory. Lingua owns the edges and the reading of the talk; the memory, focus and listening state is the town's (overmind.md).

- Referents (`english/reference.rs`): what was mentioned becomes records, newest first; the reader resolves "he", "she", "it", "there" against them. A pronoun with no unique referent is ambiguous and asked.
- Questions about a talk and about what was seen or told (`english/recall.rs`): "Did we talk yesterday?", "What did I ask you?", "Have you seen me before?", "Who told you that?". `told.rs`: the day of telling is a field of the wording, not of the message.
- In dialogue day one is the first day; a numeric MCL time is a zero-based game day. The readers and worders convert at the text boundary.

## Chat lab

Talking with villagers by hand and by script (decision 57). The engine is `app-headless/src/chatlab`; the screen is `tools/talk-tui`, with its own workspace and the only use of `ratatui`.

```
tools/talk-tui --lines over stdin/stdout--> uknown-headless chat --serve | --script
```

Everything is a line. A line not starting with `/` is said aloud to the person spoken with; empty and `#` lines do nothing. A command, a scene file, a script and a saved talk are the same lines. A line that changes how the town is born (seed, profile, cast, trait, switch) rebuilds the town and replays the others, so `/undo`, `/save` and `/compare` follow. An unknown command is refused; `/help` lists them (`chatlab/command.rs`). `/why` shows what each stage made of the last line; `/parse` and `/expect` the sentence and turn parses and the classes that may come next; `/lang DIR` reads a grammar folder; `/digest` the tick, world hash and town domain hash.

**Protocol of `chat --serve`.** UTF-8; one line in, events out until `done`, each a line of tab-separated fields: `hello 1`, `say WHO TEXT`, `info TEXT`, `err TEXT` (line refused), `why KEY VALUE`, `status KEY VALUE`, `cmd`, `opt`, `choice`, `done`. `chat --scene FILE --script FILE` runs without a screen and exits 1 when a line was refused; `pwsh scripts/talk.ps1` starts the screen.

**Suites and scripts:** [tools.md](tools.md). No change may lower a cell of the matrix.

## Measured state

Recorded numbers; nothing was run for this document. `english/b2c1.rs` is the development corpus (347 lines); `b2c1_reserved.rs` is sealed: whoever changes the reader does not open it; it is run once, at the end, and reported as found.

| What | Result | Where |
|---|---|---|
| Baseline corpus of 120 typed lines read (confidence 50 or more) | 85 of 120 | `golden/bench/read-corpus.txt` |
| Worked messages composed | 83 of 92 | `golden/bench/compose-examples.txt` |
| Worked messages read back: same MCL; same in content | 5 of 83; 9 of 83 | `golden/bench/round-trip.txt` |
| Unknown or class-only tokens, development corpus (347 lines) | 24 of 1,957 (12 per mille; target under 2 percent) | `golden/bench/unknown-tokens.txt` |
| Word forms written as listed; read back | 432 of 432; 3,331 of 3,331 (targets 99.5 and 99 percent) | `golden/bench/lexicon-forms.txt` |
| Round-trip gate, depth two | at least 5,076 of 5,093 read back; strict gate unmet | `roundtrip_tests.rs` |
| Full gate, depth two (55,948 texts); deeper sample (3,121) | 32 differ; 968 differ | `gate_report_full` (`#[ignore]`) |
| Fifty conversations (281 turns) | 1,402 checks pass | `fixtures/dialogs/conversations-50.txt` |
| Fifty complex inputs | 337 checks pass; all have a construction graph, none a complete standalone sentence parse | `fixtures/dialogs/complex-50.txt` |
| Matrix of act, event family, tense, person (384 cells; baseline, later answers not re-measured) | 266 pass (69 percent): answer 233, unknown 33, blind 118 | `fixtures/measures/matrix-2026-12-19.txt` |
| Small model on (`--lingua-choose`), seeds 1 to 5, 30 days | 63 percent of picks made, none fell back; exact repeats up about 9 percent (22 to 31 per mille within 7 days); wall time up 12 percent | `uknown-headless --lingua-choose` against off, with `--speech-metrics` |

## Known gaps

**Reading**
- C1 rows (39) are marked unread and unwritten (the cleft reader exists: the marks are probably stale); FAM rows are unmarked. Not composed: `Rel` (read, but the clause plan's `relative` field is never written), "I had the smith repair the roof.", the "However," form of `Although`, a reported command ("She told me not to go"), "both ... and", "neither ... nor".
- The frame reader gives no message for many lines the older parser reads (polite requests and offers with "it", greetings, idioms, formulas), so `speech::heard` still takes the adapter's message where the frame has none; the older parser, `adapt` and the older realizer stand. At the last measurement 188 of 504 pinned heard rows differed with the frame reader forced (`cargo test -p town --lib frame_only_difference -- --ignored`).
- Unread or misread: origin ("Where are you from?"), route ("How do I get to ..."), opinion questions; a formula followed by a clause ("To be honest, ..."); inversion ("Not only am I hungry, but ..."); "a place to stay"; "Had I known ...".
- Not in the chart: ellipsis after a complete answer beyond the open question; "arrive at noon every day"; "Will you make a bowl?" (read as a favour). A verb known only by class ("feed") is still asked about.

**Legend and lexicon**
- No concept for origin, son, daughter, wife, husband, mother, father, love, hate, opinion, sun, wind, snow, fault, now, later, nor for the talk acts Forget, Repeat, Mean, Understand. Many words are known by class only (`general.rs`).
- The language's forms, lexicon, valency, function words, formulas, leads and spelling are Rust tables, and the composer's shapes are Rust: one description for both directions is not reached, and the older readers (`analyze.rs`, the whole-line shapes of `frame.rs` and `recall.rs`) are not removed.

**Wording**
- A speaker who lacks a concept of a plan that is not a short act still goes to the older realizer, which gives a partial text. "Might" is worded "may"; "can" is never worded as Promise; the plan's `source` is worded only through a `Says`. Plans the composer cannot word are counted with `UKNOWN_COMPOSER_LOG=1` (`COMPGAP`).
