# Lane 1 (L, crates/lingua) — W1 report, R5 wave 1

Nothing compiled or run (owner: tests and build at the end). All new code is unchecked by a compiler.

## B00C-L1 · PATCHED_PENDING_VALIDATION
Files: english/analyze/sentences.rs (610→509), new english/analyze/sentences/names.rs (106). New line: `mod names;` in sentences.rs (my file).
Tests: none (mechanical move; verbatim, only `name_form` became `pub(super)`). Alternative order kept. `name_with_question_back` already saves and restores cursor and all P state on a failed parse; no change needed.
Deviations: none. Interface: none. Golden: none. Organic: n/a. Risk: low. Diff: diffs/W1-B00C-L1.patch (names.rs appended as new file).

## B02A · PATCHED_PENDING_VALIDATION
Files: new mcl/tests/witness.rs (514), witness_b.rs (341); mcl/tests.rs (+`mod bounds; mod witness; mod witness_b;` before the part_2 include); mcl/canon.rs fix.
Tests (O01.01–.09, explicit field asserts): swapping_giver_and_recipient…, he_said_i_did_not_pay_is_not_he_did_not_say_i_paid, a_condition_makes_a_plan_and_no_completed_deed, before_keeps_its_direction…, may_must_and_intend…, source_and_certainty_are_two_fields…, it_is_bound_to_the_one_delivered_item… (listener-level), two_loaves_for_three_coins…, zero_and_the_largest_amounts…, renumbering_and_reordering…, a_changed_intent_a_swapped_direction…, arguments_of_an_equal_shape_are_ordered_by_what_they_share…
Real mcl defect: And/Or arguments of equal shape were ordered by input order, and shape ignores node sharing, so `And(SleepX,SleepY,LabourX)` and `And(SleepY,SleepX,LabourX)` spelled differently. Fix in canon.rs: `sharing()` tie-break (reachable nodes only), type `Sharing`. The TIE test fails on old code. Organic: yes (structural, no strings).
Golden/hash: moves only for And/Or with tied shapes and unequal sharing; none known. K must re-record only if the gate shows it.
Surface/I03 notes: english/frame/heads.rs ~82 `u16::try_from(n).ok()` drops a count above 65535 silently; adapters narrow `nodes.len() as u8` (frame/direct.rs, plain.rs, b2.rs, conjoined.rs). Before(a,b) vs After(b,a) are two operators (pinned). Two separate `En speaker` nodes ≠ one shared node (design question for K).

## B02B · PATCHED_PENDING_VALIDATION
Files: new mcl/tests/bounds.rs (343). Tests: 31/32/33 nodes, depth 5/6/7, names 3/4/5 (and name length), every invalid kind refused alike by validate and bytes, canonical-drops-unreachable vs bytes reader, round trip of all 21 witnesses + 92 examples, truncation/trailing/version/tag damage → typed errors, golden bytes pin, version-by-forms. No wire change.
`canonical()` NOT changed: pruning is deliberate (edit.rs, ladder.rs prune_unknown rely on it); `from_bytes` validates first. Callers of `Message::parse` without validate: town/src/memory.rs ~186–194 (saved memory lines; outside my allowlist → W4/K should add `.validate()`); know/src/claim/encoding.rs is guarded by `spell() != text`; town/memory/records.rs:24 validates.
Limit: world ids (Person/Place/Record) are opaque to mcl; unknown keys are caught only for Ent::Entry and legend concepts. Organic: n/a. Diff: diffs/W1-B02B.patch.

## B02C-prep · read only
Filler: `Chat::lang` (town/src/speech/vocab.rs:155–209), used at speech/route.rs:131. Tests use `LanguageContext::everything()`.
| field | filled from | class |
|---|---|---|
| knows, says | listener Vocab (start_vocab + teaching) | neutral lexical access (English `Concept` = mcl Concept via `.mcl()`) |
| referents | conversation refs + focus (Person/Place/Thing ids) | neutral (id, concept, person, name) |
| last | conversation's last Utterance | prior meaning, but typed as English `Utterance` |
| mentions | conversation mentions, episodes | neutral content, English type `Mention` |
| speaker_name, addressee_name | `g.name` | neutral parties |
| daypart | sim clock | neutral time, English enum |
| here | listener stand's place id | neutral place; None = unknown |
| learned | repertoire ways of asking | English-only (surface patterns) |
| coined | repertoire coined words (text, parent) | English-only (spelled words) |
Proposal (lingua/src/plan/listener.rs):
```rust
pub struct ListenerView<'a> {
    pub knows: &'a [Concept], pub says: &'a [Concept],      // empty = knows nothing
    pub referents: &'a [ViewReferent],                        // id, concept, person, name
    pub mentions: &'a [ViewMention],
    pub prior: Option<&'a Message>,                           // last turn as meaning
    pub speaker_name: Option<&'a str>, pub addressee_name: Option<&'a str>, // None = unknown
    pub part_of_day: Option<PartOfDay>,
    pub here: Option<u32>,                                    // explicit wins over Context SelfRec place
    pub taught: &'a Attachment,                               // learned, coined: adapter-private
}
fn read_for_listener(&self, text: &str, context: &Context, listener: &ListenerView<'_>) -> ListenerReading;
```
Keep: `here` precedence (English::context fallback), None≠empty, route.rs `analysis_for(read, text, &cx)` still needs an English context until compat is removed. Risk: `last` as `Message` needs an Utterance↔Message map; first step can keep `taught` plus `prior_english: Attachment`.

New `mod` lines: `mod bounds; mod witness; mod witness_b;` (mcl/tests.rs, my allowlist); `mod names;` (sentences.rs). Interface changes needed: none.

# Lane 1 (L, crates/lingua) — W1 report, R5 wave 2

Nothing compiled or run. Code of the three cards is written (100% of W1 wave 2), 0% validated.

## C2 deviations (field TYPES only; the field set is C2's)
- `ViewReferent { id: u32, concept: Option<Concept>, person: bool, name: Option<String> }`: `person` is a bool, not `PersonRef`; `name` is an owned `String`, not `NameRef` (the English `Referent` has exactly these).
- `ViewMention { kind: MentionKind, concept, name: Option<String>, id: Option<u32>, coins: Option<u32>, plural: bool, said: Attachment }`: C2 only sketched it; this is the lossless content of `english::reference::Mention`. `said` is the adapter's own words of a refusal (opaque).
- `Concept` = `crate::concepts::Concept` (core type, the same one as `english::Concept`). `PartOfDay { Morning, Afternoon, Evening, Night }` as in C2; `From` both ways with `Daypart` (Day = Afternoon).
- Extras: `ListenerView::bare(&taught)`, owned `ListenerFacts` with `.view()`, `english::listener_facts(&LanguageContext) -> ListenerFacts` (interim bridge for W2: keeps `lang()` alive), `english::taught(learned: Vec<(String,String)>, coined: Vec<(String,Concept)>, last: Option<Utterance>) -> Attachment`, `english::port::{losses, Loss}`, `Attachment::is_empty`, `ListenerReading::checked(text)`, `compat::refused(&reading)`.
- Trait: `read_listener` REMOVED; `read_for_listener(&self, &str, &Context, &ListenerView<'_>)`.

## B02C (lingua side) · PATCHED_PENDING_VALIDATION
Files: plan/listener.rs, plan/mod.rs, plan/contract_tests.rs (rewritten, old bridge pins turned into compatibility tests), english/port.rs, english/mod.rs (+1 `pub use`), NEW english/port/listener.rs (208), NEW english/port/listener/tests.rs. One English read gives graph, hints and attachment; `here` precedence kept (`read_english`); named losses: PriorMeaning, ReferentWithoutConcept, RefusalWithoutWords, VocabularyOrder (repaired by sorting: English bisects), ForeignTaught. Tests (fail on old code: they do not compile / old default ran English behind a foreign refusal): O02.01 consumer + type_name audit, facts round trip, losses, place precedence, none≠everything.
LanguagePort implementors changed: only `English` (port.rs). Others (lingua tests `Foreign`, `Alternate` x2; town `Alternate`, `Refusing`, `DecliningLanguage`, `Foreign`) override neither read method: no change needed. Callers W2/K must migrate: town speech/route.rs:140 and speech/long_line_tests.rs:92 (not in anyone's list: W2 or K). Interim: `read_for_listener(&text, &ctx, &lingua::english::listener_facts(&cx).view())`. Organic: n/a. Risk: `.checked(text)` now drops invalid English turns and sorts by confidence; if English turns break `meaning.validate()` or spans, town speech tests will show it. Golden/hash: none expected. Diff: diffs/W1-w2-B02C.patch (new files appended).

## B02D (lingua side) · PATCHED_PENDING_VALIDATION
Files: english/compat.rs, plan/turn.rs (`Turn::validate_in(text)`: move/slot/Nx byte bounds, slot event is `Ev`, role held, target `En`; `TurnReadings::checked`: invalid turns dropped, max 16 turns, best first, loss sets `truncated`, declined cleared), plan/listener.rs (`standing`: only a turn that validates is Read; invalid-only = Refused), NEW plan/fixture_tests.rs (344), NEW plan/validate_tests.rs (192). `analysis_for` now decides by standing first: Refused keeps only repair fields (unknown, class_only, missing, unsupported, ambiguous_ref), never readings/sentences/alternatives/seq/marks; PassedOn delegates once only when nothing attached; Read without attachment gives empty. Fixture double: 20 intents × 5 English lines, hand graphs, word/read round trip, ordinary English compared on purity and on "Hello."/"Do you have bread?"; scripted Read/Gap/Cut/Pass/Tied/ReadWithGap/ReadCut with and without a plausible attachment; reads counted (1 per delivery, zero second reads); listener order reversed. Fails on old code: attachment examined first on refusal. Deviation: one.rs:57 (town) still tests `base == Analysis::default()` as the refusal mark; a refusal with repair hints is not equal to it, so the family reader may run there (as before for English-owned refusals) — K/W2: use `compat::refused(&read)`. Mixed/gap/cut Read stays a Read with `only()` None. Mod lines: added in plan/mod.rs (mine). Organic: yes (typed standing, no strings). Diff: diffs/W1-w2-B02D.patch.

## Follow-up O01.08 · PATCHED_PENDING_VALIDATION
english/frame/heads.rs: a count above 65535 no longer reads as "no count": `count_of(n) -> Result<u16, CountOverflow>`, the group is not read (None). Test `a_count_that_fits_sixteen_bits_...`. Typed `Gap::Conversion` would need plumbing in callers (frame.rs, plain.rs): outside allowlist. Still unguarded (outside allowlist): `as u8` at frame/b2.rs:78,80,93,101,434; conjoined.rs:21,32; direct.rs:286,288; plain.rs:120,125,158,163,171,175,180,254,260,264; silent `u16::try_from(n).ok()` count drops at adapt/build.rs:81, say/builder.rs:32; english/speech.rs:432. Diff: diffs/W1-w2-heads.patch.
New files (untracked): english/port/listener.rs, english/port/listener/tests.rs, plan/fixture_tests.rs, plan/validate_tests.rs.

# wave 3

Nothing compiled or run (RULES). B03A and B03B code and tests are written: about 85% of W1 wave 3 by plan; validation 0%. Not done: O07.02 close-out (needs a concept row in entry.rs) and the movement oracle (see B03B).

## B03A · PATCHED_PENDING_VALIDATION
Files: families.rs (+`binding()` lazy, `line` on Sense/Attachment/ViewDef), NEW families/binding.rs (rows keyed template×view×pattern×slot, derived from `Families`, frames valency, `entries_for`, legend signatures; one row set feeds both the parse index `parse(view,prep,kind)` and the wording index `realise/slots/lost`; `validate`/`check` give file, row, keys, fault), attach.rs (parse side now reads `binding().parse`), NEW families/binding_tests.rs, crates/grammar/src/tests/compiler.rs (+2 tests). Tests: O07.07 mutate view text for Buy/Give/Go/Take/Make (missing agent, swapped carriers, converse); O07.09 mutate rows (kind, stale inverse, duplicate key, diverging templates). They fail on old code: no rows, no `validate`. Deviation: validation is not run inside `Families::parse` (attach_tests use minimal fixtures); `check` is for tests and B03F `register`. Interface: `Sense.line`, `Attachment.line`, `Families::binding()` (pub(super)). Goldens: none. Organic: yes. Risk: other readers still call `role_of` (roles.rs, analyze/noun_phrases.rs, questions.rs, dialogue/meaning.rs); `graph/meaning.rs::asked_roles` is a second table.

## B03B · PATCHED_PENDING_VALIDATION (movement part BLOCKED)
Files: constructions/simple/clauses.rs (guard: a clause that leaves a Source, Amount or Beneficiary the view binds unsaid is `Gap::Unsupported`, never a lossy line), graph/meaning.rs (`there-is` with determiner "no" → located negative `Have`, agent `Unknown`, theme, place at/in; positive line unchanged), families/tests.rs (O07.02 overlay `sense hand view Give`, data only; stays pending: "hand" has no concept in entry.rs), NEW families/oracle_tests.rs (pairs: for coins/for John/from/to, Lend, Borrow, Take, Make, "Can you tell me where…?", shortage), NEW crates/worldgraph/tests/fresh_pack.rs (tilemaker/tile, enabled vs absent, no events/stock/prices/jobs). Construction carrying the shortage: `there-is` (grammar.txt, means none) read in meaning.rs by `EXISTENTIAL`. BLOCKED: movement from/to is read flat by analyze/noun_phrases.rs and roles.rs (no lane); two pairs are `#[ignore]`d, plus "make … from clay" (unverified). Recipient wording not routed through the rows (`recipient_function`). Organic: partly (the word "no" is compared; a negative-quantifier class in classes.tsv would make it data). W3/W4: the told shortage has holder `Ent::Unknown`.
Diffs: diffs/W1-w3-B03A.patch, W1-w3-B03B.patch (new files appended). New untracked: families/binding.rs, binding_tests.rs, oracle_tests.rs, worldgraph/tests/fresh_pack.rs.

# wave 4

Nothing compiled or run (RULES). All four cards are written as code and tests: about 80% of W1 wave 4 by plan (code 100%, validation 0%; the town wiring of cards 1 and 3 and the pinned-test moves named below are next wave). Diffs in `diffs/W1-w4-card{1..4}-*.patch` (new files appended).

## Card 1 · B07A lingua side · PATCHED_PENDING_VALIDATION
Files: learn.rs (`mod describe` + re-exports), NEW learn/describe.rs, learn/describe/tests.rs. Typed `definition`/`parent_fragment` untouched (positive control). New public API (`english::learn`): `describe(subject:&Known, nearby:&[Known], cx:&LanguageContext, taken:&[&str]) -> Result<LocalName, Refusal>` and `support(known:&Known, claim:&[Attr]) -> Result<(), Refusal>`; `Known{kind:Concept, attrs:Vec<Attr>}`, `Attr::{Quality(Quality), Owner(String)}`, `LocalName{phrase, kind, told}`, `Refusal::{Unneeded, UnsupportedKind(Concept), Ambiguous, Collides(String), Invented(Attr)}`, `MOST_FACTS=2`. Wording by `plan::NounGroup` + `noungroup::noun_words` ("the red lamp", "Hera's axe", "Hera's red axe"). Tests (7): one fact, owner after qualities, pair, ambiguity (twin, no usable fact, three facts needed), unneeded, collision with `taken` and `cx.coined`, unsupported kind (not said / not a kind of thing), invented fact. New code, so no old-code failure; each refusal asserts its typed variant. Deviation: place is not a fact (the planner has no "at the inn" modifier; `of` only). Interface for town: the town builds `Known` from its own memory and keeps `LocalName` in `Repertoire` (`coin_entry`: phrase may have spaces, key check needed there). Doc for K: lingua.md 22.16 gains "a resident coins a name from at most two of its own facts, never a fact it lacks". Organic: yes (typed facts, word planner, no string tests). Risk: `Quality` whitelist `tells_apart` is a typed list.

## Card 2 · Mention.quality · PATCHED_PENDING_VALIDATION
`Mention` gains `quality: Option<Quality>` (set by `note` from a copular clause "The apple is red."); `same()` keeps two things of one concept told apart by different qualities as two (unless one id); `resolve_which_one` now: exactly one mention has the quality and all others have another known quality → that thing with its referent, confidence 85; two with it → tie, `ambiguous_ref`, confidence 60 (repair asks); none known → as before. Tests (4, in focus_qud_tests.rs): quality kept in the mention; pick by quality both ways; tie → `Repair::AmbiguousReferent`; unknown other / absent quality → concept only. Old code failed them: no field, filler never carried a referent. OUTSIDE ALLOWLIST (mechanical `quality: None` added to every `Mention {..}` literal): reference.rs (module root of reference/**), frame/direct.rs:90, number_tests.rs:31, port/listener.rs:129, port/listener/tests.rs:20-22, town speech/view.rs:327, town episodes/tests.rs:29. Interface still needed (not mine): `plan::listener::ViewMention` has no quality, so `port/listener.rs:129` passes `None` and the town view never carries one; W2/W4 add `quality` there and in `speech/view.rs` mention building. Organic: yes. Golden: none expected.

## Card 3 · explicit back-reference · PATCHED_PENDING_VALIDATION
grammar.txt: `rule Asker`, constructions `back-reference-about` ("About the bread you asked.", "About the price I asked.") and `back-reference-to` ("Back to the price."), both `means none` (chart vouches for the lead-in). NEW reference/back.rs + back_tests.rs; reference.rs re-exports. Typed output for town: `english::reference::back_reference(text, cx) -> Option<BackReference{topic:Arg (Thing|Name), asker:Asker::{Listener,Speaker,Unsaid}, rest:Option<String>}>`, and `BackReference::points_to(&mcl::Message) -> bool` (topic concept in an entity/event of the open question, "price" = an Amount role, or a name). Town next wave: for each open question of the pair keep those with `points_to(&open.asked)`; if exactly one, pass `Some(&open.asked)` as `referred` to `bind_referred`/`lapsed`, bind `rest` as the answer; `asker` says whose question (Listener = the one asked now). It reads `rest` as an ordinary line. Tests (5): both shapes with and without rest, dashes, non-pointers, `points_to` over three typed messages, name topic. goldens: examples.tsv / chart.tsv need 4 rows (K, wave 6, UPDATE_GOLDEN=1). Risk: example verdicts not run. Organic: yes (grammar construction + typed `Message`).

## Card 4 · O07.02 unseen verb by data · PATCHED_PENDING_VALIDATION
NEW `languages/en/verbs.txt` (`verb hand concept Give`), entry/overlay.rs (checked parser: verb of the table, no concept yet, has a valency, event of the legend, no duplicate; error carries line), entry.rs (`entries_for` maps through the overlay; `ENTRIES` unchanged). Tests (entry/overlay/tests.rs, 4): rows and the table stay; each refusal with its line; "I hand/handed/hands ... to X" reads as the same message as give (fillers never in a "hand" row); read-back whole. EXPECTED TEST MOVES (not mine): `families/tests.rs the_unseen_verb_has_no_concept_so_the_port_cannot_use_it_yet` (a tripwire that says to close O07.02 when `entries_for("hand")` has a concept; flip it); `verbs_with_a_valency_and_no_concept_are_pinned` reads `ENTRIES`, so it stays. Generation says "give" (the realiser picks the first verb of a concept). Organic: yes. Status of O07.02: closed once the tripwire is flipped.

# wave 5

Nothing compiled or run (RULES). All four cards are written as code and tests: 100% of W1 wave 5 by plan, validation 0%. Diffs: `diffs/W1-w5-card{1-back,2-quality,3-repair,4-B07B}.patch` (new files appended). New untracked files: reference/chart.rs, reference/repair.rs, reference/repair/repair_tests.rs, learn/form.rs, learn/form/tests.rs.

## Card 1 · back_reference organic · PATCHED_PENDING_VALIDATION
`reference/back.rs`: topic and asker are the words of the construction's typed slots `o` and `a` of the chart parse (new `reference/chart.rs`: `picked` = parse of the line as one of the named constructions, `said_under` = leaves of a labelled root kid; it uses `graph::alternatives_noted`, `tokens`, `with_grammar`, all already `pub(in english)`). No word position, no "about/asked/back/to" comparison; asker comes from `arg_of_text` (Addressee → Listener, Speaker → Speaker, no `a` slot → Unsaid). API and the five tests of `back_tests.rs` unchanged (read, not run). Organic: yes (construction name + typed slots). Risk: `tree.kid(0,"o")` assumes the slot is a direct kid of the root (true in grammar.txt).

## Card 2 · quality leftovers · PATCHED_PENDING_VALIDATION
Every `Mention {..}` literal in lingua already had `quality: None` (wave 4; town view.rs/episodes too). Added `ViewMention.quality: Option<mcl::Concept>` (legend row of the quality, neutral); `port/listener.rs` maps both ways (`Quality::mcl` / `from_mcl`), new `Loss::QualityWithoutWord(at)` when a view quality has no English word. Mechanical `quality: None` in `plan/contract_tests.rs:176` and `port/listener/tests.rs` (outside the card's list, same files as wave 2). Test: round trip fixture now carries `Quality::Red`; a loss test for a quality that is no word. Tripwire flipped: `the_unseen_verb_has_the_concept_of_the_data_row_so_the_port_can_use_it` (hand = Give). Town: `speech/view.rs` and anyone building `ViewMention` set `quality` (town builds none today).

## Card 3 · "Pardon?" vs "I don't follow." · PATCHED_PENDING_VALIDATION
grammar.txt: 6 constructions (`not-heard-pardon|sorry|again|missed`, `not-followed-follow|get`, all `means none`, 9 examples). NEW typed reader `english::reference::repair_request(text, &cx) -> Option<RepairRequest>`, `RepairRequest::{Repeat, Reword}` (the kind is the construction's). Town: `Repeat` = say the last line again whole (talk.rs `Meta::Repeat`), `Reword` = same proposition plainer or with more (`Meta::Reword`); W4 calls it before the ordinary reading. LIMIT (needs K/other lane): the ordinary reader still gives bare `Clarify` to "Pardon?", "I do not understand." (analyze/social.rs string table, W5 lane; the chart is the last reader) and the english `Act` has no `NotUnderstood`; so `talk::want` keeps old behaviour until W4 uses `repair_request`. Goldens: 9 example rows for examples.tsv/chart.tsv (K). Organic: yes. Tests: 3 in repair_tests.rs.

## Card 4 · B07B lingua side · PATCHED_PENDING_VALIDATION
NEW `learn/form.rs` (+tests, 6): `learn::bind(pattern, canonical, group, &cx) -> Result<Bound, Reject>`; `Hypothesis` gains `group` (the taught noun group) and `Hypothesis::bind(&cx)`; `learn::safe_hypotheses(text,&cx) -> Vec<(Hypothesis, Bound)>`; `Bound::check(&Message) -> Result<Concept, Reject>`; `Bound::say(&Message, &cx) -> Result<String, Reject>` ("Fancy a loaf?"). Bound only to a plain `AskIf`, positive, no modality, one entity slot; family view (read only) must carry the slot with a taking kind. `Reject`: Unread, Slot, Act, Event, Polarity, Modality, Time, Quantity, RoleOrder, Roles, Role, Filler{wanted,found}, Family, Wording, RoundTrip. Tests: taught "a drink", fresh loaf/axe said in a new context and read back; baker/inn refused by kind; ten typed mutations (polarity, modality, permission, tense, aspect, role order, dropped role, amount, act, party) each refused with its reason. Town (W2): keep `group` with the stored rule, call `bind` then `say` with the planner's message. Risk: reading of "Do you want a drink?" assumed `Ev Want` at the root; not run.
