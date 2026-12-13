# M0, wave 5: the two missing scales of tension

One packet, in `crates/sim`. M0 asks for tension at four scales: the person, the group, the locality and the world. Persons and the locality exist. This wave adds groups and the world mind in their simplest working form.

## Rules

- Edit only `crates/sim/`. No external crates, no floating point, no `HashMap` or `HashSet`, no clock, no files. Random choices go through `kernel::rng` with the world's seed.
- Do not commit, push, stash or reset. Build with `CARGO_TARGET_DIR=target-sim cargo test -p sim`; `cargo clippy -p sim --all-targets` must be clean.
- The applications match on `Happening` with a catch-all arm, so adding a variant does not break them.
- Keep the tuning loop short: aim for about 20 tool calls. If a bound cannot be met, keep the closest values, assert what holds, and say which bound is missed and by how much.
- Report in at most 120 words. No questions.

## What to build

**Groups.** Derived in `Sim::new` from the generated data, in a fixed order: one **household** for every home with two or more residents, then one **crew** for every workplace with two or more workers.

```rust
pub enum GroupKind { Household, Crew }
pub struct Group { pub id: GroupId, pub kind: GroupKind, pub place: PlaceId, pub members: Vec<PersonId> }
impl Sim {
    pub fn groups(&self) -> &[Group];
    /// The mood of a group's shared mind.
    pub fn group_mood(&self, id: GroupId) -> Tension;
    /// The groups a person belongs to.
    pub fn groups_of(&self, who: PersonId) -> Vec<GroupId>;
}
```

- A group's mood is a quick mind: every mood pass it moves a tenth of the way toward the mean tension of its members.
- It pulls its members: a person's resting level is first what it is now (their own `rest` shifted toward the locality's mood), then shifted a quarter of the way toward the mean mood of their groups. So what hits one member reaches the others even if they never meet that day.
- When a member is hit hard by an incident (the same condition that reports `Startle`), the group's mood takes a tenth of that jolt at once.

**The world mind.**

```rust
impl Sim {
    /// The mood of the world beyond this locality.
    pub fn world_mood(&self) -> Tension;
}
```

- Drawn from the seed at the start, each part between 10% and 35%.
- Slow: once a game day it moves 2% of the way toward the locality's mood.
- **Tidings from afar**: on average once in 10 to 20 game days, news from outside moves one drawn part of the world mood up or down by 5 to 15 points (kept between 3% and 80%). Report `Happening::Tidings { rising: bool }`.
- It pulls the locality: the locality's resting target (the mean of people's `rest` plus strain) is shifted 15% of the way toward the world mood.

**State and tests.**
- Include both in `hash()`. Add test switches where needed: `set_world_mood`, a way to switch tidings off, and a way to switch contact off.
- The same seed and calls give the same hash after 28 days.
- With contact, incidents, strain events and tidings off: a person in a group whose other members are kept tense ends up tenser after two days than an identical person in no group.
- With incidents, strain events and tidings off: the same town's mood level after 14 days is at least 3 points higher under a world mood of 70% than under one of 10%.
- Every part of every mood (person, group, locality, world) stays within 0 to 1, and over 56 days and 6 seeds the locality's parts stay strictly between 3% and 88%.
- Earlier tests pass. Adjust numbers only where these rules require it, and say which.
