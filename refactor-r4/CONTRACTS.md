## Shared contracts (fixed by the lead now; lanes code against them in parallel)

**C-RULE v2: motive extension contract** (lane 3 implements in Rust, lane 1 renders it in the generator)
```rust
// crates/town/src/motive/extension.rs (new, lane 3)
pub(crate) const RULE_CONTRACT: u32 = 2;
pub(crate) struct RuleView<'a> {            // shared references only
    pub who: PersonId, pub me: &'a Stand, pub near: &'a [(i32, PersonId)],
    pub working: bool, pub variants: bool,
    pub earlier: &'a [Candidate],           // what the 8 built-in sources emitted
    pub life: &'a Life,                     // read-only
    pub sim: &'a Sim,                       // or whatever Ctx can lend immutably; deviation goes in the report
}
pub(crate) struct Emitter<'a> { out: &'a mut Vec<Candidate> }   // private field
impl Emitter<'_> { pub(crate) fn emit(&mut self, c: Candidate) -> u16 /* via append() */ }
pub(crate) type RuleSource = fn(&RuleView<'_>, &mut Emitter<'_>);
pub(crate) struct Rule { pub id: &'static str, pub enabled: bool, pub source: RuleSource }
pub(crate) fn run_rules(rules: &[Rule], view: &RuleView<'_>, out: &mut Vec<Candidate>);
```
Generated files (rendered by `rules.py`, never written by hand): `rules/<id>/mod.rs` holds `pub(super) const ID: &str = "<id>";` and `pub(super) fn source(v: &RuleView<'_>, e: &mut Emitter<'_>)`. `rules/index.rs` holds `pub(super) const RULES: [Rule; N]` with `id: "<manifest id>"`, plus `pub(super) const MODULE_IDS: [&str; N] = [<mod>::ID, …]`. `rules.py` has `CONTRACT_VERSION = 2` and writes it into index.rs as `pub(super) const CONTRACT: u32 = 2;`. A Rust test asserts `CONTRACT == RULE_CONTRACT` and `RULES[i].id == MODULE_IDS[i]`. The 8 built-in `SOURCES` keep their mutating signature; only generated rules use v2.

**C-OUT: room for a recipe's outputs** (lane 3 writes it, lane 2 calls it)
`impl Living { pub(crate) fn room_for_outputs(&self, world: &World, tavern: PlaceId, seller: PersonId, outputs: &[(Kind, u16)]) -> bool }`. It is pure, and the executor in `living/work.rs` uses the same function, so the answer and the action cannot diverge.

**C-WAIT: end of a wait** (lane 4, inside `dialogs/scenario.rs`)
`pub(crate) fn wait_end(now: GameTime, w: &Wait) -> Result<GameTime, WaitError>` with checked mul/add, used by the parser, the scenario lab and ChatLab.

**C-SHIFT:** `chat_script::Cmd::shifted(&self, base: GameTime) -> Option<GameTime>` (checked). Its caller in `save/cli.rs` handles `None` as a readable error.

**Exit codes of `line_gate.py`:** 0 = ok or report-only, 1 = over the limit (strict), 2 = BLOCKED or tool error (always passed on by `gate.ps1`, even in report-only mode).

## Sync points (the lead releases the dependent batch only after integrating the first one)

| SP | First | Then | Why |
|---|---|---|---|
| SP1 | 3.3 (C-OUT) | 2.9 | the cook's answer calls `room_for_outputs` |
| SP2 | 1.4 + 3.4 | lead runs `rules.py sync` once | index.rs re-rendered with v2 |
| SP3 | 1.5, 2.10, 3.6, 4.8 | 1.8 | data split after the code splits and validators |
| SP4 | 2.3 | 4.5 | /why tests depend on the refusal contract of L41 |
| SP5 | 3.5 | 3.7 | add-on tests use the trade projection |

