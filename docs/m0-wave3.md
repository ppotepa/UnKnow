# M0, wave 3: tension that changes behaviour

One packet, in `crates/sim`. After wave 2 the locality's mood stays between 17% and 21% for a whole month and tension changes nothing people do. This wave builds the first feedback loops of [FOUNDATION.md, section 6.3](FOUNDATION.md#63-what-it-does), so that towns differ, moods last for days, and a visitor can see the mood in who is out and how they move.

## Rules

- Edit only `crates/sim/`. No external crates, no floating point, no `HashMap` or `HashSet`, no clock, no files. Every random choice goes through `kernel::rng` with the world's seed.
- Do not commit, push, stash or reset.
- Build with `CARGO_TARGET_DIR=target-sim cargo test -p sim`; `cargo clippy -p sim` must be clean.
- Keep the public interface. Additions are listed below. `Happening` and `Body` may gain nothing beyond what is listed.
- You may run `CARGO_TARGET_DIR=target-sim cargo run --release -p app-headless -- --seed N --days 28` to see a generated town of 30 people. Do not edit that crate.
- Report in at most 150 words: what changed, the measured table asked for at the end, anything left undone. No questions.

## What to build

**1. The mood is a slow mind of its own.**
- The locality's mood no longer just follows the mean of its people. It has a memory: left alone, each part returns toward the mean of the people's `rest` with a half-life of about 3 game days.
- People pull it: every mood pass it moves a small step (about 2%) toward the mean tension of the people.
- Shocks and quarrels push it directly: an incident adds its share at once, a quarrel a small one.
- People's resting level is their own `rest` shifted **half** of the way toward the mood (it was a quarter). So a tense town keeps its people tense, and they keep it tense: this is the loop. It must be damped, see the bounds below.

**2. Every town starts with a past.** In `Sim::new`, draw from the seed how the last week went: with about equal chance a calm town (mood near the mean rest), an uneasy one (one part raised by 15 to 30 points) or a troubled one (one or two parts raised by 30 to 50 points). People start at their resting level for that mood.

**3. News travels by word of mouth.** Each incident gets a number. People who were hit by it know of it. In a contact, a person who knows tells one who does not, with a chance of about one in two; the hearer gets a jolt of about 40% of what a person at the scene got, scaled by their neuroticism, and now knows it too. Knowledge of an incident is forgotten after 3 game days. Keep the bookkeeping small (for example a 64-bit mask per person over the most recent incidents). Add `Happening::News { from: PersonId, to: PersonId }` for a telling.

**4. Habituation.** A person's jolt from an incident or from news shrinks with the number of incidents they have learned of in the last 3 days: the first counts in full, and each further one counts for about 30% less than the one before.

**5. A tense town makes its own trouble.** The rate of spontaneous incidents rises with the mood's level: about one every two days when the mood is under 20%, up to about two a day when it is over 60%. Insults become the most common kind when irritability leads, thefts when suspicion leads.

**6. Tension changes what people do.**
- **Staying in.** When a slot's activity is `Social` or `Errand`, a person whose anxiety or suspicion is above a threshold goes home (or stays there) for that slot. The threshold falls as the mood rises: about 60% in a calm town, about 40% in a troubled one. So a troubled town's square is emptier in the evening.
- **Hurry.** A person with anxiety above 50% walks faster: a tile in 13 game seconds where it is normally 20.
- **Keeping away from the stranger.** A person outdoors and not walking, with suspicion above 55%, who finds the player within 2 tiles at a contact pass, moves to a free walkable tile 3 or 4 tiles away from the player if there is one, and faces the player.
- Add `pub fn wary_of_stranger(&self, who: PersonId) -> bool` (suspicion above 55%) for the game's use.

**7. Relief stays**, and gains one rule: on a day with no incident, the evening gathering lowers the mood itself a little, as well as the people present.

## Bounds, as tests

Use hand-built worlds as before (12 to 16 people, with homes, a square and a tavern, and varied routines).

- Two runs with the same seed and calls give the same hash after 28 days.
- Over 28 days and at least 6 seeds: in every seed each part of the mood stays strictly between 3% and 88%; nothing is stuck (in at least 4 seeds, the mood's level at daily noon samples spans at least 6 percentage points).
- Towns differ: across 12 seeds the mood's level at noon of day 3 spans at least 15 points between the calmest and the tensest.
- A troubled start with no further incidents (give the test a way to switch spontaneous incidents off, for example a `pub fn set_incidents(&mut self, on: bool)`) calms down: the level after 14 days is at least 10 points lower than at the start.
- With incidents off, the number of people outdoors at 19:30, averaged over days 2 to 6, is lower in a town started troubled than in the same town started calm. (Give tests a `pub fn set_mood(&mut self, mood: Tension)` that also moves people to their resting level for it.)
- An incident that half of the people witness reaches most of the others as news within a day when they mix, and they forget it after 3 days.
- A suspicious person standing still moves away when the player stands next to them, and a calm one does not.
- All earlier tests still pass. Adjust numbers in them only where these rules require it, and say which.

## What to report

For seeds 1 to 6 of the generated town, from the headless runner over 28 days: the lowest and highest daily mood level, mean quarrels per day and mean incidents per day.
