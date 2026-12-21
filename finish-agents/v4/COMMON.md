# Rules for the four workers (read once, then your own file)

Goal: plan "Lingua v4". Design: `docs/lingua.md` **section 22.16 only** (last section; use Grep `### 22.16` and read from there). The plan text is
`E:\uknown-lingua-evidence\finish-agents\v4\PLAN.md` (Polish); read only the packet sections your file names (line ranges given). Where your file
and the plan differ, YOUR FILE WINS: it has been checked against the code, the plan has not.

## 1. STOP: code only (the owner's order, over everything)
- No cargo in any form, no `slot.ps1`, `gate.ps1`, lab, dialogue suites, game, nor an executable already built. No `cargo fmt`.
- **Do not write tests now.** The "Testy" and "Akceptacja" parts of the plan are for later. Only fix an existing test when your change of a type or an array
  length stops it compiling (a missing struct field, a count).
- So you must be the compiler. Before using a name, look up its signature, visibility, fields and imports with Grep/Read. After each packet re-read every
  piece you changed and check: types, borrows (a `&self.x` held across `&mut self`), moved values, missing match arms on enums you extended
  (`grep -rn "EnumName::"`), struct literals of structs you extended (`grep -rn "StructName {"`), callers of changed signatures, unused imports, `pub(crate)` types leaking through `pub` items.

## 2. One shared checkout: `E:\Git\uknown-lingua`, branch `main`
- Four workers edit it at the same time. Edit ONLY files of your lane, plus the exact places in other lanes' files that your file allows.
- Use the Edit tool with small unique anchors, never Write over an existing file, never a script that rewrites a shared file. When Edit says the file changed
  since you read it, read that place again and repeat.
- No git command that writes: no add, commit, stash, checkout, switch, reset, restore, rebase, push. Reading (`git diff -- <file>`, `git log`, `git show`) is fine.
  The lead commits. `git diff` shows the others' work too: look only at your files.
- Do not touch `concat.txt`, `.claude/`, `golden/*`, `D:\Git\uknown`.
- Code of another lane that you call may not be written yet. Call it by the signature in section 5; do not write a substitute.

## 3. Hard rules of the code
- Core crates (`lingua`, `know`, `kernel`, `world`, `genesis`, `town`): no floats, no `HashMap`/`HashSet`, no clock, no files, no threads, no `unsafe`.
- Chance only through `kernel::draw` / `draw_below` with your own salt constant; take no draw from an existing stream order.
- Enums and tables grow only at the END. `Concept::ALL` (115) is untouchable.
- Everything new for the player is behind its switch (`Organic`: `canon`, `norms`, `learning`, `basis`; `memory`, `intent` exist). Switch off = same hash, same text.
  New state goes into a hash only when non-empty.
- Every new wording must be readable back by the reader as the same meaning. Build it with `lingua::english::say::Say` when it can be; a fixed wording goes
  in as a variant of `lingua::english::lead::Response` (shared file: append at the end of the enum and of its `match`es only).
- A resident states only what it holds, remembers, sees, knows of itself or infers by a named rule. No invented name, place or number. No he/she for a third
  person: use the name.
- English in code, comments and game text. Short doc comments in the style around you. Do not name other repositories.
- Style of the code base: lines up to about 150 characters, no reformatting of lines you do not change.

## 4. Lanes
| Lane | Owns |
|---|---|
| **A** language | `crates/lingua/**`, `crates/grammar/**`, `scripts/mcl-check.py`, `docs/mcl-*`, in round 3 also `answers/{common,news,place,holdings,work}.rs` (packet Z16) |
| **B** answers and memory | `crates/town/src/answers/**`, `memory.rs`, `basis.rs`, `reply.rs`, the daily call in `board.rs` |
| **C** talk and duties | `crates/town/src/{speech.rs,speech/**,norms.rs,request.rs,turns.rs,repertoire.rs,variants.rs,intention.rs,lib.rs}`, `crates/town/data/**`, `docs/measures/**` |
| **D** world, beliefs, lab | `crates/world/**`, `crates/genesis/**`, `crates/know/**`, `town/src/{trace,canon_claims,plausible,hear,lore_seed,deceit,listening}.rs`, `crates/app-headless/**`, `crates/app-game/**`, `crates/overmind/**`, `crates/phrase/**`, `docs/dialogs/**`, `scripts/**` |

## 5. The contract (already in the tree unless marked)
Written by the lead: `town/src/basis.rs` (`Basis`, `name()`), `town/src/trace.rs` (`STAGES`, `Trace::push`), `town/src/norms.rs` (types, `between`, `of`),
the four switches, `ReplyPart.{basis,why}`, `Turn::with_basis(self, Basis)`, `Turn::because(self, Message)`,
`Trade.{canon,norms,learning,basis: bool, trace: Option<&RefCell<Trace>>, duties: Option<&Duties>, learnt: Option<&Repertoire>}`, `Chat.duties`,
`mod` lines for `basis trace norms canon_claims plausible` and `answers::{selfmodel,canon,coined}` (files marked below are still missing).

To be written, signatures fixed:
```rust
// A: crates/lingua
enum Ent { .., Kind(Concept), Canon(u32) }      enum Source { .., Legend }      // text: `K Dragon`, `C 4`, `s:Legend`
Concept::{Dragon, King, Sea, Capital, Mountains, Legend, Exist, Grandfather, Grandmother, Refuse, East, South, West}  // this order, legend names the same
LanguageContext { .., learned: Vec<(String, String)>, coined: Vec<(String, Concept)> }   // paraphrase rules; (lower-case word, parent kind)
english::intents::match_extra(line: &str, rules: &[(String, String)]) -> Option<String>
english::learn (new file learn.rs):
  struct Definition { word: String, parent: Concept }
  definition(text: &str, cx: &LanguageContext) -> Option<Definition>            // "A crossbow is a kind of bow." / "A crossbow is a bow."
  parent_fragment(text: &str, cx: &LanguageContext) -> Option<Concept>          // "A kind of bow." / "A bow." after "What is a crossbow?"
  asked_word(text: &str) -> Option<String>                                      // "What is a crossbow?" -> "crossbow", only when no known word
  struct Hypothesis { head: String, pattern: String, canonical: String, line: String }  // fancy | "fancy {x}" | "Do you want {x}?" | "Do you want a drink?"
  hypotheses(text: &str, cx: &LanguageContext) -> Vec<Hypothesis>               // candidates with a clean reading, best first
// B: crates/town
memory::Kind::Decision; Mem { .., why: Option<Message> }
memory::decision(holder, other, decided: &Message, why: &Message, when: When, p: &Profile) -> Option<Mem>
memory::said(holder, listener, said: &Message, when: When, p: &Profile) -> Option<Mem>       // only if own lines are not noted today
Memory::consolidate(&mut self, who: PersonId, today: u32, p: &Profile) -> u32
answers::query::{Query { me, asker, now, g, tr }, Found { message, basis, certainty, day, teller }, ask(&Query, &Message) -> Vec<Found>, answer(&Query, &Message, Register) -> Option<Turn>}
answers::canon::{asks(act, &Content) -> bool, reply(..) -> Option<Turn>}        answers::coined::{asks, reply}
// C: crates/town
Duties::{promised(&mut self, speaker, listener, m: &Message, now) -> Option<u32>, settle(&mut self, minds: &know::Minds, today: u32) -> Vec<u32>, hash_into(&self, &mut Hash64)}
Repertoire: struct Coined { key: u64, text: String, parent: Concept, from: u32, day: u32 }, MAX_COINED 16, coin(&mut self, text, parent, from, day) -> Gain,
  coined_of(&self, key: u64) -> Option<&Coined>, coined(&self) -> &[Coined]
  struct Learned { pattern, canonical: String, uses: u16, from: u32, day: u32 }, MAX_LEARNED 8, learn_pattern(&mut self, pattern, canonical, from, day) -> bool,
  learned_rules(&self) -> Vec<(String, String)>, used(&mut self, pattern: &str)
// D
world::canon::* as in the plan (Z1), with `Rel::Exists` added at the end; `World.canon: canon::Canon` last field
town::canon_claims::{message_of(&Canon, &Fact) -> Option<Message>, claim_of(&Canon, &Fact) -> Option<Claim>, instantiate_person, appears}
town::plausible::plausible(claim: &Claim, listener: PersonId, speaker: PersonId, g: &Ground) -> (u8, &'static str)
know::Minds::discredit(&mut self, listener: PersonId, teller: PersonId, keep_permille: u16, now: GameTime) -> u32
town::lore_seed::seed_canon(minds: &mut Minds, world: &World, now: GameTime)      world::Evidence::Opinion
```

### Shapes of the canon's messages (D builds them, B answers from them)
| Fact | Message |
|---|---|
| `Exists` of a creature / person / place | `Assert Exist agent:K Dragon` / `agent:C id` |
| king `Rules` capital | `Assert Be theme:C king quality:Desc King given of:<node C capital>` |
| dragons `LivesIn` mountains | `Assert Live agent:K Dragon place:C mountains` |
| sea `LiesToward(East)` | `Assert Be theme:C sea place:<concept East as a Desc or the form valid.rs takes for a direction>` |
| forebear `KinOf` person | `Assert Be theme:C a quality:Desc Grandfather given of:<node Person p>` |
| forebear `Saw` dragon | past `See agent:C a theme:K Dragon` |
The names of canon entries are not in the message: B takes them from `g.sim.world().canon.entry(id)` (`Np::Name`), else `Np::The(concept)`.

### What the reader gives (A makes it so, B, C and D match on it)
| Line | Message |
|---|---|
| Do dragons exist? / Dragons live in the mountains. | `AskIf Exist agent:K Dragon` / `Assert Live agent:K Dragon place:Desc Mountains` |
| Is there a king? / Who is the king? / Where is the sea? | as "Is there a smith?", "Who is the smith?", "Where is the well?" read today, with `King`, `Sea` |
| Have you heard of dragons? / Have you ever seen a dragon? | `AskIf Hear agent:addressee topic:K Dragon` / `AskIf See agent:addressee theme:K Dragon` |
| Why? Why not? | `AskWh(Why) Refuse agent:addressee` with no theme |
| Why did you refuse? Why won't you tell me? | `AskWh(Why) Refuse agent:addressee` past / `AskWh(Why) Tell agent:addressee recipient:speaker negative` |
| Why did you say that? | `AskWh(Why) Say agent:addressee` past |
| What do people say about me? / What have you heard about me? | `AskWh(What) Say agent:Desc Person topic:speaker` / `AskWh(What) Hear agent:addressee topic:speaker` |
| Alta thinks Tom stole the bread. | as "Alta says Tom stole the bread." reads today, with certainty `Guess` |
On the English side (`Utterance`/`Content`) the same holds: `Concept::Exist`, `Arg::Thing { concept: Dragon, det: Bare (plural) .. }`. B and C match on `Content` or on the message, whichever the place already uses.

## 6. Report (at most 150 words, no questions back)
Packets done; files; signatures that differ from section 5 and why; what reality contradicted and what you did; the five places you are least sure compile, with
file:line; anything left out. Write "not compiled, not tested". If a packet cannot be done as written, do the part that can, and say exactly what is missing.
