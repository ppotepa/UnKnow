# UnKnow | Lingua graph pipeline and migration

**Execution prompt for the local coordinator · Rust workspace · 19 December 2026**

You are Sol, the integration owner in the local UnKnow checkout. This whole document is your assignment. Implement the migration with smaller agents. Start by inspecting the actual checkout. Continue through working code, tests, integration, comparison, documentation and retirement of superseded paths. A design review, a parser demo, one improved dialogue or green unit tests alone do not finish this assignment.

**Reference revision** · `2b3624b65e6e51c8c491edb799f0bff26191fd25` on `main`, reviewed statically. Treat names and paths as navigation aids. Local HEAD may be newer. Verify all assertions against it, especially the first failing stage of the Wina dialogue. Reuse newer work with evidence. Never rewind the checkout to this revision just to follow this plan.

**First integrated milestone** · A resident correctly answers a question about a named public place. A shopkeeper distinguishes selling from wanting to buy an unspecified item. The player corrects an interpretation, specifies the goods, interrupts the conversation and resumes. The result changes with the resident's knowledge and circumstances. An independent authorized sale still works in its supported direction. Nothing in the inquiry, correction or hypothetical branch moves money or goods.

**End state** · Typed conversation remains the game interface. A language package describes how to read and express meaning. A bounded graph represents the meaning of each move, its dependencies, unfilled roles, alternatives and evidence. The game decides what a particular person knows, intends, may disclose and can do. Each delivered answer changes only the appropriate participants' state. New combinations of known words, roles and constructions work without handwritten dialogue branches for each combination.

## How to use this prompt with small context windows

Sol owns the complete plan. Start with §§1–3, the P00–P05 rows in §8, §9 and the baseline in §11.1. Load a detailed contract when its packet becomes ready. Use §12 before accepting any milestone. Keep the file available by absolute path outside the checkout for later turns. Do not copy the whole document or the whole repository into every worker context.

| Assignment | Provide these sections plus only the local sources it needs |
|---|---|
| A · Language | §2, §4.1–4.2, relevant parts of §5, one §8 row, §9.2 and selected §10 fixtures |
| B · Town | §2, relevant stages from §4, the applicable §6 subsection, one §8 row, §9.2 and selected §10 fixtures |
| C · Evidence | §7 mode under test, one §8 row, §9.2, fixture IDs, §§11–12 and paths to the frozen inputs |
| Reviewer | Assigned contract, base and candidate diff, §9.3 reviewer brief, counterexamples from §10 and relevant §12 acceptance items |

Use a compact packet header with base SHA, branch, exact paths, allowed changes, downstream consumers, measured limit, failing fixture, expected result and one forbidden shortcut. Link to evidence instead of pasting long logs. For a smaller agent, one behavior plus its positive and negative checks is the preferred unit. Keep English language data and Rust module edits in separate assignments if they cross the write boundary.

**Milestone checkpoints** · P04 freezes evidence. P09 adds neutral observation. P15 proves read-only grounding. P19 demonstrates Wina in the game. P27 connects reasoning, time, narration and delivery. P31 tests transfer to a second family. P36 finishes the action inventory. P39 closes the migration after regression checks and unseen evaluation.

## 1. Operating contract for Sol

1. Read the applicable `AGENTS.md` files and `docs/FOUNDATION.md` §1 and §4 first. Then read `docs/masterplan.md` §§8–10, `docs/lingua.md` §§18–21, `docs/overmind.md` including the action inventory, `docs/gameplay.md` where gameplay or the probe is touched, `docs/probe.md`, `docs/profiles.md` if present, and recent `LOG.md`. Follow current owner decisions and active integration rules. In the reviewed tree the newer worker-branch rule in AGENTS supersedes the older no-commit lane description. Treat the user's explicit instructions as controlling.
2. Run `git status --short --branch`, `git rev-parse HEAD`, `git worktree list --porcelain`, `git branch --list` and `cargo metadata --no-deps --format-version 1`. Record the base, local changes, available agents, platform, toolchain, profiles, test tools and safe external paths. Preserve uncommitted changes. Isolate work from unrelated edits. If essential work exists only in a dirty checkout, account for it explicitly in the integration snapshot and never stage it as yours.
3. Reconcile this plan with active packets. Mark each instruction as present and verified, partial, missing, superseded or blocked with evidence. Use the existing masterplan as the project record. The packet IDs below are local scheduling labels. Map them onto A10 and N packets, retaining existing owners, dependencies and status. Reopen regressions with a reproducer. Avoid a second roadmap.
4. Before coding a mechanism, describe it in an existing brief, record dated decisions in FOUNDATION §4, specify the interface and acceptance contract, then commit that skeleton on the local integration branch. Keep project code, docs and game strings in English. Update the existing brief, masterplan status and LOG after integration. Check how the packet tables and graph are generated before touching them. No document per wave, no private repository names in tracked files, no raw campaign archives in the package. Keep this external prompt outside the project.
5. Own public interfaces, registration, cross-module glue, tests crossing boundaries, docs, review decisions and integration. Delegate focused implementation. Use a stronger reviewer where semantic authority or state mutation is involved. No push, publication, force cleanup, speculative rewrite of main or edits to other repositories. Leave the final reviewed result committed locally on a named integration branch unless the owner explicitly directs another destination.
6. Continue autonomously across packets. Resolve routine engineering choices using repository precedence and measured evidence. If a capability is unavailable, attempt valid local alternatives, record what remains unverified, keep independent work moving and withhold the corresponding release claim. Do not invent a green test, assume a historical failure is still present or count a deferred packet as complete. No cost figures in reports under decision 34.
7. Keep Rust's deterministic core. No wall clock, floating point, unordered map iteration, file or network access, threads or new unsafe code there. Random variation uses the existing seeded machinery and stable identifiers. Keep platform operations in adapters. Prefer existing crates, compiled data and the standard library. Any new shipped dependency requires written justification and measured size. Record both release sizes and deltas against the actual baseline and the approximately 500 KB package goal. Baseline already exceeds the goal. Do not hide further growth.
8. Preserve existing NPC autonomy, attention, language proficiency, the typed UI, simulation, golden compatibility and old profiles. No runtime LLM, external service, embedding model, runtime YAML interpreter, generic database, new combat system or global tick-by-tick replanning is required. Do not transfer authority to a language model. Existing world validators remain decisive.

## 2. First reproduction and diagnosis

Run the following exact input through the real player path, retaining punctuation, whitespace and lowercase `im`. Use the original save/seed if available. Otherwise pin a deterministic shopkeeper fixture, including the resident ID, player ID, profession, actual workplace, schedule, inventory, permissions, balances, needs, memories, time, audience, seed and waits. Record that this is a controlled analogue. Never depend on the name Wina existing in a random world. Keep an unmodified transcript and a separate forced-misunderstanding fixture so the correction is exercised even after the initial bug is fixed.

```text
Hi.
What is your name and how old are you?
What do you do ?
What do you sell?
What do you sell in the store?
Do you want to buy something?
No, im asking if you want to buy.
```

Reported symptoms are two equivalent empty-stock lines, “Do you want to buy?” addressed back to the player, generic confusion and departure. Treat each separately. A natural departure can be correct if the scheduler and current obligations justify it. Identify whether the player was heard before judging the reply.

**Check all of these paths before editing grammar.**

- `languages/en/grammar.txt` has `to-infinitive-question` with `means none`. This says what this construction emits. It does not characterize the entire reader.
- `languages/en/turns.txt` defines `Offer`, `WillBuy`, `Buy`, `Ware`, `ask-buyer` and a pronoun variant. `english/dialogue.rs` limits the item classes. `english/moves.rs` maps `Goods::Bid` to `AskIf + Buy` with Addressee and Speaker. Track when this incorrectly adds a seller or collapses a desire into a bid.
- `english/analyze.rs` already maps `something/anything` to a generic thing with `Det::Some`. In its infinitive path the inner verb may be stored in `Content.thing` and the object in `patient`. Trace the actual tokens, complement, polarity, act, agent, patient, thing, owner, quantity and time. Check both MCL projection and compatibility realization. Retain the difference between existential and free-choice or negative-polarity readings where relevant.
- `town/src/speech/interpret.rs` has `ExchangeView::bind`, a fallback to `subject()` and a `WhichItem` route. Determine whether an old subject is being inherited. `reply.rs::bid_for` requires a thing, uses `motive::needed_kind` and personal funds. A generic question about willingness is not yet a bid for a particular lot.
- `reply.rs::wares` builds a list of up to three goods from `would_sell` and can return `NoWares`. Trace the place restriction, stock, reasons and what was already said. Distinguish usual assortment, current saleability, stock at a particular place and a request to repeat. A job title alone proves none of them.
- Inspect `reply::respond_to` on preview and at speech time, selected parts, `speech/wording.rs`, `Wording.lost`, actual listener delivery, clarification consumption and floor/schedule exit. A correct graph can still be reversed by perspective realization or overwritten by a fallback.

Report the earliest divergent stage, downstream symptoms and a minimal test for each. If the current build already passes, preserve the case as a positive control and find a related failing contrast. Do not add a string match for Wina or her questions.

## 3. Source map and migration seams

Paths below start at `crates/` unless prefixed with `/` for the repository root. Read code and existing tests before assigning files.

| Surface | Retain and verify | Migrate toward |
|---|---|---|
| `grammar/src/{lib,chart}.rs` | Compiled constructions, Earley chart, alternatives, integer penalties, `expectation_search`, incomplete results | Reusable syntax expectation handles, deterministic tie retention, labelled captures |
| `/languages/en/{grammar,turns,complex}.txt` | General syntax, dialogue forms, composed questions have different entry points | One validated package with shared IDs, compatible views and indexes |
| `lingua/src/english/{entry,lexicon,irregular,morph,frames,roles}.rs` | Lemmas, alternate spellings, valency, inflection, prepositions, default roles | Sense records, generated lookups, typed attachment rules |
| `lingua/src/english/{graph,constructions,analyze,read,reference,sequence,intents,dialogue,composition,moves}` | Multiple producers, repairs, paraphrases, child spans, gaps | Provenanced alternatives behind a single adapter contract, then remove overlapping priority branches |
| `lingua/src/plan/mod.rs`, `english/port.rs`, `english/speech.rs` | `LanguagePort`, `Candidate`, `Readings`, `Gap`, `Wording`, `read_direct`, `read`, `word_in_turn`, `word`, `clarify` | Extend the live port compatibly. Verify the separate `Language` trait's consumers before consolidating |
| `lingua/src/concepts.rs`, `english/adapt.rs`, `mcl/{mod,table,legend,dict,valid,canon,bytes,text,gist}.rs` | Distinct concept spaces, canonical messages, closed roles, dictionary, wire validation and projections | Explicit mappings and loss reporting. Keep viable existing MCL graphs |
| `town/src/lib.rs`, `speech.rs`, `speech/interpret.rs` | `Life::say`, `say_inner`, `Chat::say_with`, `route`, `interpret`, `bind_questions`, `interpret_one`, `engage`, `tick`, `speak` | One decision per eligible listener, one selected plan, one effect boundary |
| `town/src/{attention,conversation,turns,features,context,intention}.rs` | Hearing, active addressee, speech modes, intent rules, reference and turn state | Per-listener snapshots and one owner for every state update |
| `town/src/{reply,answer,motive,board,handle,living,ledger}.rs`, `answers/` | Eligibility, stock, hours, prices, actual validators and accounts | Evidence-backed query results, constrained methods, explicit blockers |
| `kernel/src/time.rs`, `town/src/{memory,episodes}.rs`, `answers/{day,time,recall}.rs` | Game calendar, observations, recalled episodes, precision, attribution | Shared temporal resolution and event identity |
| `town/src/speech/wording.rs`, `town/src/delivery.rs`, `lingua/src/english/{lead,response,realize,compose}.rs` | Reply parts, plan retention, variation, hearing and delivery guards | Semantic reply acts, per-part coverage and delivery receipts |
| `/scripts/`, `/docs/dialogs/`, headless and game adapters | Real chat, lab/deed trace, campaigns, terminal, native probe | Paired diagnostics at the same decision points without changing state |

Inventory every direct English call in Town, every registered port implementation and test double, every path bypassing the port, and every public enum consumed by simulation, save, trace or corpus code. Record caller, producer, consumer, guard, ambiguity policy, state writes, loss, tests, replacement and retirement condition. Search across the workspace, including `include_str!` data and feature-gated paths. A file name is a starting point, never proof that a path runs.

## 4. Pipeline contract

A conversation is a sequence of state transitions. Each audible input produces zero or more listener-specific interpretations. Generation may happen later and under changed world conditions. A turn can contain several moves, and one move can span several turns. A graph may be represented as compact arrays with typed IDs. Never force simple indexing, inflection or arithmetic to allocate unnecessary graphs.

```mermaid
flowchart TD
    A["Route and hear"] --> B["Read candidate graphs"]
    B --> C["Compose and bind roles"]
    D["Delivered thread"] --> C
    C --> E["Resolve accessible evidence"]
    F["Resident view and clock"] --> E
    E --> G["Choose response or silence"]
    G --> H["Schedule pending response"]
    H --> I["Recheck preconditions"]
    I --> J["Guarded execution if authorized"]
    J --> K["Realize supported parts"]
    K --> L["Deliver per listener"]
    L --> D
```

| Stage | Reads | Produces | Must preserve |
|---|---|---|---|
| S00 Route | Utterance, stands, attention, language profile | What this listener actually heard, eligible scope | Blurring, missing words, addressee, overhearing, silence |
| S01 Lex | Heard bytes | Lattice of tokens, senses, feature bundles, gaps | UTF-8 byte ranges, original and normalized forms, source mapping |
| S02 Parse | Lattice, compiled package | Complete and partial derivations, typed captures, open paths | Agreement, alternatives, rank, truncation status |
| S03 Compose | Derivations | Move graphs, MCL projections, scope, role requirements | Polar/WH force, time, negation, modality, embedding, source |
| S04 Bind | Moves and addressed thread | Ranked bindings, repair proposals or explicit gaps | Identity, turn provenance, role constraints, no hidden context |
| S05 Ground | Bindings, allowed knowledge, temporal query | Facts, claims, method candidates, unknowns, proof references | Visibility, freshness, certainty, admissibility |
| S06 Decide | Grounded alternatives, needs, relationship, floor | Meaning-level response, refusal, clarification, delay, silence or eligible action request | NPC autonomy, authorization separate from meaning |
| S07 Schedule | Chosen interpretation and response | Pending item, immutable anchors, due tick, preconditions | Preview is side-effect-free with respect to the world and shared dialogue |
| S08 Revalidate | Pending item, current view | Fresh plan, blocked plan or single validated execution result | No retargeting, no duplicate execution, correct account |
| S09 Realize | Selected parts, outcomes, language and style | Text and exact expressed meaning per part, losses | Perspective, terms, units, tense, attribution |
| S10 Deliver | Rendered parts and actual hearing | Per-listener receipts and bounded state deltas | No unheard facts, offers, or implied assent |
| S11 Retain | Receipts, observations, actual effects | Updated thread, expectation transitions, memory, trace | Single writer, idempotence, bounded storage, deterministic hash |

S00 and S10 already have game-specific routing. Integrate there. Do not feed outgoing words back through the pipeline as fresh player commands. Preserve the existing order where `Chat::apply` can precede realization. Prepare critical wording coverage before any effect and realize the actual outcome afterward. If the recipient leaves, check the existing eligibility rules. If an effect has already happened, record it accurately even when speech fails. Never undo or repeat an executed deed merely because a line was unheard.

### 4.1 Interfaces to freeze before delegation

The following notation is a proposed contract, not Rust code to paste. Choose the smallest compatible extension after inspecting local types. Use stable IDs across turns and local arena indices within a read. No references into scratch storage may escape into `Pending`, `Conv` or saves.

```text
TurnKey          = (conversation, utterance, speaker, listener, heard_at)
ReadInput        = (TurnKey, heard_text, original_span_map, language_profile, permitted_context)
MoveKey          = (TurnKey, clause_order, local_move)
MoveGraph        = (moves, labelled_links, scoped_arguments, open_slots, source_ranges)
ReadingCandidate = (origin, derivations, MoveGraph, messages, losses, requirements, rank)
Binding          = (slot, typed_value, source, confidence, valid_interval, visibility)
Proof            = (claim, polarity, support_ids, source_kind, observer, time, guards, status)
Decision         = (selected_move, response_acts, reasons, optional_action_request, preconditions)
PendingView      = (move_key, frozen_input, resolved_participants, time_anchor, due, dependencies)
ExpressedPart    = (part_id, message_ref, semantic_coverage, text, losses, audience)
Receipt          = (part_id, listener, received, understood, fresh, complete, tick)
Update           = (owner, key, required_receipt_or_occurrence, change, deduplication_key)
```

- Preserve `LanguagePort` object safety and current call sites. Add a defaulted extension or narrow adapter only where the current shape loses information. Keep parallel arrays keyed by stable candidate identity if extending every struct literal is too costly. Use the existing `Candidate.source`, `meaning`, `confidence`, `Readings.gaps` and `Wording.lost`. Map the legacy `Span` safely with checked conversions. A declined adapter, a failed conversion and an ambiguous reading are different results.
- Each language model implements reading as a graph of constructions and realization as a graph of choices over the same semantic roles. Put English spelling, agreement, articles, formality and pronoun selection in the English adapter. Keep grammar language-neutral. Use an alternate test adapter with different word order and vocabulary to exercise both directions through the real Town seam. No second production language is required.
- Separate a syntax gap from an explicitly indefinite value, a role asked by the player, an anaphor awaiting a referent, a missing world fact, a forbidden disclosure and an unsupported operation. Preserve unknown, conflict, refutation, stale evidence, unresolved tie and resource exhaustion separately. Private reasons stay internal. A generic public answer may be appropriate.
- Pass bounded read-only views. Keep language code independent of Town, money, live inventory, credentials, permissions and player actions. The world supplies evidence and validators through existing core-owned boundaries. Avoid cyclic crate dependencies. Use current action handlers as authorities. A parser can propose a reading but cannot call a world executor.
- Keep one coherent semantic record. MCL Message carries representable propositions. Move links and typed slots carry discourse, span and loss information that does not fit the wire. Derived `Gist`, compatibility `Content` and surface text cannot override the selected proposition. Compare their effect on old routing during migration. Do not coalesce candidates just because their Gists or normalized text compare equal.
- Define a no-op trace sink and adapter-side collection. No debug string allocation in normal hot paths unless measured and justified. Do not persist trace-only data in hashes or saves. A trace toggle cannot change the selection, consume a random draw or advance time.

### 4.2 MCL compatibility and extension rule

At the reviewed revision `MAX_NODES=32`, `MAX_DEPTH=6`, `MAX_NAMES=4`, `NodeId(u8)`, `Concept(u16)`, 15 canonical roles and `And/Or` arity 2–4 apply per message. Read actual definitions. Use `legend` and `dict` APIs over hardcoded counts or casts. Validate required alternatives and allowed roles in `mcl/valid.rs`. Keep existing concept ordinals, `Role::ALL`, operator codes, canonical order, byte version and old save readers stable. Verify whether chat state is persisted, hashed, reconstructed or transient, then test each actual mechanism.

1. Prefer existing graph nodes. Try `AskIf → Want(Agent=Addressee, Topic=Buy(Agent=Addressee, Theme=generic Thing))` for Wina. Reuse the participant node. Preserve the existential constraint on Theme. Leave optional Source absent until supported. Use the existing valid representation chosen by the local canonicalizer. Assert validation, canonical bytes, text round trip and semantic equivalence through the reader and realizer.
2. Exchange mapping is perspective-dependent. `Buy.Agent` is buyer, `Buy.Source` can identify seller, `Sell.Agent` is seller, `Sell.Recipient` can identify buyer. Theme is the good and Amount must retain unit and meaning. The compatibility field `patient` is not a universal mapping. Distinguish item count, price per unit, total, offer, settlement and attributed report. Record the event once.
3. For structures exceeding message limits use bounded sets of valid messages linked by move IDs. Preserve quantifier, condition and negation scope. Do not split a guarded proposition into unguarded actionable messages. If exact projection is impossible, retain a typed loss and prohibit an effect. Never relabel Fight as Attack, Ally as Patient or Opposition as Source just to pass validation.
4. If a distinct persistent concept really is needed, Sol owns the design decision, compatibility fixtures and append-only mapping or versioned reader. Cover `table`, `legend`, `dict`, validation, canonicalizer, bytes, textual notation, edit/compare, projection, traces, save and hash consumers. Provide old-reader/new-reader behavior, representative old bytes and rollback. A local discourse role need not become a wire role. Fail explicitly if a required migration cannot be made safe.
5. Handle malformed references, duplicate roles, cycles, invalid arities, out-of-range IDs, invalid byte ranges, unsupported senses, repeated IDs and projection loss in tests. Bound conversion work. Equivalent graphs with renumbered nodes must compare equally, while distinct unresolved roles must remain distinct.

## 5. Metadata, expectations and composition

### 5.1 One compiled language package

First inventory all lexical, paraphrase, agreement, formula, valency, question, follow-up, conjunction and realization entries. Include `data/intents.txt`, Town's intention data and the construction inventory wherever local HEAD places them. Preserve old examples as tests. Name one authoritative location per fact. Keep the existing package files as coordinated views where appropriate. Avoid a duplicate lexicon and a fourth competing parser.

Compile metadata into stable tables, indexed by surface and features, lemma and sense, head family and relation, first token, and act plus concept for generation. Reuse `Grammar::compile` and existing initialization or build machinery. A tool may read files. The deterministic core receives compiled or embedded data. Resolve IDs at compile time or bounded initialization. Never parse every descriptor once per resident or per turn. Prove that a data-only change reaches both the right test suite and a fresh engine.

**Example descriptor semantics** · Adapt these to the existing DSL. Lines below illustrate information to encode, not existing grammar syntax.

```text
family Exchange   roles Buyer:Person Seller:Person Goods:Tradable Price:Money Site:Place
view Buy          event Exchange  agent=Buyer source=Seller theme=Goods amount=Price
view Sell         event Exchange  agent=Seller recipient=Buyer theme=Goods amount=Price
sense buy.01      view Buy        forms buy buys bought bought buying
sense purchase.01 view Buy        register formal   inflection regular
control want.to   subject=matrix.agent  inner.agent=matrix.agent  content=inner
attach buy.from   head=Buy        relation=from child=Person   bind=Seller
attach buy.at     head=Buy        relation=at   child=Place    bind=Site
attach buy.for    head=Buy        relation=for  child=Money    bind=Price
attach buy.for2   head=Buy        relation=for  child=Person   bind=Beneficiary
slot indefinite   type=Tradable   explicit=yes  resolve_from_focus=no
generate want.q   force=polar     predicate=Want content=controlled_infinitive
```

Define sense-specific synonyms, optional base concept, family membership, type hierarchy, semantic roles, constraints, cardinality, realizations, morphology, register, ambiguity policy, provenance and positive/negative examples. A word can have multiple senses. A sense can belong to compatible categories. Use existing `Rel::KindOf`, `is_a` and related APIs where appropriate. Distinguish a lexical alternative from a taxonomic parent, converse viewpoint, causal relation and loose association. `SoldBy` can suggest a referral but never establishes stock. `Buy` and `Sell` can describe the same completed exchange from opposite views. They are not synonyms. Acquisition alone entails no payment.

Validate missing IDs, cyclic inheritance, conflicting defaults, impossible slot cardinalities, unreachable or duplicate productions, missing capture labels, unbounded nullable repetition, invalid feature sets and ambiguous generation choices. Reject or resolve conflicts explicitly. Error diagnostics should identify package, record, source and reason. Emit a sorted coverage inventory of read-only, write-only, round-trippable and unsupported concepts. Prove a new synonym and a new legal complement ordering work by changing data and tests only.

### 5.2 Expectation lifecycle

Use a common contract with different lightweight representations per layer. Bind expectation identity to the derivation or conversation move that created it. Do not keep chart indices across turns.

| Layer | Example | Completion rule |
|---|---|---|
| Token and syntax | `the`, `against`, `to` | Grammar state supplies compatible next classes or a child phrase |
| Construction | `I want to …` | Typed subordinate action with controller and scope |
| Event | `buy something` | Explicit indefinite satisfies a query, concrete terms required for an executable purchase |
| Clause | `If you sell it …` | Consequent remains under the conditional |
| Conversation | `How much?` | Price or quantity supplied only by a matching addressed topic |
| Commitment | `tomorrow morning` | Time attached to the right proposition. A real obligation is created only by the existing commitment system |

Each requirement has an owner, role, allowed types/features, min/max, strict or soft status, purpose, scope, source span, compatible continuation, expiration policy and reason for closure. Lifecycle: open → filled, suspended, expired, abandoned or superseded. Resume only if the original pair, topic, permitted evidence and time still match. Clarification is a dialogue move that points to a gap. It never prolongs an offer, grants permission or changes a deadline.

Reuse existing chart expectations for syntax, including terminal, path and construction identity, incomplete flags and limits. Promote only selected, relevant semantic gaps into dialogue state. Do not turn every optional preposition into a follow-up question. Do not carry private alternatives into shared memory. Hard checks reject incompatible types, impossible identity, scope violations and inaccessible sources. Soft preferences rank explicit language, safe referents, accessible recent evidence, topic and grammatical quality. Keep syntax independent of whether the statement is true. Record integer scores and reasons. Use a stable final order for presentation. If distinct roles, prices, identities or consequences remain tied, ask the smallest useful question or preserve an unresolved reading.

Start with existing limits. For new structures use explicit experimental caps, for example 8 active moves per addressed thread, 4 suspended topics, 16 live semantic alternatives per move, 4 levels of method search and 64 expanded method states. These are tuning candidates, not repository constants. Measure before fixing them. Track overflow and never erase a meaningful tie through truncation. Exhaustion returns an incomplete result. A larger search budget cannot authorize a deed while uncertainty remains. Test cap−1, cap, cap+1 and cyclic inputs.

### 5.3 Relations, scope and conjunction

A preposition introduces a typed complement. Evaluate head sense, attachment site, child type, governing construction, filled roles and available context. Let one phrase attach to a noun or an event when both are supported. Decompose `I traded flour with Elna for a sack of grain at the market yesterday` into one exchange with distinct goods, counterparty, consideration, place and time. Preserve money versus barter and quantities even if legacy MCL loses details.

| Input fragment | Candidate meaning and required contrast |
|---|---|
| `fight John`, `fight against John` | Opponent if the combat sense applies. Keep direct and prepositional forms distinct in syntax |
| `fight with John` | Possible opponent or companion. Keep a tie unless another cue resolves it |
| `fight alongside John against Mara` | Explicit ally and distinct opponent on one event |
| `fight with a sword` | Instrument, conditional on sense and item type |
| `fight in the forest / in winter / in a battle` | Place, time or containing event |
| `fight for John / for freedom / over food` | Beneficiary or allegiance, purpose, disputed object |
| `fight against hunger` | Abstract opposition. No person, attack or automatic deed |
| `lean against a wall / vote against a plan / protect against rain` | Support surface, stance or threat. Use as contrast tests, allow unsupported heads explicitly |
| `trade with X / in wheat / in town / at the inn` | Partner, goods class or location, resolved by type and syntax |

At the reference revision `frames.rs` knows a few fight forms, `entry.rs` has a fight entry without a mapped concept, `roles.rs` lacks `against` and a default `with` reading can be misleading. Verify the rest of the lexical and MCL inventory. Add a grounded descriptive sense through the approved mapping. If there is no corresponding world handler, permit questions and attributed reports while marking execution unavailable. A quoted allegation of fighting is not an observed assault.

Represent coordination and subordination as labelled links with child order, source, explicit versus inferred status and scope. Cover `and, or, but, because, so that, if, unless, before, after, while, although`, reported speech, embedded questions, contrast, elaboration and correction. Preserve the direction of cause and time. Mark a claimed cause as a claim. Temporal order alone proves no cause. Avoid reducing `unless` or contrast to a different operator without preserving semantics. Handle shared subjects, ellipsis, relative clauses and pronouns. Extend the current two-part `bind_questions` result before allowing longer chains. Keep every accepted child or an explicit omission reason. A hidden third clause cannot escape an informational wrapper.

## 6. Conversation, world and response policy

### 6.1 Thread and repair

Build on `Chat`, `Conv`, `Turns`, attention and the existing per-listener context. Inventory the readers, writers and expiry of `ctx, refs, mentions, locations, follow_topic, anchor, claim, reports, clarification, exchange, quote, open` and the pending queue. For each field assign one write owner, one authoritative representation and one migration test. Keep active context keyed at least by conversation, speaker, listener and move identity. Handle group audiences explicitly. A bystander gets only what their own perception permits. Preserve `Chat::hash_into` semantics, including bounded retained state that can affect future behavior.

Model the following distinctions in code and fixtures.

| Form | Binding policy |
|---|---|
| `buy flour` | Named type, no implied lot, price, count or owner |
| `buy my flour` | Claimed possessive, check ownership separately before action |
| `buy it` | Needs a compatible salient referent within scope |
| `buy something` | Explicit indefinite, no automatic inheritance of prior merchandise |
| `buy anything` | Free-choice or polarity-sensitive under the governing operator |
| `want to buy?` | Ellipsis or general willingness, recover only licensed missing roles |
| `what did you buy?` | Requested theme of a past event, not an offer |
| `buy a zorb` | Unknown lexical item or outside-domain class, preserve the span |
| `I didn't say I would buy it` | Denial of a reported statement with embedded content |
| `You, not me` | Candidate role repair only if anchored in a compatible recent move |

For `No, im asking if you want to buy.` normalize permitted contractions with reversible ranges. Identify a rejection of the previous interpretation and a restated embedded question. Keep negation scoped to the rejected interpretation. Recover the original questioner and addressee from the identified thread. Preserve the explicitly stated buyer, unresolved object and time. Replace only the contradicted binding in the active move. Link the revision to its source. Keep a historical record of what was actually said. Do not silently rewrite an event, previously delivered words or an executed action. Re-evaluate the corrected question as information only. If there are multiple candidate targets, ask which was meant. With no prior target, read a self-sufficient restatement normally or clarify. Never treat a leading “No” as a blanket cancellation, a confirmation as consent to a stale price, or quoted speech as a repair instruction.

Preserve `graph::complete` restrictions on control tokens, independent sentences and short fragments. Keep the existing single-use `take_clarification` contract where applicable. Soft discourse expectations can outlive that slot under their own rules. Test topic changes, requests to repeat, explicit abandonment, departure, interruptions, delayed delivery and switching listeners. Resume a suspended topic only when the evidence and identity permit it.

### 6.2 Read-only grounding and methods

Use a snapshot of knowledge permitted for this mind at this time. Keep actual world state, directly observed events, another person's testimony, inferred facts, current belief, private motives, proposals, intentions and hypothetical branches distinct. Retain the game's existing ability to withhold information or intentionally deceive under explicit policy. A deceptive utterance must carry its authorized policy reason in the private trace. It cannot manufacture evidence, create a true event, expose secrets or teach the speaker its own lie as a fact.

Define a small query result with bindings, status, time scope, provenance, authority, freshness, known blockers, disclosure decision and alternatives. Existing validators remain the only execution authority. Querying the world to validate a transaction does not make hidden information available to the speaker. Never infer facts from job labels, titles, proximity alone, a quoted line, a scheduled task or an affordance. A resident may answer “I don't know” even when a global debugger knows the answer.

Implement three bounded operations, with distinct result types.

1. **Answer search** fills a requested role from accessible facts and actual observations. Resolve a named inn through known aliases, optional article, case, recently delivered title, known location and public access. Preserve duplicate titles and unknown or private places. Separate “the shop near the inn” from the inn itself.
2. **Method search** works backwards from the desired effect via alternative methods, each with conjunctive prerequisites. For obtaining bread consider buying, receiving and baking only where supported. Show feasible, blocked and unknown prerequisites without mutating state. A suggestion to ask a baker is an information step, never proof of a loaf.
3. **Consequence search** follows declared effects from a hypothetical step in an isolated branch. Carry all assumptions forward, block unsupported inference and never write real memory, reservations, offers or commitments. Validate only when a later independent authorized action is actually executed.

Memoize with resident, goal, role bindings, evidence revision and time scope. Mark active subgoals to break cycles. Invalidate on relevant ownership, funds, location, stock, permissions, time, quote and knowledge changes. Score with deterministic integers. Return the best unresolved reasons when search runs out. Include tests that duplicate reports retain their original source, contradictory evidence is visible, and hearsay cannot become independent confirmation by circulating between two people.

### 6.3 Calendar and memory

Reuse `kernel::GameTime`. The reference calendar is u64 game seconds, day 0 of spring in year 0, four seasons of 28 days, 112 days per year. Human day display can be one-based. Inspect `answers/day.rs::Day::resolve`, `answers/time.rs`, `board::public_hours/store_hours`, commitments, schedules and `memory::{When,Ev,Cue,Memory::recall}`. Keep a single conversion authority. Check u64 seconds to u32 days and u16 minutes, precision loss and overflow. No host dates or invented Gregorian months.

- Represent instants, half-open intervals, durations, deadlines, recurring windows and unknown precision. Define anchor time, speaker, location if needed, resolution, source and inclusive/exclusive boundaries. Prefer existing schedule semantics. Use checked arithmetic and report before-world-start or overflow distinctly.
- Cover now, earlier today, yesterday, tomorrow morning, in two days, three days ago, last/next season, this year, before/after, since, until, during, when open and time remaining. Use only supported calendar units. Document missing units and ask for clarification when they are material.
- Freeze deictic expressions at utterance time. A reply after midnight must retain the original date. Recompute time-sensitive availability at decision or delivery as required. Retell a past quote with its original anchor. Distinguish intended date, event timestamp, observed time, recorded time, time of saying and time of answer.
- Test day 0 yesterday, 23:59:59 → 00:00:00, day 27 → 28, day 111 → 112, closing time, elapsed offer, simultaneous events, partial day recall and an event near a minute boundary. Verify display and retrieval. A plan for tomorrow is not a recorded deed.
- Keep full transaction messages and event identity. A Gist may omit price. Distinguish `Did, Got, Saw, Heard, Told` as supported by HEAD. For a daily account select actual accessible events, preserve temporal ordering, avoid invented links and support interruption, a clarification about a person, resumption and a question referring back to the first event. A short honest account is valid with sparse memory.

### 6.4 Decision, execution, realization and delivery

1. Preserve current `Organic` settings, `SpeechMode`, player versus resident origin, `grammar`, `intent`, `repair`, attention and blurring checks. Run read/ground comparison only at the already selected listener seam. Calling `Life::say` or `Chat::route` twice on the live game changes state.
2. At `engage` preview from a read-only view. At `speak` verify current conditions and replan as required. These two calls to `respond_to` must not apply two updates, compound learning, renew offers, duplicate social reactions or lose the original question. Use the existing scheduler. Preserve decisions to decline, hold or leave.
3. Put an explicit information-only barrier around inquiries, corrections, quotes, reported and conditional speech, nested and coordinated informational moves, uncertain alternatives and incomplete readings. Preserve current request/offer handling for independently supported actionable inputs. Do not allow an actionable fragment inside a larger unsupported utterance to escape. An utterance can be a social event without being a transaction.
4. Distinguish willingness, request for details, appraisal, quotation, assent, execution and receipt. Validate quote identity, participants, exact lot, owner, quantity, unit, total, account, visibility, freshness, access, capacity, funds and permissions just before a real deed. Reject stale or substituted lots. A confirmation of understanding cannot settle a purchase. Keep the actual `DeedTrace` outcome and check atomic conservation of stock and funds.
5. The reviewed `Deed::Sell` path sells from the NPC to the asker. A resident saying “I might buy your flour” must not drive that executor in reverse. Keep the reverse inquiry, need and potential bid conversational unless an existing correctly directed authorized handler is verified. For the supported sale verify `would_sell`, `in_stock`, `seller_of_stock`, `handle::vet` and personal versus workplace ledger paths. If reverse execution is absent, mark it unsupported and keep it outside this language migration.
6. Build a response graph of semantic acts such as answer, contrast, correct, ask for a missing role, decline, refer, explain a blocker, acknowledge, resume or close. Select evidence and disclosure in Town. Choose English words, tense, pronouns, ellipsis, register and variation in Lingua. Recenter `I/you` for the new speaker without changing bound IDs. Preserve the holder inside reported speech. If wording loses a critical role, use an explicit shorter rendering or defer. Never spend an unexpressed quote.
7. For repetitions compare the normalized question, requested scope, previously delivered parts and changed evidence. Prefer useful new information. If none exists, concise repetition or an honest limit is valid. Do not invent a delivery date, usual stock, friendship, quantity or reason to sound natural. Use personality, current need, anxiety, suspicion, trust, fatigue and urgency only where the existing mind exposes them. Express differences through choice, disclosure, brevity and follow-up, not random filler.
8. Select retained reply parts once. Keep main answers, selected operation, wording and receipt aligned by identity. Record whether each listener received, understood and learned each part. Reminders, reports and repeated prices must not create new offers. Unsaid parts stay private. Actual world occurrences are recorded independently of dialogue delivery. A silent or interrupted turn may still leave a fact observed by a witness.

## 7. Migration protocol for every family

Use one coordinator-owned migration table keyed by family, capability and profile. Instrument the existing branches first. Avoid a new matrix of permanent independent booleans. Modes below describe behavior and can live entirely in test tooling until a family is ready.

| Mode | Live authority | How to advance |
|---|---|---|
| Legacy | Existing code | Frozen cases, baseline trace and known losses captured |
| Observe | Existing code | New pure interpretation on the same immutable input, state identical with diagnostics off/on |
| Compare | Existing code, plus isolated process replay | All semantic, operational and wording changes classified, safety invariants pass |
| Selected | New route for explicitly covered structures | Compatibility fallback only for declared unsupported coverage with reason counters |
| Primary | New route across the family | Paired campaign, controlled state variation, profiles and rollback verified |
| Retired | New route only for proven coverage | Remove dead producer and obsolete glue, rerun gates and measure size |

Use one writer at every step. A new interpretation reporting ambiguity, an unknown fact, denied access, stale evidence, incomplete search or a refusal must not fall through to a more permissive legacy branch. Once a move is selected, no second interpretation may execute it. If an opaque compatibility branch is impure, compare it in a separate replay process. A production rollback restores the previous family route at a safe session boundary. Never rerun a completed turn or duplicate a deed to roll back. Verify the prior build can load supported saves or retain a tested migration path.

For each family keep an entry like the following in the integration evidence, outside shipped data.

```text
Family / capability / profile
Old entry points and conditions
New source of meaning and active mode
Legacy fields still consumed and known losses
State owner, receipt conditions, time and invalidation
Fixtures, baseline SHA, candidate SHA, evidence paths
Observed calls, fallbacks by reason, ambiguity and truncation counts
Changed results: justified fixes, regressions, unresolved
Rollback command or configuration actually tested
Removal decision, owner, supporting review
```

Test retirement by disabling the old route for migrated cases. Observe zero reliance on it there, including repairs, alternate wording, repeated, delayed and noisy inputs. Search for direct callers, duplicate data and hidden profile dependencies before deletion. Keep a compatibility reader for historical saves as needed. Remove obsolete explanation strings, flags, projections and fallback branches only after their consumers move. Never delete a legitimate gameplay policy merely because it was formerly reached by a special-case utterance.

## 8. Execution graph and delegation

Sol owns integration, interfaces and design decisions. A = Luna A for grammar and language. B = Luna B for the resident, world projections and conversation. C = Luna C for instrumentation, tests and reproducibility. Reviewers are independent of the author. A row is a delivery contract. If it crosses module boundaries, split it into smaller single-module assignments under the same ID with suffixes. Sol wires the pieces. Never give one worker every path in a row.

**Scheduling rule** · Run rows whose dependencies are accepted. Start independent A, B and C tasks in parallel when their write sets are disjoint. Keep one active implementation owner per file. Treat two different edits to `speech.rs` or `reply.rs` as serial even in separate worktrees. Keep baseline tooling in its own window. Do not mix builds and tests with an open implementation window. Run validation jobs sequentially under the repository limits. A wave closes only after review, integration checks and the evidence entry. Use the existing masterplan dependencies as additional constraints if HEAD is stricter.

| ID | Owner | Needs | Output and acceptance test |
|---|---|---|---|
| P00 | Sol | — | Preflight, revision map, status of N0–N14 and A10.1–12, safe worktrees, fixture rubric and holdout custody. Freeze the baseline protocol, budget policy and plan before behavioral changes. |
| P01 | C | P00 | Check or extend existing runner in isolation. Preserve raw first runs, detect missing traces, refusals, crashes, timeouts and altered manifests. Verify diagnostics neutrality. |
| P02 | A | P00 | Read-only inventory of lexical and construction sources, mappings, graph limits, metadata duplicates, direct calls and alternate language tests. Return linkable source evidence. |
| P03 | B | P00 | Read-only inventory of active world variants, speech routes, state ownership, effect timing, privacy and temporal conversions. Identify real shop and named-inn controls. |
| P04 | Sol | P01 P02 P03 | Run untouched baseline, original Wina lines and forced repair, archive paired inputs. Identify failure stages. Map executable, knowledge-only, proposed and missing operations. N0–N2, A10.1. |
| P05 | Sol | P04 | Freeze S00–S11 contracts, invariants, candidate identity and loss rules, profile rollout and read-only views. Compile compatible defaults and test unchanged legacy callers. N4, A10.2. |
| P06 | C | P05 | Adapter trace formatter and normalized comparison. Detect a synthetic role swap, changed compatibility field, missing receipt and unauthorized action even if text is equal. |
| P07 | A | P05 | Validate concept IDs, lexical senses and family relationships. Build data inventory with generated round-trip examples, alias collision and invalid metadata tests. N3. |
| P08 | B | P05 | Isolate immutable listener and conversation snapshots. Test addressed versus overheard versions of identical text, blurred speech and a stale open topic. |
| P09 | Sol | P06 P07 P08 | Join observer at the real route after perception. Cover direct, composed, fallback and non-player routes. Prove old decisions, state, RNG and transcripts unchanged in observe mode. |
| P10 | A | P09 | Compile typed syntax expectations, captures and attachment metadata. Preserve grammar ties, incomplete flags, normalized byte spans and unknown children. Test attachment order and nested PPs. A10.3. |
| P11 | B | P09 | Bind public place IDs and recent addressed place mentions. Test optional article, aliases, case, duplicate and private titles, unknown name and proximity with two places. A10.4. |
| P12 | C | P09 | Independent contrast corpus and trace oracles for role direction, item specificity, minimal edits, stale terms, repeated topics, old profiles and listener isolation. |
| P13 | A | P10 | Project controlled infinitives, indefinite goods, person roles, voice and scope. Verify MCL bytes, projection losses, role reversal, explicit seller and no seller. |
| P14 | B | P11 | Read-only exchange evidence and validators, including farmer surplus, empty trader and inaccessible work stock. Cover real existing sale and account destination. A10.5. |
| P15 | Sol | P12 P13 P14 | Integrate the named-inn and exchange question through the live port. Show evidence, answer, alternative and unresolved role. No fabricated partner or sale. A10.6. |
| P16 | A | P15 | Implement correction, restatement, scoped denial and repair language as compositional moves. Cover contractions, punctuation, `You, not me` and quoted controls. |
| P17 | B | P15 | Extend addressed thread state, active and suspended expectations, receipts, clarification expiry, supersession and abandonment. Prove no cross-speaker contamination. N6. |
| P18 | C | P15 | Build reproducible Wina state matrix and forced misunderstanding test in the harness. Compare stock, need, funds, audience, delivery and repair outcomes. |
| P19 | Sol | P16 P17 P18 | First integrated milestone. Run the exact dialogue and variants, interruption and independent supported sale through selected mode in headless and native chat. Verify no duplicate previews, deeds, updates or silent role reversal. |
| P20 | A | P19 | Generalize to composed move graphs with three or more clauses, subordinate scopes, referents and protected wrappers. Preserve each child or a typed overflow. N5. |
| P21 | B | P19 | Calendar and time-window grounding, participant and witness episode selection, memory precision and real outcomes, timestamps, stale offer invalidation. N7, A10.8. |
| P22 | C | P19 | Deterministic generation of syntax/role combinations, depth and resource stress, semantic diff and time-boundary oracles. Keep unseen evaluation separate. |
| P23 | Sol | P20 P21 P22 | Connect eligible memories to story plans and linked questions. Test five supported events, abbreviated account, unsupported causal links and midnight. N8. |
| P24 | A | P23 | Realize proofs, tense, reported speech, pronouns, ellipsis, contrast and resumptions through the language adapter. Test reader round trips and an alternate adapter. N9, A10.9. |
| P25 | B | P23 | Implement bounded backward methods and isolated forward consequences. Show buy, receive and bake paths where legal, cycles, blockers, stale proofs and budget exhaustion. A10.7. |
| P26 | B | P25 | Complete pending/delivered/suspended transitions, response timing, nested interruption and partial knowledge. Check interruptions at every sentence, departure and busy NPCs. N10. |
| P27 | Sol | P24 P26 | Integrate reading, response and narration. Check disclosure, attitude, exact outcome, precise clarification and resumption. Verify prefixes never disclose future parts. |
| P28 | A | P27 | Add the descriptive Conflict family using the same metadata and graph operators. Test `against/with/in/for/over/alongside`, unsupported senses and ambiguous attachments. |
| P29 | B | P27 | Read an account, correct it and retell through two listeners with disagreement, source attribution and rumor loops. No invented witness or execution of quoted action. N11. |
| P30 | C | P27 | Compare the frozen 1,000 sessions on the integrated core and target suites. Triage earliest failures, seal results, keep holdout closed. A10.11 rehearsal. |
| P31 | Sol | P28 P29 P30 | Audit coupling before breadth. Fix shared causes. Accept exchange, places, correction and descriptive conflict only after counterexamples pass. |
| P32 | Sol | P31 | Migrate movement, routine, perception, reach and object interaction in distinct module packets. Verify route versus arrival and reach versus permission. |
| P33 | Sol | P32 | Migrate inventory, equipment, gifts, loans, payments, obligations and remaining exchange cases. Verify account and quantity conservation and no mistaken acceptance. |
| P34 | Sol | P33 | Migrate gathering, production, food, rest, care and incident evidence. Verify recipe and need versus actual outcome. |
| P35 | Sol | P34 | Migrate projects, assignments, civic work and public commitments with deadlines, gates, expiration and failure evidence. |
| P36 | Sol | P35 | Migrate social, epistemic, attention, waiting, departure and narrative controls. Complete the discourse-family matrix. A10.10, N12. |
| P37 | C | P36 | Full paired replay, live policies, all current suites, native comparisons, performance and per-family fallback report. Have A and B perform blinded semantic review. N13, A10.11. |
| P38 | Sol | P37 | Adjudicate and repair failures through owners. Re-run affected packets and full comparison. Remove only evidenced obsolete routes, verify rollback and re-run all gates on the reduced build. A10.12. |
| P39 | Sol | P38 | Freeze final candidate. Evaluate unseen cases once after acceptance, archive results and limitations. Update existing docs and LOG, local integration commit and final review. N14. |

Use the same loop in each of P32–P36. Sol inventories actual variants and freezes one family's role schema. A owns the corresponding lexical or construction module, B the evidence or response module, C the independent checks. Sol links one thin slice, proves an end-to-end inquiry, a success when executable, a blocked or uncertain case, a repair and a follow-up, and only then widens the slice. A listed world capability may remain explicitly observational if the engine has no executor. Never claim every family is implemented based on an enum count alone.

### 8.1 Breadth checklist for migration

| Family | Carry through the graph | Counterexample to retain |
|---|---|---|
| Movement and routines | Actor, origin, destination, route, schedule, arrival | Intended work differs from actual arrival |
| Perception and reach | Observer, place, obstruction, observed fields | Hearing about a container gives no access |
| Interaction | Object, state, reach, duration, observed outcome | A closed door can be discussed even if it cannot be opened |
| Inventory and equipment | Owner, holder, container, lot, amount, item compatibility | Possession alone is insufficient authority |
| Gathering and production | Inputs, facility, tools, work interval, yield | Missing inputs block method, no invented output |
| Food, rest and care | Need, actor, resource, action and actual relief | Hunger does not imply a meal |
| Commerce and transfers | Buyer, seller, lot, site, consideration, accounts, receipt | Empty stock, restricted sale and unknown stock differ |
| Loans and obligations | Lender, borrower, item, due date, return and evidence | Deferred payment does not count as paid |
| Work and projects | Sponsor, worker, project, section, pledge, progress | A pledge does not repair the road |
| Assignments | Author, recipient, task, wage, eligibility, deadline | Assignment is no evidence of completion |
| Speech and organization | Speaker, audience, report, scope, delivered parts | Quoted “give me the axe” does not transfer it |
| Waiting and departure | Agent, motive if known, expiry, interruption | Absence of reply is not automatically refusal |
| Incidents and automatic changes | Event, place, affected parties, tick and evidence | No actor or motive invented for an automatic change |
| Beliefs and relations | Holder, source, strength, disclosure and change | Rumor, denial and actual event remain distinct |

For each authoritative enum use an exhaustive test or reviewed match without a silent catch-all. Distinguish variants intentionally outside dialogue. Exercise introductions, profession, biography, location, directions, explanation, comparison, negotiation, argument, justification, persuasion, promises, plans, predictions, hypotheticals, confrontation, storytelling and farewell. Pair each with a successful case and an honest refusal, ambiguity or missing-evidence case. A single shared graph mechanism should cover multiple families. Require a second example before adding a new generic abstraction unless needed for correctness.

## 9. Delegation templates

### 9.1 Worktree and review discipline

- Start every implementation worker with agent worktree isolation at the accepted integration SHA, on its own local branch and with a unique external Cargo target. Verify branch, exact path, HEAD, worktree cleanliness and write allowlist before assignment. Keep all evidence directories separate. Never share `target` or a golden-update environment variable.
- Assign one module or crate, include its public interface and focused tests, allow reading dependencies and forbid changes outside its folder. Separate data changes in `languages/en` from Rust implementation if they require different writers. Sol handles registration and shared files. Validate touched files against the declared base, including untracked files.
- Keep a coordinator ledger outside the checkout with packet ID, dependencies, SHA, worktree, module, approved paths, reader/writer ownership, fixtures, target, phase, reviewer, result and evidence. Status is one of ready, implementing, validation queued, failed, reviewed, accepted, blocked or superseded. No accepted dependency without a real commit or a verified existing implementation.
- Workers must stop at incompatible public interfaces, report the smallest required change and continue independent within-scope work. Sol changes the contract and issues an updated base. If the assignment contains a factual error, correct the local implementation within scope and report the deviation. Do not patch another worker's files.
- Close the relevant coding window before checks. Give each worker a validation slot, run its focused tests and Fast gate, commit locally on its branch, then obtain independent review of the diff against the assigned base. Use the reviewed candidate with the actual integration base for the Full gate before accepting a merge. If the base changed, retest the combined tree in isolation. Record the tested tree ID and verify it matches what is integrated. Preserve failed attempts. Never force-remove a worktree or discard changes.
- If the local host cannot create subordinate agents, execute isolated packets serially and identify the missing independent review. Preserve all code and evidence. Do not fabricate agent reports. If a smaller worker runs out of context, start a successor from its recorded accepted state and provide the contract plus a compact handoff.

### 9.2 Copy to each implementation worker

```text
You own packet <ID/subtask> on local branch <branch>, base <SHA>, worktree <path>.
Read the applicable AGENTS.md, FOUNDATION §1 and relevant decisions, then <brief sections>.
Goal: <one measurable behavior>. Allowed writes: <one module and exact files>.
Read-only dependencies: <paths>. Public interface frozen at <SHA>: <signatures + invariants>.
Do not change the interface, shared registration, docs, goldens or another packet's files.
Keep the existing deterministic engine, typed input, compatibility and effect boundaries.
Implement the mechanism, add focused failing-then-passing tests for <IDs>, and show a
counterexample to a superficial fix. No transcript-specific condition or expected-text rewrite.
When code is ready, notify Sol for the validation window. Use target <external path>.
Run <focused commands> and scripts/gate.ps1 -Fast -Target <target> in the assigned slot.
Check your diff and commit on your branch only. Never push, touch main, stash, reset,
rebase, force cleanup or set UPDATE_GOLDEN. Report an interface gap without editing it.
Return at most 150 words: packet, branch and SHA, changed files, behavior, deviations,
tests with counts, evidence location, known failures, remaining risks. No questions back.
```

### 9.3 Ready-to-assign first tasks

Substitute actual paths and accepted signatures. For P01–P03 use read-only inspection first. Give tool fixes their own reviewed branch. Do not let an implementation worker inspect the unseen evaluation set.

**Luna A · P02, then P07/P10/P13 as separate assignments**

```text
Follow the exact Wina sentence across grammar.txt, turns.txt, complex.txt, morphology,
English direct questions, legacy Engine.analyze, dialogue selection, movement into
MCL and realization. Produce a one-page source-to-field map with the first place
where buyer, seller, theme, speech act or scope could differ. Verify how "something",
"it", "my flour", "what" and an unknown word are represented. Document all gaps
between a generic chart success and a semantic reading. Later, in your assigned
module only, add typed captures for the controlled infinitive and the matching
attachment rules. Test buying versus selling, swapping speaker/addressee,
inflection, negation, articles, ambiguity and role-preserving round trips.
Do not infer a seller just because the player asked the question.
```

**Luna B · P03, then P08/P11/P14 as separate assignments**

```text
Trace the actual route from Life::say through per-listener perception, interpretation,
preview, Pending, speak, reply, application and delivery. Map every state writer and
the boundary at which a question can lead to an action. Contrast usual wares,
eligible current stock, needs, available funds and workplace authority. Trace the
same named place for an informed listener, an uninformed listener and a bystander.
Later implement only the assigned pure view or query module. Supply controls for
empty stock, inaccessible lots, a changed owner, an unknown title and contradictory
testimony. Verify that asking and repairing cannot create a quote or a transfer.
```

**Luna C · P01, then P06/P12/P18 as separate assignments**

```text
Verify that the current runner records the actual engine, manifest, scenario,
profile, seed, audience, inventory, clock and observed turns. Distinguish the lab
grammar explanation from the selected per-listener interpretation. Demonstrate
trace neutrality and detection of a missing turn, a dialogue with no reply, a
swapped buyer and an unintended deed with unchanged text. Keep immutable first-run
artifacts and raw inputs. Prepare an independent fixture matrix and reducer.
Do not tune the production parser or repair test expectations to match actual output.
```

**Independent reviewer · one per branch**

```text
Read-only review of <base>..<candidate> for <ID>, including generated or included data.
Check the assignment, changed-file allowlist, interface stability and downstream callers.
Trace a positive, negative, ambiguous, stale and interrupted case. Look for an English
string in Town, hidden knowledge, mutation during preview, double delivery, lost MCL
roles, unsafe fallback, biased tie handling, persistent unbounded storage and changes
to unrelated profiles. Identify tests that would still pass if buyer and seller were
swapped. Report PASS or BLOCK with file/symbol, smallest reproducer, expected versus
actual, severity, missing evidence and required retest. Never approve your own branch.
```

### 9.4 Re-entry after interruption

Keep a compact handoff in external evidence and a concise project status in the existing log. Include accepted and pending SHAs, clean/dirty worktrees, contracts and their hashes, validated packet IDs, unresolved tests, next ready workers, migration modes per family, sealed holdout status and paths to raw evidence. On resume verify these against git and actual output. Never rerun a successful baseline with a changed binary under the old label. Do not leave a pending worker mistaken for merged code.

## 10. Acceptance cases to implement as tests

Attach acceptance fixtures to the smallest layer that can prove the invariant. Repeat high-risk cases through headless and selected cases through the real game. Assert roles, scope, evidence, recipients, receipts and effects. Use literal sentence equality only for explicit wording and deterministic repeat controls.

### 10.1 Wina anchor cases

| ID | Input or controlled condition | Required observation |
|---|---|---|
| W01 | `Hi.` then name and age in one turn | Appropriate greeting when eligible. Each answered attribute corresponds to that resident. No invented identity |
| W02 | `What do you do ?` | Occupation or honest refusal. No implied stock, ownership or sale history |
| W03 | `What do you sell?` with evidence of a usual range but empty current stock | May contrast usual range and current availability. Without that evidence state only what is justified |
| W04 | `What do you sell in the store?` after W03 | Preserve the place restriction. Distinguish personal and store goods. Clarify an ambiguous store. No reflexive repetition prefix based only on predicate |
| W05 | `Do you want to buy something?` after discussion of bread | Wina is prospective buyer, unspecified item stays open, seller unbound absent evidence. No echoed reversed question, automatic bread or transfer |
| W06 | Same input with a known need and funds | Ask for goods or disclose a supported need if policy allows. Do not invent a bid amount |
| W07 | Same input with no funds, no need, low trust or little time, one change at a time | Appropriate refusal, request for detail, delay or silence with reason. No private balance disclosure unless authorized |
| W08 | Inject prior role reversal, then `No, im asking if you want to buy.` | Repair the intended buyer and re-answer. No blanket refusal, payment or unrelated topic reset |
| W09 | Repeat W08 after a correct initial interpretation | Treat as restatement where warranted. No correction of an unrelated offer |
| W10 | `Some flour.` then `Five bags.` after an open goods question | Bind type and quantity to the correct move if unit supported. Otherwise ask a unit question. No silent unit conversion or payment |
| W11 | `Tomorrow?` after discussing delivery, then after unrelated topics | Resolve a unique open time role or clarify. Never create an obligation by implication |
| W12 | `What if I sold you flour?`, `She said “I'll take it.”` | Hypothesis or report retained, no authorization |
| W13 | Prior valid price, then repair or `Yes` to a clarification | Stale or unrelated quote cannot be accepted by accident |
| W14 | Buyer asks about two priced goods in both orders, then `I'll take it.` | Ask which if ambiguous. Named selection uses only the delivered price of the exact lot |
| W15 | Owner changes, lot sells, resident leaves or offer expires before acceptance | Revalidation blocks or updates plan. No substitute lot or double spend |
| W16 | Authorized NPC sale of personal stock, repeated for workplace stock | Exactly one permitted execution per accepted transaction. Correct recipient, inventory and ledger changes. Also test full destination and insufficient funds |
| W17 | Bystander hears only part, another resident interrupts, then `What about that?` | No leakage of private facts or cross-thread binding. Original listener can resume when eligible |
| W18 | Simulated scheduler requires closing, a separate run permits time | Departure follows schedule and floor rules. Do not hard-disable departures to pass the script |

Example of expected semantic facts for W05, using test notation rather than a production file format.

```json
{
  "case": "W05",
  "input": "Do you want to buy something?",
  "speaker": "player",
  "listener": "resident_A",
  "expect": {
    "force": "polar_question",
    "outer": "Want",
    "holder": "resident_A",
    "inner": "Buy",
    "buyer": "resident_A",
    "goods": {"kind": "explicit_indefinite", "lot": null},
    "seller": "unbound",
    "information_only": true,
    "new_quotes": 0,
    "transfers": 0
  },
  "forbid": ["buyer=player", "inherited_lot", "asserted_past_sale"]
}
```

A plausible rendering under a specific test setup is “What are you offering?” followed by “I could use flour. How much have you got?” after the player names flour. These are examples. If the NPC instead declines for a grounded reason, score the semantics against the seeded fixture. Require at least one controlled state where a useful answer is possible, so a universal refusal cannot pass.

### 10.2 Additional adversarial and generalization cases

| Group | Cases and assertions |
|---|---|
| Direction | `Do you buy grain?`, `Would you buy my grain?`, `Do you want me to buy grain?`, `I want you to buy grain`, `Did you buy it from me?`. Compare controller, buyer, seller, desire versus occurrence and question force |
| Valency | `buy flour for three coins` versus `buy flour for John`, `trade in town` versus `trade in grain`. Require type-sensitive attachment and no unsupported reassignment |
| Conflict | `I fought alongside John against Mara in the forest yesterday because she stole my horse.` Bind ally, opponent, location, time and claimed cause. With an unknown Mara preserve name gaps or clarify. No attack deed |
| Coordination | `What is your name, how old are you and where do you work?`, `Can you tell me if you buy flour and when the shop opens?`. Preserve all requests and wrapper scope. Avoid dropping the first clause |
| Scope | `I didn't say he stole it` versus `I said he didn't steal it`. `If I bought it, would you deliver it?` versus a valid direct acceptance. Distinct scopes and no leaked effects |
| Place | Named inn with and without article, alias, two inns with same title, unknown title, remembered public title, private home, `Where is the shop near the inn?`. Ground only accessible evidence |
| Time | `Did you buy flour yesterday?`, `Who sold it to you?`, `Where?`, `Will you buy more tomorrow?`. Preserve event identity and perspective. Compare day zero and simulated previous day |
| Narration | Ask about yesterday, interrupt after the second of five supported sentences, clarify a person, resume and ask about event one. Repeat with only one accessible event |
| Profile | Full, old/dev and supported selective flags. Check speaker, resident-to-resident, overhearer, low vocabulary, no attention and partial hearing. No accidental bypass of earlier guards |
| Mutations | Case, spacing, apostrophes, contractions, typo, alias, active/passive where supported, order of adjuncts, speaker swap, one changed preposition and single changed world fact |
| Stress | Unknown words, excessive nesting, cyclic expectation, repeated empty input, equal-cost paths in reverse order, large ambiguity, malformed UTF-8 boundaries in ranges, bounded long conversation and expired references |

Keep pre-existing regressions by locating tests such as `a_repair_confirmation_cannot_settle_an_earlier_price`, `t32_two_offers_yes_asks_which_no_transfer`, `a_quote_cannot_follow_a_lot_to_another_owner_or_spend_a_different_lot`, `a_measured_bid_and_a_future_delivery_leave_no_record_of_payment`, `a_bystanders_location_topic_cannot_answer_for_the_addressee`, `clarification_is_spent_on_a_new_subject_or_another_addressee`, `new_turns_and_control_words_do_not_fill_slots`, `t12_partial_hearing_goes_to_the_listener_as_a_gap` and `unresolved_roles_do_not_merge_when_the_projection_loses_them`. Verify names locally. A filter matching zero tests does not count.

### 10.3 Controls against memorized answers

- Hold one combination of head, relation, object type, time and audience out of development for each tested family. Test unseen combinations of supported components and a deliberately incompatible combination.
- Equivalent paraphrases preserve role identities and scope. Changing the subject must change the appropriate semantic role. Changing a single price, date or owner must alter the corresponding evidence while leaving unrelated facts intact.
- Permute candidate order and renumber graph nodes. Check surviving meaning and ambiguity against a tiny exhaustive reference. Use deterministic generated tests without runtime dependencies.
- Replace a language adapter with the alternate test implementation. Require identical grounded roles, authorized effects and evidence policy. Swap wording only. Search Town and world code for newly introduced English literal matching.
- Force a missing essential realization role, partial delivery, a lost price and a stale proof. Require safe failure and a traceable reason. Assert no unsupported assertion enters memory.

## 11. Validation runbook for Sol and Luna C

These commands were checked against the referenced script interfaces. Re-read the local scripts and verify current flags before running. Execute this section in separate chronological windows. Do not copy all commands into a single unattended shell. Use PowerShell 7 on the Windows target, the repository toolchain, Python 3.11+ and `rtk` where required. Check installed tools first. Use an external target on a supported non-C drive with enough free space for each worker, baseline, release, logs and campaign. The current gate requires at least 3 GB free. Allocate more for independent targets as necessary. Ensure local `main` is the intended Fast comparison base and independently inspect the packet's actual base diff.

Control CPU affinity at or below 70% as the plan requires. The validation wrapper applies its own limit. For standalone gate, runner and benchmark calls use a limited process with inherited affinity measured on that machine. Do not stack affinity reductions accidentally. Run one campaign job, no concurrent validation jobs. Keep tool invocations, environment, runner version, binary hashes, logs, exit codes, test counts and failure records. Check `$LASTEXITCODE` immediately on every native invocation. Stop dependent comparisons on error. Keep independent work moving. Use a checked shell. In PowerShell 7.3 or later enable `$PSNativeCommandUseErrorActionPreference` and set `$ErrorActionPreference` to `Stop` in that shell, or explicitly check each exit code. Keep expected failing probes isolated and record their status.

### 11.1 Baseline before any behavior edit

Use immutable, separate paths. The drive below is an example. Use a unique run identifier, record it for resumption, and choose a new output directory for every retry. Keep the final build in a target different from the baseline. Protect archived binaries from subsequent rebuilds.

```powershell
$Root = Join-Path 'D:\Temp' ('UnKnow-Lingua-' + [guid]::NewGuid().ToString('N'))
$OldTarget = Join-Path $Root 'baseline-target'
$T = Join-Path $Root 'candidate-target'
$L = Join-Path $Root 'validation-logs'
$M = Join-Path $Root 'manifest.json'
$Base = Join-Path $Root 'baseline-run'
$Paired = Join-Path $Root 'paired-run'
$Live = Join-Path $Root 'live-run'
$Report = Join-Path $Root 'report'
$Old = Join-Path $OldTarget 'release\uknown-headless.exe'
$New = Join-Path $T 'release\uknown-headless.exe'
New-Item -ItemType Directory -Path $Root -ErrorAction Stop
if ($env:UPDATE_GOLDEN) { throw 'Use a clean shell without UPDATE_GOLDEN' }
git rev-parse HEAD
cargo build --release -p app-headless -p app-game --target-dir $OldTarget
Get-FileHash -Algorithm SHA256 $Old
python -B scripts/dialogue-campaign.py freeze --profile full --manifest $M
python -B scripts/dialogue-campaign.py run --manifest $M --engine $Old --out $Base --state-digests
```

Run the full repository checks on the baseline as well, using their own target and logs. Archive first-run failures before any fix. If a valid matching external manifest, binary and original run already exist, verify revision, fixture hashes, protocol, profile, seed mapping, diagnostics and integrity before reusing them. Otherwise create a new untouched baseline. Never overwrite an earlier archive or pass off different inputs as paired evidence. If an old binary lacks a diagnostic, compare a supported common trace and separately instrument a proven behavior-neutral build. Missing data must remain visible.

Freeze separate semantic expectations for the new controls. The original campaign fixture has a fixed 1,000-session shape. Do not append the Wina matrix or holdout to that manifest. Use an independent test fixture or runner for extensions. Retain the original checker and its assertions. Freeze before tuning.

### 11.2 Worker and integration gates

Set `$WorkerTarget` to the assigned absolute directory outside the repository. Run only the relevant focused commands, from the correct worktree, then Fast. Check exact test counts. A data-only change must run tests for its actual consumer packages even if the script misses them.

```powershell
cargo test -p grammar --target-dir $WorkerTarget
cargo test -p lingua --target-dir $WorkerTarget
cargo test -p town --target-dir $WorkerTarget
cargo run --release -p lingua-bench --target-dir $WorkerTarget -- --check
pwsh -NoProfile -File scripts/gate.ps1 -Fast -Target $WorkerTarget
git diff --check
```

Sol runs the Full gate on the exact candidate before accepting integration. The reviewed wrapper includes Full sequential, gate comparison, probe compilation, terminal and handshake checks, release builds, the fixed and complex dialogue checks, same-run reference comparison and a native mouse test. Read each step's evidence. It does not replace the discourse campaign or an actual game-chat run.

```powershell
pwsh -NoProfile -File scripts/validate-refactor.ps1 -Target $T -Logs $L
Get-FileHash -Algorithm SHA256 $New
```

For a standalone Full check when the wrapper is not being used, run `pwsh -NoProfile -File scripts/gate.ps1 -Full -Sequential -Target $T`. This covers fewer checks than the wrapper. Diagnose missing dependencies, run the available direct equivalents, document actual gaps and do not claim Windows validation on a different platform. Only Sol may update recorded hashes, after explaining every intentional difference, in a narrowly scoped separate invocation with `UPDATE_GOLDEN=1` under the repository rules. Never set it in workers or the validation wrapper. Clear it immediately and rerun clean checks. Do not use a digest update to conceal a mismatch.

### 11.3 Paired and live runs

Require a complete baseline with all adaptive inputs available and an identical manifest for paired replay. Use the same frozen comparison runner for both sides where possible. If tool changes are necessary, demonstrate protocol equivalence and archive the version transition. Use fresh paths at each checkpoint.

```powershell
python -B scripts/dialogue-campaign.py run --manifest $M --engine $New --out $Paired --state-digests --replay-from $Base
python -B scripts/analyze-dialogue-campaign.py --manifest $M --run $Base --compare $Paired --out $Report
python -B scripts/dialogue-campaign.py run --manifest $M --engine $New --out $Live --state-digests
```

The paired run asks the same questions. The live run measures how actual replies affect follow-up choices. Compare adaptive paths by goal and branch coverage. Never pair divergent input lines as if they were identical. Use `--only ID` for actual manifest IDs in smoke runs, `--focus-first` and `--budget-seconds N` for triage only. Exit 2 can indicate a partial run or misuse. Inspect evidence and do not score a partial run as complete. Use paired diagnostic-on/off samples with `--no-diagnostics` on the otherwise identical path and check domain digests, behavior, audible order and deeds. Compare normalized observations if protocol diagnostics add bytes. Use exact repeat controls separately.

Preserve `run.json`, `results.jsonl`, `summary.json`, raw per-session data, engine and runner hashes, the comparison output, `review.tsv` and the smallest reproducers. The analyzer's flags are review signals. A well-grounded refusal can pass and a plausible answer can fail. The historical 9,251 matched turns and 281 seed-one assertions belong to one previous archive. Report actual denominators for this run.

### 11.4 Native game and adapter controls

Review `docs/probe.md` and `scripts/probe.ps1`. Set `$ProbeTarget` to a separate safe target, `$Port` to a verified unused port and `$ProbeFile` to an actual script prepared for the selected seed. Ensure only the instance created by this run is stopped. Do not assume a headless control command exists in the native client.

```powershell
pwsh -NoProfile -File scripts/probe.ps1 -Start -NoWindow -Target $ProbeTarget -Port $Port -GameArgs "--profile full --seed 1" -File $ProbeFile -Stop
```

Capture initial position, profile, time, seed, audience and inventory. Use the documented `say` and `wait reply` controls for typed conversation when a reply is expected. Use bounded waits for silence and scheduled interruptions. Test walking away, losing hearing, a second speaker, opening a second topic, changing stock mid-reply and resuming a story. Compare to a matched headless scene. Mark setup mismatches separately. Inspect actual visible chat for duplicate lines, speaker attribution and clipping. The native mouse test and a successful probe build do not test dialogue content.

## 12. Evidence, measurements and release decision

### 12.1 Required evidence per attempted turn

Record compact typed trace events in the core when diagnostics are enabled, formatted by the adapter. Include run and case ID, revision, scenario, profile, seed, tick, audience, listener, heard range, language package revision, stage, candidate ID, derivation, rank components, lexical gaps, expectation changes, bindings, MCL spell or canonical fingerprint, compatibility fields, evidence IDs, visibility, freshness, selection and rejection reasons, pending ID, plan and part IDs, expressed losses, receipts, deed trace, relevant state deltas and missing instrumentation. Distinguish an unavailable field from an empty result. Keep privileged traces out of NPC input and player-facing text.

Compare from the earliest difference. Suggested tags are setup, hearing, attention, lexical, syntax, scope, projection, reference, temporal, knowledge, eligibility, planning, realization, delivery, social update, memory, execution and harness. Assign a primary cause plus optional symptoms. Prioritize unintended execution, fabricated evidence, privacy and cross-person contamination before style. Reproduce the smallest prefix that still fails, then retain the whole transcript for context-dependent bugs.

### 12.2 Review and measurement

- Require 1,000 accounted sessions in the frozen comparison. Expected allocation is 500 core, 150 language rewrites, 100 long stories, 100 multi-speaker, 75 noisy, 50 adaptive and 25 exact repeats. Count attempts, starts, completions, failures, retries, missing traces and excluded setup separately. Require 25/25 deterministic repeats. Report the two fixed suites separately, verifying their current combined input count against the historical 331 inputs. Repeat the current reference-seed checks and platform tests.
- Luna A and B split semantic review of every turn, blinded to build where practical. Swap a stratified 10% and all high-impact or disputed cases. Sol resolves disagreements from evidence. Report fixed, regressed, passed both, failed both and incomparable. Count whole dialogues and individual turns by group, seed, family, role, depth and construction. Keep duplicated controls separate from independent evidence.
- Measure role correctness, unknown versus indefinite handling, proper clarification, repair recovery, relevance after interruption, repetitions lacking new information, correct reference to earlier events, delivery accuracy and unauthorized effects. Define each denominator before tuning. For recovery count eligible misunderstood moves, attempts, resolved corrections and turns to resolution. For grounding count supportable factual claims and claims with valid accessible evidence. Count deliberate in-game deception separately. Report selected silence and legitimate refusal explicitly.
- Benchmark on a fixed machine, profile and seed set. Separate cold package initialization from warm per-listener reads, grounding, planning and realization. Measure p50/p95/p99 outside the deterministic core, allocations or peak storage where available, expanded chart states, candidates, rule visits, depth, cache behavior, bytes per thread, trace volume, simulation throughput, both release sizes and compiler settings. Repeat enough times to show variation. Define performance limits from measured baseline and existing requirements before changing behavior. If no approved regression bound exists, publish the deltas and justify the integration decision. Do not present arbitrary aspirational limits as measured results.
- Reserve 50 unseen scripts, ten on each seed 21–25 outside the 1,000. Have the evaluator seal them before tuning, record hashes and keep developers blind. Evaluate only after the frozen suite passes on the final candidate. Do not tune against exposed holdouts. If they reveal a defect, preserve that first result, add a separate regression, repair, rerun the gates and prepare a fresh independent holdout before another generalization claim.

### 12.3 Definition of done

Every item below requires evidence. A failed gate returns the smallest affected packet to its owner. Re-run the failing case, adjacent cases, affected package, integration checks and the final full comparison after changes. Keep the campaign open for unresolved required cases unless explicitly deferred by the owner.

- [ ] Exact revisions, reproducible baseline, validated worker branches and independent reviews recorded.
- [ ] W01–W18 and relevant negative controls pass through the intended runtime path. Every accepted role binding is inspectable.
- [ ] Metadata supports productive combinations of existing concepts. A new synonym and valid attachment permutation require no new Town string branch. An alternate language adapter works in both directions.
- [ ] Every authoritative action variant has a classification. Every migrated family has positive, adverse, ambiguous or unknown, repair and follow-up evidence where applicable. Unsupported gameplay remains explicit.
- [ ] No unintended deed, unauthorized transfer, fabricated evidence, cross-listener disclosure or unacknowledged critical semantic loss. No hidden or undelivered offer can be spent. One authorized action yields one actual result.
- [ ] Grammar, graph, calendar, discourse and proof limits are tested. No unbounded growth or nondeterministic tie selection. Save, MCL, state hashes and old profiles have documented compatibility.
- [ ] Diagnostics are neutral, all 1,000 sessions accounted for, 25/25 repeat controls, no missing or unclassified required turns, no unexplained regression. Native and reference checks complete. Holdout truthfully reported.
- [ ] Old paths retired only where equivalent or better measured coverage exists. Remaining fallbacks have an owner, reason, scope and removal test. Rollback demonstrated without duplicated effects.
- [ ] Final code passes clean checks. Existing documents, decisions and LOG agree with actual code. Publish no external changes. Record the final local integration SHA and a clean scoped diff.

### 12.4 Final response from the local coordinator

Report to the owner in Polish unless instructed otherwise. Keep the repository itself in English. Lead with the actual working behavior. Include the following.

1. Local branch, base and final SHA, exact tests completed and any unverified environment.
2. The earliest verified failure in the original dialogue, the fix and a real before/after transcript with the same setup. Label synthetic fixtures and show at least one changed-world contrast.
3. One readable trace from tokens through roles, grounding, NPC decision and delivery, plus one stage where an ambiguous or unauthorized request stopped.
4. Packet and family coverage, compatibility routes removed or still active, missing capabilities and measured limits.
5. Side-effect, privacy, deterministic replay, performance, size and held-out results with denominators and evidence locations.
6. Remaining blockers or explicit deferrals, rollback instructions and next safe packet if unfinished. Never label a design, mock result or filtered test run as a completed migration.

**Begin with P00.** Inspect the current tree, issue the first three scoped tasks, secure the untouched baseline and then implement the first end-to-end milestone. Keep going through P39 under these acceptance conditions.
