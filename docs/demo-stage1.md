# Demo, stage 1: a small town you can talk in

**The owner's direction (2026-12-14).** A playable sample town with something to do in it. One key acts on whatever is nearest. A talk can go several ways. Someone standing near may overhear. A person is a small record that keeps changing (their "microcode": memory, beliefs, how they stand toward others). The Overmind of the town is the shared source of information: what people say, rumour, stereotype. People draw on it and add to it. A decision comes out as a short list of exact operations that the game executes like machine instructions. No graphics processor, no model from outside, nothing from outside.

Stage 1 delivers the town, the talk and the operations. Stage 2 adds a shop and an inventory, stage 3 a notice board and a problem to solve outside the town, stage 4 interiors and a generated past.

**Cost target:** at most 8 coordinator turns for the stage; measured when it is committed.

## Rules for all three packets

- Zero outside crates. In core crates: no floats, no `HashMap`/`HashSet`, no clock, files or threads, `#![forbid(unsafe_code)]`; chance only through `kernel::draw` and its relatives. The same seed and the same inputs must give the same state.
- Touch only the crates your packet names. Two other workers are editing other crates in this same folder at the same time. If a crate that is not yours fails to compile, wait a minute and try again; do not edit it.
- Build in your own folder: `CARGO_TARGET_DIR=target-<packet letter>` on every cargo command, run from the repository root. Finish with tests and clippy clean for your crates.
- No git commands. Final report in at most 200 words: what exists, lines of Rust, tests, what you decided that the packet left open, what does not work.
- Read `AGENTS.md`, `crates/world/src/sheet.rs`, `crates/world/src/social.rs` and the public items of `crates/talk` and `crates/know` first. The talk's six steps are in `docs/FOUNDATION.md` section 3.3.

## Packet S, the slice: `crates/overmind` (new) and `crates/app-game`

The player's experience from pressing the key to reading the answer. You own the design of the operations.

**`crates/overmind`** (depends on `kernel`, `world`, `talk`, `know`):

- **`Op`**: the instruction set. A closed enum of at most 16 operations, each with one exact effect and no free text. For example: change a belief, change a relation, change tension, add to the town's rumour, say something (act, topic, tone), end the talk. Each has a one-line spelling for the log, such as `REL edda you trust +6`.
- **`Town`**: the Overmind of one town. The shared store of what people say: claims with a strength that grows as more people hold and repeat them. A person who has never met someone starts from the town's view of them and may believe it more or less by temperament.
- **`Situation`**: everything one mind faces at one moment, built by the engine: who they are (sheet, temperament, tension), how they stand toward the speaker, what they believe that bears on the topic, the move and how it weighed (`talk`), the town's mood and view, who is in earshot.
- **`trait Policy { fn decide(&mut self, s: &Situation) -> Vec<Op>; }`** and **`Rules`**, a hand-written, readable policy. A network will replace it later behind the same trait.
- **`apply`**: the interpreter. It checks every operation against hard limits, clamps what breaks them, applies the rest to `know::Minds`, the `Town` and tension, and returns what it did. A policy can be wrong; it cannot be illegal.
- **A small generated past**, from the seed: who likes or distrusts whom (kin and workmates more often than not), and a few old deeds that some people know of. Enough that asking two people about a third gives two different answers.
- Every exchange changes something that can be named. Golden tests: the same move to a friend and to a stranger gives different operations; a lie that contradicts what the listener saw is refuted; praise warms a warm person; pressure hardens a tense one; an overhearer gains a belief about what was said; a told claim strengthens the town's rumour; a stranger is met with the town's view.

**`crates/app-game`:**

- **The plain run is the demo:** seed 1, a small town (size and people as packet W makes valid, about 44 tiles and 16 people), starting at 12:00. `--dev` adds: the overlay on from the start, every executed operation printed to standard output in its spelling, and a count over each building of the people inside.
- **The player is a person:** an id after the last villager, a sheet, a mind in `know::Minds`.
- **One key (Z or Enter)** acts on the nearest target in reach, which is marked on screen, and opens a menu of what that target offers. In stage 1 the only targets are people and the only offer is to talk, but build it as "a target offers actions" so that stalls, boards and animals can be added.
- **The talk screen:** its own full-screen panel. A large portrait (the map sprite scaled up) with the face that fits the person's tension, name and trade, their line, and the player's menu: Ask, Tell, Regard, Press, Leave; then the act, the topic (from what the player's own mind holds: people met, claims believed) and the tone. It runs through `talk::Talk` and ends by its rules.
- **One exchange:** read, weigh, contest (chance from `kernel::draw`), build the `Situation`, `Rules::decide`, `apply`, then words from `phrase::say` (packet P; code against the interface below, the crate appears while you work).
- **Overhearing:** people outdoors within a few tiles may hear, by distance and Senses. Those who heard get their own operations and show a brief mark.
- **The player learns** by being near things that happen (the simulation's `Happening`s) and by asking, so topics accumulate.
- **`--keys "Z,Down,Z,..."`**: key presses fed in before `--shot` writes its picture, so a talk can be captured without a window.
- Tests: a scripted talk of three moves ends in the same state hash twice; a talk never passes six exchanges; an overhearer's mind changes.

## Packet W, the town: `crates/genesis` and `crates/sim`

- **Small towns are valid.** For sizes 40 to 48 and 12 to 16 people, seeds 1 to 20: everyone has a home and a workplace they can reach; there is a square, a well, a tavern and at least one stall or store; forest rings the town.
- **The town is not empty at noon.** Part of the work is done outdoors and in the middle of town: someone keeps a stall, someone is at the well, someone stands watch on the square. At 12:00 on the first day, for seeds 1 to 10 with 16 people, at least 6 are outdoors.
- Keep the existing tests green. If a bound in an old test must move, say which and why.

## Packet P, sentences from metadata: `crates/phrase` (new, depends on `kernel`, `world`, `talk`)

A sentence is built from roles by rules of English, never picked from a list of finished lines.

```rust
pub trait Names {
    fn person(&self, id: PersonId) -> &str;
    fn place(&self, id: PlaceId) -> &str;
    fn incident(&self, what: u8) -> &str;      // "a fire", "a brawl"
}
pub struct Speaker { pub id: PersonId, pub wits: u8, pub warmth: u8, pub tension: Tension }
pub struct Frame {
    pub act: talk::Act,
    pub tone: talk::Tone,
    pub claim: Option<Claim>,          // what: who did what to whom, where, on which day
    pub evidence: Option<Evidence>,    // how the speaker knows
    pub source: Option<PersonId>,      // who told the speaker
    pub confidence: Unit,
    pub about: Option<PersonId>,       // a person asked or spoken about, when there is no claim
}
pub fn say(frame: &Frame, speaker: &Speaker, listener: PersonId, today: u32, names: &dyn Names, seed: u64) -> String;
```

- **Roles to words:** who, what, to whom, where, when ("today", "yesterday", "three days ago"), and how the speaker knows ("I saw", "Tom told me", "they say"). The speaker is "I" and the listener "you" wherever they appear in the claim. Nobody's sex is known: use names, or "they".
- **Every act of `talk::Act` has a construction**, and the tone bends it.
- **The same content has several constructions** (order of parts, one sentence or two, with or without the source first). The seed picks among them.
- **The speaker shapes it:** low Wits gives short, clipped sentences and few words; middling Wits plain speech; high Wits a subordinate clause and a wider choice of words. High tension shortens and repeats.
- **Never a referent that is not in the frame.** Low confidence hedges; it does not invent.
- At most 600 lines with tests, word tables under 6,000 bytes. Tests: every act gives a non-empty line ending in punctuation; "I" and "you" replace the speaker and the listener; three levels of Wits give three different lines for one frame; two seeds give two constructions; a frame without a place names no place; 200 frames from varied inputs give at least 120 distinct lines.
