# M0, wave 4: moods that last, and news that is spoken

Two small packets. After wave 3 every town drifts back to a mood of about 20% within three weeks, staying in shows only on the first evening of a troubled town, and a telling of news has no spoken line.

## Rules for both

- Edit only your crate's folder. No external crates, no floating point, no `HashMap` or `HashSet`, no clock, no files. Random choices go through `kernel::rng` with the world's seed.
- Do not commit, push, stash or reset. Build with your own target folder (`CARGO_TARGET_DIR=target-<name> cargo test -p <name>`); clippy must be clean.
- The applications match on `Happening` with a catch-all arm, so adding a variant does not break them.
- Report in at most 120 words. No questions.

## Packet S4: `sim`

**1. Lasting strain.** A town carries a `strain: Tension`: troubles that do not pass in days (a bad harvest, a feud, fear of the road).
- Drawn in `Sim::new` from the seed, in place of the drawn past of wave 3: about a third of towns calm (every part 0 to 5 points), a third uneasy (one part 10 to 20), a third troubled (one or two parts 20 to 35). The mood starts at its resting target.
- The mood's resting target is the mean of the people's `rest` plus the strain. Everything else about the mood stays.
- Strain changes rarely: on average once in 6 to 10 game days an event either starts a trouble (a drawn part gains 10 to 25 points, capped at 40) or ends one (the largest part halves). The two are about equally likely, and ending is certain when the level of strain is above 30 points. Report `Happening::Strain { rising: bool }`.
- Add `pub fn strain(&self) -> Tension` and, for tests, `pub fn set_strain(&mut self, strain: Tension)` (which also moves the mood and the people to their resting levels) and a way to switch strain events off.

**2. Staying in is gradual.** Replace the threshold rule for `Social` and `Errand` slots. The chance that a person stays home for such a slot is `2 × (max(anxiety, suspicion) − 15%) + 1.5 × (mood level − 20%)`, clamped between 0 and 90%, drawn once per person, slot and day.

**Tests**, with hand-built towns as before:
- Same seed and calls, same hash after 56 days.
- Lasting differences: across 12 seeds, the mood's mean level over days 29 to 56 spans at least 12 points between the calmest and the tensest town, and every part stays strictly between 3% and 88% throughout.
- A lasting sign: with incidents and strain events off, the mean number of people outdoors at 19:30 over days 8 to 21 is at least 20% lower with a troubled strain (30 points in anxiety and suspicion) than with none, in the same town.
- Strain events: between 3 and 12 of them in 56 days, in most of 12 seeds.
- Earlier tests pass. Adjust numbers only where these rules require it, and say which.

**Report** for generated towns, seeds 1 to 6, 56 days (extend the ignored report test that exists): the mean mood level over days 1 to 28 and over days 29 to 56, and the mean number outdoors at 19:30 in each half.

## Packet V4: `voice`

Add `Occasion::Rumour`: the speaker tells `other` about trouble they heard of. The line may say only that something happened, without inventing what: that there was trouble, that someone was frightened or wronged, that people are talking, that one should take care. Anxious speakers sound afraid, irritable ones blame, suspicious ones hint at someone unnamed, calm ones play it down. Build the lines from fragments as the other occasions do, and keep the whole table under the 6,000 byte bound that the existing test checks.

**Tests**: extend the existing grid tests to cover the new occasion; at least 24 distinct rumour lines over the grid; every one at most 72 printable ASCII characters. Print 20 of them in a throwaway run, read them, fix what is ungrammatical, and include six in the report.
