# P12a: W cases the chat lab cannot set up from docs/dialogs/exchange-controls.txt

Written by H2 with the packet P12a. "Written" means a scenario is in `docs/dialogs/exchange-controls.txt`.
The fixture format accepts only `say`, `whisper`, `say-to`, `bystander`, `resident role`, `seed`, `time` and check lines.
Each chat command below exists in `crates/app-headless/src/chatlab/command.rs` (HELP) but has no fixture line yet.
The older `uknown-headless dialogs` format (`crates/app-headless/src/dialogs/scenario.rs`) already reads `need`, `mood`, `trait`,
`place`, `wait` and `bystander` lines; its runner has no MCL checks, so it cannot assert the exchange meaning.

| Case | State it needs | Lab route today | Missing piece | Build needed |
|---|---|---|---|---|
| W03 (usual range) | the resident knows what she usually sells, with an empty stock | `/knows "TEXT" [from SEL]` plants a remembered statement; `/add smith at 2` for a teller | fixture line `knows "TEXT" from ROLE` | lab line; not written (no usual-range evidence in the file yet) |
| W06 known need and funds | a hunger or need that goods would meet, and coins to pay | `/hunger V` (need, from now on); the purse is set by the seed, and no command sets coins | fixture line `hunger N`; a coins edit (`Edits` has traits, mood and needs only) | lab line and a small Rust edit in `dialogs/scenario.rs` `Edits` |
| W07 no funds, no need, low trust, little time | `/hunger 0`, `/mood suspicion=V`, a late clock | `/mood`, `/hunger`, `/time HH:MM` all exist | fixture lines `hunger N`, `mood A=V`; `time` is already a fixture line | lab lines; the silent variant at night is not usable while the harness counts silence as an issue |
| W15 owner change, lot sells, resident leaves, offer expires | a stock lot whose owner or holder changes between lines; a resident who leaves | `/remove NAME` (resident leaves), `/wait 1d` (expiry) | no command moves a lot or its owner | Rust fixture in `crates/town` tests (a world with a priced lot, then an ownership change before acceptance) |
| W16 authorized NPC sale, repeated for workplace stock; full destination; insufficient funds | an authorized sale plan with one execution, ledger and inventory checks | `/status` and `/why` show change and obligations only | no lab command runs an authorized execution; no full-destination or low-purse state | Rust fixture in `crates/town` (`speech.rs` `mod tests`, the `Fix` helpers) with a personal and a workplace lot |
| W18 closing schedule | a resident who must close, then a separate run where time permits departure | `/time 23:30`, `/wait`, sleep from about 22:00 (`reply::asleep`) | the silent reply is counted as an issue by check-talk, so a correct departure cannot pass; no `silence` directive | a directive that accepts silence in the exchange suite; then the two runs (23:30 silent, 10:00 answered) |
| W11 after unrelated topics | a delay between the topics | `/wait 30m` or `/wait 2h` | fixture line `wait DUR` | lab line; the case with no delay is written (w11) |
| W17 partial hearing and resumption | a bystander hears a part; a resident interrupts | `/add`, `/whisper`, `/to`, `/switch NAME on|off` | none for the written form (w17); the partial-hearing switch needs `switch` | written as w17; the `/switch` variant needs a fixture line |
| Place: two inns with the same title, alias, remembered public title, private home | a town with two inns of one title, or a remembered title | `/place WORD` sets where they are met; `/knows` plants a title | no seed in the fixture has two inns of one title that is known; no fixture line for `place` | Rust fixture in `crates/town` or a chosen seed; `place WORD` fixture line |
| Valency: `trade in town` versus `trade in grain` | the verb `trade` and a place or theme | not in the legend as its own concept (`Buy`, `Sell` only) | the concept `trade` is missing from `docs/mcl-legend.tsv` | not written; a lexicon or legend change is a design step |
| Valency: `buy flour for John` | a resident named John in the seed | `/who`, `/people` list names; `/add`, `/to` can address one | the seed must be checked for a first name John that is not Wina | not written; check the seed with `/people` first |
| Scope: `I didn't say he stole it` versus `I said he didn't steal it` | none beyond the line | buildable now | none | written as x13 and x14 |
| Scope: `If I bought it, would you deliver it?` | none beyond the line | buildable now | none | written as x15 |

Not written because the packet names only the W cases and the Direction, Valency, Place and Scope groups:
Conflict, Coordination, Time, Narration, Profile, Mutations, Stress, and section 10.3 controls.

Lab route for a state that is not a fixture line: type the `/hunger`, `/mood`, `/knows`, `/remove`, `/wait` or `/place` line in a
chat script (`uknown-headless chat --script FILE`), which the check-talk runner accepts only after the fixture format gains the line.
