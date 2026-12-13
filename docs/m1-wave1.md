# M1, wave 1: the sheet, the move, and what is known

Milestone M1 is the interaction model ([FOUNDATION.md](FOUNDATION.md), sections 3.3 to 3.6 and 7.1 to 7.4). This wave builds its two pure-logic halves as new crates. Nothing in the running game changes yet. Wave 2 puts a mind's decision (`overmind`) between them and wires them into the simulation.

**Cost target for this wave** (see [AGENTS.md](../AGENTS.md)): at most 8 coordinator turns, workers on the mid-size model, at most $2.50 per 1,000 lines of Rust. It is measured with `scripts/session-cost.py` when the wave is committed.

## Already in place (the coordinator's part)

- `crates/world/src/sheet.rs`: `Attribute`, `Skill`, `Sheet`. `Sheet::effective(skill, tension)` is the number to use in any contest.
- `crates/world/src/social.rs`: `Claim`, `DeedKind`, `Feeling`, `Evidence`, `Belief`, `Deed`, `Relation`.
- Every `Person` has a `sheet`.

Read both files before starting. Do not change them.

## Rules for both packets

- One crate each. Touch nothing outside it. The crate's `Cargo.toml` follows `crates/voice/Cargo.toml`; its only dependencies are `kernel` and `world`. No outside crates.
- Core-crate rules: no floats, no `HashMap` or `HashSet`, no clock, files or threads, `#![forbid(unsafe_code)]`. Chance comes only from `kernel::draw` and its relatives, or from a number passed in.
- The public names and signatures below are the contract: keep them exactly, and derive `Clone, Copy, PartialEq, Eq, Debug` on the plain data types. Private design and constants are yours; tune them until the listed tests hold.
- Build in your own folder: set `CARGO_TARGET_DIR=target-<crate>` for every cargo command. Finish with `cargo test -p <crate>` and `cargo clippy -p <crate>` both clean.
- No git commands. Report in at most 150 words: lines of Rust, number of tests, and anything you changed from this packet with the reason.

## Packet T: `crates/talk` (at most 500 lines with tests)

Moves, levers and the contest: steps 1 to 3 of "how a move resolves" in section 3.3, and the rules that keep a talk alive.

```rust
pub enum Group { Contact, Information, ThirdParties, Exchange, Regard, Pressure, Belonging }

pub enum Act {
    Greet, TakeLeave, Introduce,
    Ask, Tell, Confirm, Deny, DontKnow,
    Gossip, Warn, Vouch,
    Request, Offer, Accept, Refuse, Promise, Give, Thank,
    Praise, Tease, Insult, Apologise, Console,
    Insist, Threaten,
    Invite, AskToJoin, Dismiss,
}
impl Act {
    pub const ALL: [Act; 28];
    pub const fn group(self) -> Group;          // the seven rows above, in order
    pub const fn name(self) -> &'static str;    // lower-case English for a menu: "greet", "take leave", "say you do not know"
}

pub enum Tone { Plain, Warm, Firm, Sly }

pub enum Lever { Reason, Proof, Authority, Liking, Praise, Reciprocity, Pretext, Bait, Urgency, Pressure, SocialProof, LocalReference }
impl Lever { pub const fn skill(self) -> Skill; }
// Speak: Reason, Proof, Authority. Charm: Liking, Praise, Reciprocity. Guile: Pretext, Bait.
// Grit: Urgency, Pressure. Lore: SocialProof, LocalReference.

pub struct Move { pub actor: PersonId, pub target: PersonId, pub act: Act, pub tone: Tone, pub topic: Option<Claim> }

pub struct Reading { pub levers: [Option<Lever>; 2], pub specificity: u8, pub honest: bool, pub heard_by: u8 }
/// Step 1. `known_false`: the engine knows the topic is untrue. `audience`: other people in earshot.
pub fn read(mv: &Move, known_false: bool, audience: u8) -> Reading;

pub struct Standing {
    pub relation: Relation,        // how the listener stands toward the speaker
    pub tension: Tension,          // the listener's
    pub temperament: Temperament,  // the listener's
    pub mood: Unit,                // the level of the locality's mood
    pub pushed: u8,                // times the speaker already pushed this topic in this talk
    pub contradicts: bool,         // the topic contradicts something the listener believes
}
pub struct Weight { pub power: u16, pub resistance: u16 }
/// Steps 2 and 3.
pub fn weigh(mv: &Move, reading: &Reading, speaker: &Sheet, speaker_tension: Tension, listener: &Sheet, standing: &Standing) -> Weight;

pub enum Outcome { Yields, Partly, Holds, Hardens }
/// `chance` is a raw draw. `fortune` is the speaker's Fortune, 1 to 10, and tilts it a little.
/// Chance moves the margin by at most a fifth of `power + resistance`.
pub fn contest(weight: Weight, chance: u16, fortune: u8) -> Outcome;

pub struct Talk { /* private */ }   // also Default
impl Talk {
    pub fn new() -> Talk;
    /// False for a move the rules forbid: the same Ask or Request with the same topic a second time, or any move once the talk is over.
    pub fn admits(&self, mv: &Move) -> bool;
    /// Records one exchange. `changed`: the engine could name something that changed.
    pub fn note(&mut self, mv: &Move, outcome: Outcome, changed: bool);
    pub fn exchanges(&self) -> u8;
    /// How often this topic was pushed so far, for `Standing::pushed`.
    pub fn pushed(&self, topic: Option<Claim>) -> u8;
    /// True when the last two exchanges ended Holds or Hardens: the wall the player must be shown.
    pub fn wall(&self) -> bool;
    /// True after TakeLeave or Dismiss, after two exchanges in a row that changed nothing, or after six exchanges.
    pub fn over(&self) -> bool;
}
```

**Behaviour.**

- **Levers.** Each act pulls at most one lever by its nature, and the tone may add a second: Warm adds Liking, Firm adds Pressure, Sly adds Pretext, Plain adds none. Acts that persuade nobody (Greet, Thank and the like) pull none. Write the act-to-lever table once, in one `match`.
- **Specificity** is the topic's `Claim::specificity()`, or 0 without a topic.
- **Power** rises with the speaker's `effective` skill for each lever pulled, with specificity (and Speak makes each point of it worth more), and with fit. Fit: Liking, Praise and Reciprocity suit a warm, sociable listener; Reason, Proof and Authority a disciplined one; Urgency and Pressure a neurotic one; SocialProof and LocalReference one low in openness. The speaker's effective Read scales how much fit counts. A dishonest move (`honest == false`) draws its power from the speaker's effective Guile, whatever levers it pulls.
- **Resistance** rises with `standing.relation.distance()`, with negative trust, with the listener's suspicion, with the listener's tension level and the locality's mood, with each earlier push of the topic, with `contradicts`, and with the listener's effective Grit against Urgency and Pressure. An audience (`heard_by`) raises resistance to the Pressure group and to Insult.
- **Contest.** The margin is `power - resistance` shifted by chance. Clearly positive gives Yields, slightly positive Partly, slightly negative Holds, clearly negative Hardens.

**Tests** (each compares two cases that differ in one thing):

1. `Act::ALL` holds 28 distinct acts, every group has at least two, every name is non-empty and distinct.
2. Each of these raises power: a higher skill for the lever, a topic against no topic, a fitting listener against an unfitting one.
3. A rattled speaker (high own tension) has less power than the same speaker calm.
4. Each of these raises resistance: a stranger against a friend, negative trust, higher suspicion, a higher town mood, a second push, a contradiction.
5. A lie's power follows Guile: with Guile raised and all else equal it grows, with Speak raised it does not.
6. `contest`: far more power than resistance yields at any chance, far less hardens at any chance, an even weight gives different outcomes at the lowest and the highest chance.
7. A talk is over after six exchanges, after two unchanged exchanges, and after TakeLeave; it does not admit the same Ask twice; `wall` is true after two Holds in a row and false after a Yields.

## Packet K: `crates/know` (at most 550 lines with tests)

Who knows what: the belief store, witnessing a deed, telling, and finding a lie out. Sections 7.1 and 7.4, steps 1 to 3 of the chain. Institutions and records come in M2.

```rust
/// Two claims that cannot both be true: two `Did` with the same `what`, `to` and `day` but a
/// different `who` or `place`; two `Feels` with the same `who` and `toward` but a different
/// feeling; two `Happened` with the same `place` and `day` but a different `what`. Nothing else.
pub fn contradicts(a: &Claim, b: &Claim) -> bool;

pub struct Onlooker { pub who: PersonId, pub steps: u32, pub senses: u8, pub busy: bool }

pub enum Heard { New, Known, Doubted, Refuted { liar: PersonId } }

pub struct Minds { /* private */ }
impl Minds {
    /// One mind for each id from 0 to `people - 1`. The player is a person like any other.
    pub fn new(people: usize) -> Minds;
    /// In a fixed order: sorted by claim.
    pub fn beliefs(&self, who: PersonId) -> &[Belief];
    pub fn holds(&self, who: PersonId, claim: &Claim) -> Option<&Belief>;
    /// Stores a belief as it is, replacing one with the same claim. For genesis and tests.
    pub fn learn(&mut self, who: PersonId, belief: Belief);
    /// How `from` stands toward `to`. `Relation::STRANGER` until something changes it.
    pub fn relation(&self, from: PersonId, to: PersonId) -> Relation;
    /// Adds to the three parts and clamps them to their ranges.
    pub fn adjust(&mut self, from: PersonId, to: PersonId, familiarity: i16, liking: i16, trust: i16);
    /// Step 2 of the chain. Returns the onlookers who noticed, in ascending id order.
    pub fn witness(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Vec<PersonId>;
    /// Step 3: `teller` states `claim` to `listener`.
    pub fn tell(&mut self, teller: PersonId, listener: PersonId, claim: Claim, now: GameTime) -> Heard;
    /// Forgetting. Calling it twice at the same `now` changes nothing more.
    pub fn fade(&mut self, now: GameTime);
    pub fn hash(&self) -> u64;
}
```

**Witnessing.**

- The doer, and the person it was done to if there is one, always hold the deed's claim with evidence `Own` at full confidence.
- An onlooker notices for certain within `2 + senses` steps. That reach is halved when `dark` and halved again when `busy`. Up to 3 steps beyond it the onlooker notices with an even chance, drawn with `kernel::chance` on `kernel::stream::TALK` from the seed, the onlooker's id and the deed's day.
- A witness holds the claim with evidence `Witnessed`, confidence 95%, 0 hops.

**Telling.** Let `T` be the teller's own belief in the claim. It may be absent: the teller is inventing it.

The listener's new belief: evidence `Told` if `T` is absent or `T.evidence >= Witnessed`, else `Hearsay`; `teller` is the teller; `via` is `T.teller`; `hops` is `T.hops + 1`, or 1 if `T` is absent. Confidence starts at 70% for `Told` and 45% for `Hearsay`, is scaled by the listener's trust in the teller (half at trust -100, unchanged at 0, 1.3 times at +100), loses 8 points for each hop after the first, and stays between 5% and 95%.

Take the first case that applies:

1. The listener already holds this claim. Result `Known`. If it came from a different teller, confidence rises by 15 points, to 95% at most.
2. The listener holds a belief `E` that `contradicts` the claim:
   - **a.** `E.evidence >= Witnessed`: the listener knows better. Nothing is stored. The culprit is `T.teller` if the teller is only passing it on, otherwise the teller. Result `Refuted`.
   - **b.** `T.evidence >= Witnessed` and `E` is weaker: the listener drops `E` and takes the new belief. The culprit is `E.teller`. Result `Refuted`.
   - **c.** Both versions lead back to one person: one of `E.teller`, `E.via` equals one of the teller (when `T` is absent or has no teller), `T.teller`, `T.via`. That person told two versions and is the culprit. `E` loses half its confidence and the new version is not stored. Result `Refuted`.
   - **d.** Otherwise: both versions are kept, each at 60% of its confidence. Result `Doubted`. Nobody is blamed.
3. Otherwise the belief is stored. Result `New`.

**Being found out** (every `Refuted`): the listener's trust in the culprit falls by 40 and liking by 15. The listener gains the belief `Did { who: culprit, what: Lie, to: Some(listener), place, day }`, with the place of the refuted claim (or `PlaceId(0)` if it has none), today's day, evidence `Own`, confidence 95%. If the teller is not the culprit, the teller was an honest carrier: the teller's own belief `T` loses half its confidence and the teller's trust in the culprit falls by 25.

**Forgetting.** A belief held by `Told` or `Hearsay` is dropped when it is older than 3 days and under 30% confidence, or older than 12 days. `Own` and `Witnessed` stay.

**Tests.**

1. A beating in an alley: two onlookers near, one far and busy. The two near ones and both people involved know; the far one and an uninvolved fourth person hold nothing.
2. With no onlookers, only the two involved know.
3. A chain A to B to C: evidence goes `Told` then `Hearsay`, hops rise, confidence falls, `via` names the earlier teller.
4. `a_lie_told_to_two_friends_is_found_out_through_them`: a liar tells one friend that X stole and the other that Y stole (same thing, same day). When the friends talk, the result is `Refuted` with the liar as culprit, both now trust the liar less, and the one who was told holds a `Lie` deed against the liar.
5. A lie refuted by a witness: the witness tells the deceived friend the true version, and the liar is the culprit.
6. A listener who witnessed the deed refutes a false version told to them.
7. Two unrelated tellers with different versions give `Doubted`, and nobody loses trust.
8. A second, different teller of the same claim raises confidence.
9. A distrusted teller leaves less confidence than a trusted one.
10. `fade` drops old weak hearsay, keeps what was witnessed, and is the same when called twice.
11. The same sequence of calls gives the same `hash`; a different sequence gives a different one.
