# R5 frozen contracts (lead-owned)

Base: `main` @ 5e9d2178 (2026-12-20). The tree is clean apart from the untracked `concat.txt` and `concat.zip`, which are never committed.

## C1 — G7 observation row (B01A, wave 1)
The test prints one tab-separated line per observation, prefixed `G7ROW\t`. Fields, in order:
`seed profile arm tick line listener stage value reason`

- **stage** is one of: `delivery`, `heard`, `reading`, `claim`, `held_delta`, `cause`, `task`, `move`, `payment`, `answer`.
- **value**:
  - `-` when a stage is absent
  - **reason** says why: `not_delivered`, `refused`, `no_claim`, `masked`, `not_reached`, `not_run`, ...
- A typed snapshot struct in the test module builds the row. The test never builds it from string matching. The tests write no files; the lead collects the rows from `--nocapture` at the end.

## C2 — Neutral listener read (B02C, frozen 2026-12-20 for wave 2)
In `crates/lingua/src/plan/listener.rs` (W1 writes it; W2 codes against it at the same time):
```rust
pub struct ViewReferent { pub id: u32, pub concept: Option<Concept>, pub person: Option<PersonRef>, pub name: Option<NameRef> } // reuse existing neutral id types; W1 picks the exact field types from LanguageContext::referents and reports them
pub struct ViewMention { /* neutral content of english::Mention: referent id, concept, turn ordinal */ }
pub enum PartOfDay { Morning, Afternoon, Evening, Night } // or re-export the existing neutral one if lingua already has it
pub struct ListenerView<'a> {
    pub knows: &'a [Concept], pub says: &'a [Concept],          // empty = knows nothing
    pub referents: &'a [ViewReferent],
    pub mentions: &'a [ViewMention],
    pub prior: Option<&'a Message>,                              // last turn as meaning; None = none
    pub speaker_name: Option<&'a str>, pub addressee_name: Option<&'a str>, // None = unknown
    pub part_of_day: Option<PartOfDay>,
    pub here: Option<u32>,                                       // explicit wins over Context SelfRec place
    pub taught: &'a Attachment,                                  // learned ways, coined words, prior English utterance: adapter-private
}
// on LanguagePort (object-safe), replacing the English-typed parameter:
fn read_for_listener(&self, text: &str, context: &Context, listener: &ListenerView<'_>) -> ListenerReading;
```
- `Concept`, `Message`, `Context`, `Attachment`, `ListenerReading` are the existing neutral types. The old `read_listener` default that calls English is removed once route.rs is migrated (same wave).
- Town builds `taught` with a lingua constructor `english::taught(learned, coined, last_utterance) -> Attachment` (W1 provides; W2 calls). Town never reads it back.
- If a field type above does not exist neutrally, W1 may adjust the type (not the field set) and says so; W2 follows the report at merge, K reconciles.

## Lane ownership, wave 1
| Lane | Allowlist |
|---|---|
| W1 | `crates/lingua/src/english/analyze/sentences.rs` + new `analyze/sentences/`; `crates/lingua/src/mcl/**` (incl. new test files); read-only `english/mod.rs` for the inventory |
| W2 | `crates/town/src/player_facts.rs` + new `player_facts/`; `speech/interpret.rs` + `speech/interpret/tests.rs`; `speech/route.rs`, `speech/reach.rs`, `speech/engage.rs`, `speech/hearing_tests.rs`, `hear.rs`, `life_chat.rs`, new `speech/tests/hearing_*.rs` (mod line via K) |
| W3 | `crates/app-headless/src/dialogs/**`, `crates/app-headless/src/save/tests/**`, `crates/town/src/said_record.rs` (tests only) |
| W4 | `crates/know/src/**` (except `lib.rs` public signatures: report them), `crates/town/src/speech/remember.rs`, `speech/tests/memory.rs`, new `speech/tests/testimony*.rs` (mod line via K) |
| W5 | `scripts/line_gate.py`, `scripts/test_line_gate.py`, new `scripts/check_layers.py`, `scripts/test_check_layers.py`, `scripts/fixtures/layers/**`, `scripts/gate.ps1` and `scripts/validate-refactor.ps1` (only the call sites that wire in the checkers), `scripts/test_rules.py`, `scripts/test_rules_cli.py` |

The town speech test root is `crates/town/src/speech/tests/mod.rs`. Neither W2 nor W4 edits it. Each names its new `mod` line in its report, and K adds it at commit.

## Lane ownership, wave 2
| Lane | Allowlist |
|---|---|
| W1 | `crates/lingua/src/plan/**`, `crates/lingua/src/english/port.rs`, `english/compat.rs`, `english/mod.rs` (only to add `taught` ctor / keep LanguageContext private), `english/frame/heads.rs`, other lingua files only if they implement `LanguagePort` (list them) |
| W2 | `crates/town/src/speech/route.rs`, `speech/vocab.rs`, `speech/wording.rs`, `speech/records.rs`, `speech/tests/language.rs` + new `speech/tests/language_*.rs`, `crates/town/src/lib.rs` (`with_language` only), other town test adapters implementing `LanguagePort` (list them) |
| W3 | `crates/town/src/chain.rs`, `chain/**`, `treasury.rs`, `ledger.rs`, `leader.rs`, `living/transfer.rs`, `crates/overmind/src/leader.rs` (only if needed), `crates/app-headless/src/dialogs/g7_tests*`, read-only `app-headless/src/{main,leader_run}.rs`, `app-game/src/tasks.rs` |
| W4 | `crates/town/src/speech/{remember,obligations,conv,expect,repair,hashing}.rs`, `crates/town/src/memory.rs`, `memory/**`, `crates/know/src/{fading,context}.rs`, `speech/tests/{attention,settlement,clarification,memory}.rs`, `crates/app-headless/src/save/tests/resume_equals.rs` |
| W5 | `crates/town/src/motive/**`, `scripts/rules_kit/**`, `scripts/test_rules*.py`, `crates/grammar/**` |
| H2 | `crates/town/src/overhear*` (still running from wave 1) |
| H3 | `scripts/dialogue_score.py`, `scripts/test_dialogue_score.py`, `scripts/fixtures/dialogue_score/**` (still running) |
New test module lines in `speech/tests/mod.rs`: named in reports, K adds them.

## C3 — Construction drafts and registration (B03F write half, wave 3)
- A draft lives in `languages/en/drafts/<ID>.txt`. It has the same syntax as `grammar.txt`, and a header with `id`, `view`, `requires`, accepted and rejected examples, and affected tests. The runtime never includes drafts: the bundled include in `graph/mod.rs` stays unchanged. That keeps the active source single.
- `constructions.py new ID --dry-run` prints the draft. `new ID` writes the draft only.
- `register ID` validates the draft against the active grammar (duplicates, unknown requires, cycles, B03A binding metadata), then inserts it into `grammar.txt`. The insert is atomic: write a temp file, then `os.replace`. It refuses if the source digest changed since `context`. A rerun gives a zero diff.
- `register` is run only by K. Goldens are never rewritten.

## C4 — Family binding (B03A, wave 3)
- The binding module is `crates/lingua/src/english/families/binding.rs`, English-private.
- Its rows are keyed by (construction symbol, view, valency pattern) and map syntax slot → typed family role → MCL carrier, with the legal inverses.
- Both directions, parse attach and realisation clause, read the same rows. There is no second table.
- A validation error carries file, row and conflicting keys.

## Lane ownership, wave 3
| Lane | Allowlist |
|---|---|
| W1 | `crates/lingua/src/english/{families.rs,families/**,frames.rs,entry.rs,entry/**,attach.rs,attach_tests.rs,roundtrip_tests.rs}`, `english/graph/meaning.rs`, `english/constructions/{mod.rs,simple/**}`, `languages/en/families.txt`, `crates/grammar/src/tests/compiler.rs`, `crates/worldgraph/tests/**` (a temporary pack fixture only) |
| W2 | `crates/lingua/src/english/{plan.rs,order.rs,order_tests.rs,compose.rs,compose_tests.rs,noungroup.rs,noungroup_tests.rs,lexicon.rs,morph.rs,morph/**,verbgroup.rs,verbgroup_tests.rs}` |
| W3 | `crates/lingua/src/english/{about_me.rs,worldread.rs,read.rs,composition.rs,composition/**,turns.rs,reference/**,graph/complete.rs}`, `english/constructions/intro_tests.rs`, `crates/town/src/speech/tests/opening.rs`; plus the Chain state review in `crates/town/src/chain.rs` and `chain/**` (`lack_from` save/hash) |
| W4 | `crates/town/src/reply/respond/**`, `answers/requests.rs`, `speech/{repair,settle,planning,expect,conv}.rs`, `speech/tests/{followups,settlement,clarification,attention}.rs`, `memory/**`, `memory.rs`, `know/src/{context.rs,context/**,fading.rs}` |
| W5 | `crates/lingua/src/english/graph/mod.rs`, `english/limit_tests.rs`, `english/turns/parts.rs`, `english/port.rs` (`read_direct` only), `scripts/constructions.py`, `scripts/test_constructions.py`, `scripts/fixtures/constructions/**`, `languages/en/drafts/**` |
| H | `crates/town/src/speech/route.rs` (the overhear multi-claim return only) and `crates/town/src/overhear.rs` |

## Decisions before wave 4 (lead, 2026-12-20)
- D-R5-1 compound subjects: a `NounGroup` gains an optional coordinated second head (`and`), plural agreement. The old test that pins "two subjects" as an error is changed to cover only *uncoordinated* double subjects. W2, wave 5.
- D-R5-2 partial fulfilment closes the task at the moved quantity and records the shortfall (W3, wave 2). It is accepted, and K documents it in gameplay.md at wave 6.

## Lane ownership, wave 4
| Lane | Allowlist |
|---|---|
| W1 | `crates/lingua/src/english/{learn.rs,learn/**,reference/**,entry.rs,entry/**}`, `languages/en/grammar.txt` (adding constructions), `languages/en/*.txt` data overlay for unseen verbs |
| W2 | `crates/town/src/{floor.rs,floor/**,conversation.rs,features.rs}`, `speech/conv.rs`, `speech/route.rs`, `overhear/tests.rs`, `turns/tests.rs`, `speech/tests/{attention,partial_path}.rs`, new `speech/tests/group_*.rs` |
| W3 | `crates/town/src/{answers/tasks.rs,answers/common.rs,life_chat.rs,ledger.rs,chain.rs,chain/**}`, `crates/app-headless/src/{chatlab/**,dialogs/**,save/tests/**}`, `crates/app-game/src/{tasks.rs,side/say/**}` |
| W4 | `crates/town/src/{answers/combine.rs,answers/sources.rs,answers/talk.rs,basis.rs,reply.rs,reply/**,idiolect.rs,episodes.rs,said_record.rs}`, `speech/{access,realize,wording}.rs`, `speech/tests/settlement.rs` |
| W5 | `crates/town/src/motive/**`, `crates/know/src/other.rs`, `crates/lingua/src/english/analyze/**` (noun_phrases, roles, apostrophes), `english/attach_tests.rs`, `english/families/oracle_tests.rs` (un-ignore the movement tests) |
| H8 | `crates/lingua/src/plan/{mod.rs,turn.rs}`, `english/turns.rs`, `english/graph/{mod.rs,search.rs,complete.rs}`, `english/composition.rs`, `english/dialogue.rs` (file only), `crates/town/src/speech/interpret/select.rs` |
| H9 | `crates/lingua/src/english/dialogue/**` (not dialogue.rs), `english/turns/**` except `parts.rs`, `languages/en/turns-2.txt` (the "who runs it" verb); `crates/town/src/speech/interpret/one.rs` |

## Lane ownership, wave 5 (last code wave)
| Lane | Allowlist |
|---|---|
| W1 | `crates/lingua/src/english/{learn.rs,learn/**,reference.rs,reference/**}`, `crates/lingua/src/plan/listener.rs` (ViewMention.quality only), `english/families/tests.rs` (tripwire flip), `english/port/listener.rs`, every lingua file holding a `Mention { .. }` literal (list them), `languages/en/grammar.txt` |
| W2 | `crates/town/src/{repertoire.rs,answers/coined.rs}`, `speech/{learning.rs,learning_order_tests.rs,vocab.rs,turn_talk.rs,conv.rs}`, `motive/say.rs`, `floor/**`, new `speech/tests/group_*.rs` |
| W3 | `crates/town/src/{variants.rs,life_digest.rs}`, `speech/{route.rs,hashing.rs}`, `speech/tests/{exchange.rs,support.rs}`, new `speech/tests/spread_*.rs`, `crates/app-headless/src/save/**` |
| W4 | `crates/know/src/**`, `crates/town/src/speech/expect.rs`, `reply/**`, `answers/{combine,sources,talk}.rs`, `speech/tests/{settlement,attention}.rs` |
| W5 | `crates/grammar/**`, `crates/lingua/src/english/{plan.rs,plan_tests.rs,noungroup.rs,noungroup_tests.rs,order.rs,order_tests.rs}` |
| H11 | `crates/lingua/src/english/dialogue/**`, `languages/en/turns-2.txt`, `crates/town/src/answers/tasks.rs` |

## Wave 7 (code only, no cargo/tests — owner's rule 2026-12-20)
Decisions:
- D-R5-3 open_line keeps F-S revert (masterplan 1S4 last partner of ten minutes); queued replies are invalidated on exit or topic closure through Floor (P3).
- D-R5-4 g7 default arm back to dev-talk; failing g7 tests assert paired arms (narrow: typed refusal with exact cause; wide-memory: admitted). No permanent wide-memory default (P4).
- D-R5-5 revert W5's unrequested lapsed-news reminder (relevance -20) (P3b).
- D-R5-6 W4's refusal for suspicion>=60 / home-farm claim stays only if a B05C/O05 bullet requires it, else revert to base (P3b).
Lanes:
| P1 Sonnet | crates/lingua/src/english/** (not plan/, mcl/), languages/en/**, crates/grammar/** |
| P2 Haiku | crates/lingua/src/mcl/**, crates/lingua/src/plan/** |
| P3 Sonnet | crates/town/src/speech/** except speech/tests/{attention,clarification,delivery,quotes}.rs; floor/**, reply/**, answers/{talk,combine,requests}.rs |
| P3b Sonnet | crates/town/src/{motive/**,overhear/**,memory/**}, crates/know/**, answers/sources.rs, speech/tests/{attention,clarification,delivery,quotes}.rs |
| P4 Sonnet | crates/town/src/{chain.rs,chain/**,ledger*,answers/tasks.rs,answers/common.rs}, crates/app-headless/**, crates/app-game/**, crates/lingua-bench/** |
| P5 Haiku | scripts/** except gate.ps1, slot.ps1, validate-refactor.ps1 |
