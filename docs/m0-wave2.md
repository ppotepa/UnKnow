# M0, wave 2: work packets

Four pieces built in parallel, one agent each. The goal of the wave is a generated locality with people who follow daily routines, carry tension that spreads, and show it in their faces and words. The coordinator wrote the data model in `crates/world/src/lib.rs` and will join the pieces in `app-game`.

## Rules for every packet

- Edit only your crate's folder (`crates/<name>/`). Do not edit other crates, the root `Cargo.toml`, or documents.
- No external crates. Standard library only.
- Do not commit, push, stash or reset.
- Build and test only your crate, with your own target folder: `CARGO_TARGET_DIR=target-<name> cargo test -p <name>`. `cargo clippy -p <name>` must be clean.
- The core rules: `#![forbid(unsafe_code)]`, no floating point (tests included), no `HashMap` or `HashSet` (use `BTreeMap`, `BTreeSet`, `Vec`), no clock, no files, no threads. Every random choice is a call to `kernel::rng` with the world's seed, so the same inputs always give the same result.
- Every public item gets a one-line doc comment. Code, comments and game text in English.
- All names, lines and designs are your own. Do not take names, characters or text from any existing game or book.
- Read `crates/world/src/lib.rs` in full. From `crates/kernel/src` read only the signatures you need (`grep -n "pub fn\|pub const\|pub struct" crates/kernel/src/*.rs`). Do not read other documents.
- If the interface below cannot work, keep to it as closely as you can and say what you changed in the report.
- Report in at most 150 words: files, deviations, test totals, anything left undone. No questions.

## Packet G: `genesis`

Depends on `kernel` and `world`. One public function, and private modules behind it as you see fit (layout, names, people).

```rust
/// Generates a locality. The same parameters always give the same world.
pub fn generate(params: &world::Params) -> world::World
```

**The land.** A square map of `params.size` tiles (assume 64 to 128). A settlement in the middle third, open country and woods around it, denser forest toward the edges, and one pond or a stream with a `Bridge` where a path crosses it. Use `Tuft` to break up grass.

**The settlement.**
- A `Square` place near the centre, about 7×7 tiles of `Path`, with a `Well` place (a `Well` tile; its `entry` is a walkable tile beside it) and two or three `Stall` tiles.
- Paths (`Path` tiles, 1 or 2 wide) from the square outward, with buildings along them.
- A building is a rectangle of `Roof` tiles with a bottom row of `Wall` tiles and one `Door` tile in that row. The tile below the door must be walkable. Buildings never touch each other; leave at least one free tile around each. Its place has `indoor: true`, `entry` on the `Door`, and `corner`, `width`, `height` covering the rectangle.
- Homes: about one for every two or three people, 3×3 to 5×4 tiles. Also one `Tavern`, one `Store`, one `Shrine`, and one or two `Workshop`s, each a little larger than a home.
- Farms at the outskirts: a `Farm` place is an outdoor rectangle of `Field` tiles, partly ringed by `Fence`, with `entry` on a walkable tile at its edge and `indoor: false`. Two to four farms.
- Every place's `entry` must be reachable on walkable tiles from the square. If an entry ends up cut off, lay `Dirt` to connect it.
- `places[i].id` is `PlaceId(i)`.

**Names.** Make the locality's name, place names and people's names from your own small syllable tables. Homes are named after the family ("Harl house"). The tavern, store and shrine get a short invented name. Keep the tables small: the whole game must fit in 500 KB.

**People.** Exactly `params.people` people, `people[i].id` is `PersonId(i)`.
- Households of one to four share a home and a family name. Ages 16 to 80.
- Trades fit the places: farmers work at a farm, a smith or carpenter at a workshop, a keeper at the store, a host at the tavern, a warden at the shrine, and so on. Every non-home place except the square and the well has at least one worker.
- Temperament: five independent draws, each the mean of two uniform draws so that the middle is more common.
- `rest`: each part between 5% and 35%, rising with neuroticism. Suspicion also rises as openness falls, and irritability as warmth falls.
- `look`: drawn from the allowed ranges. Members of a family tend to share hair colour.
- Routine: sleep at home at night, work in the day, a midday meal at home or the tavern, and an evening that depends on temperament: sociable people go to the tavern or the square, others stay home. Some visit the well or the store as an `Errand`, and some the shrine as `Worship`. Disciplined people rise earlier. Start minutes vary from person to person. Four to eight slots, sorted by minute, the first starting at or after minute 0.

**Tests.** The same parameters give the same `World::hash()`, and ten different seeds give ten different hashes. For seeds 1 to 20 at the default size, and for sizes 64 and 128: the number of people is exact; ids match indexes; every entry is walkable and reachable from the square's entry (breadth-first search over walkable tiles); every door has a walkable tile below it; no two buildings overlap or touch; every routine is sorted, non-empty, and refers to existing places; every person's home is a `Home`; the required place kinds exist; names are non-empty and people's full names are unique within a world.

## Packet S: `sim`

Depends on `kernel` and `world`. It owns everything that changes: where people are, what they feel, what time it is.

```rust
/// A person's changing state.
pub struct Body {
    /// Position in 1/256 of a tile. The middle of tile (3, 5) is (3*256+128, 5*256+128).
    pub x: i32,
    pub y: i32,
    pub facing: Facing,            // Down, Up, Left, Right
    /// Set while the person is inside a building and should not be drawn.
    pub inside: Option<PlaceId>,
    pub moving: bool,
    pub activity: world::Activity,
}

/// Something notable that just happened, for the game to show.
pub enum Happening {
    /// Two people who are near each other exchanged a word. `heated` when it was a quarrel.
    Talk { a: PersonId, b: PersonId, heated: bool },
    /// A person reacted to a shock.
    Startle { who: PersonId },
}

pub enum ShockKind { Fright, Insult, Theft }

pub struct Sim { /* private */ }

impl Sim {
    /// Starts at 06:00 on day 0 with everybody where their routine puts them.
    pub fn new(world: World) -> Sim;
    pub fn world(&self) -> &World;
    pub fn now(&self) -> GameTime;
    /// Advances game time by this many seconds, processing every due event in order.
    pub fn advance(&mut self, seconds: u32);
    /// Indexed by `PersonId`.
    pub fn bodies(&self) -> &[Body];
    /// A person's tension right now.
    pub fn tension(&self, who: PersonId) -> Tension;
    /// The locality's mood: the mind of the place.
    pub fn mood(&self) -> Tension;
    /// Tells the simulation where the player stands, in tiles. A stranger nearby raises suspicion a little.
    pub fn set_player(&mut self, at: Pos);
    /// Something happens at a tile. Nearby people are hit harder than distant ones.
    pub fn shock(&mut self, kind: ShockKind, at: Pos, strength: Unit);
    /// Moves the happenings collected since the last call into `out`.
    pub fn drain(&mut self, out: &mut Vec<Happening>);
    /// A hash of the whole changing state, for determinism tests.
    pub fn hash(&self) -> u64;
}
```

**Time.** One call of `advance(1)` is one game second. Events sit in a priority queue ordered by time, then by a sequence number so that ties resolve the same way every run. `advance` pops every event that is due.

**Routines.** Each person follows `Person::slot_at`. When a slot begins (each person, each day, shifted by a drawn offset of up to 15 minutes either way), the person leaves for the slot's place: out of the door if inside, along a path found by breadth-first search over walkable tiles to the place's `entry`, then inside if the place is indoor. For the outdoor places (square, well, farm) they stand on a free walkable tile in or beside the footprint, not all on the same tile. Walking speed is one tile per 20 game seconds, moved smoothly in 1/256 units, with `facing` following the direction and `moving` set. Two people may pass through the same tile. Someone with no path stays where they are.

**Tension.** Keep each person's tension with the time it was last brought up to date, and evaluate it lazily with `kernel::decay_toward` toward their resting level. The resting level is the person's `rest` shifted a quarter of the way toward the locality's mood. The half-life is between 2 and 8 game hours, longer for a neurotic person.

- **Contact**, every 5 game minutes: for every pair of people within 2 tiles of each other and both outdoors, or inside the same building, each moves toward the other's tension by a step of 4% to 12% of the gap, larger when the other is sociable. With a drawn chance that rises with both people's irritability, the contact is a quarrel: both gain irritability and it is reported as `Talk { heated: true }`. Otherwise, with a smaller chance, report `Talk { heated: false }`, and a calm talk between two warm people lowers both a little. A pair reports at most one talk per game hour.
- **Mood**, every 10 game minutes: the locality's mood moves a tenth of the way toward the mean tension of its people.
- **Shock**: every person within 12 tiles (and not asleep indoors) gains tension that falls off with distance and scales with `strength` and their neuroticism. `Fright` mostly raises anxiety, `Insult` irritability, `Theft` suspicion. Report `Startle` for those hit hard. The mood takes a small share at once.
- **The stranger**: at each contact pass, people outdoors within 3 tiles of the player gain a little suspicion, less if they are open.
- Tension parts never leave 0 to 1.

**Tests.** Build small worlds by hand inside the tests (a map of grass with two or three places and a few people); do not depend on `genesis`. Cover: two runs with the same calls give the same `hash()` after three game days; advancing in one call of N seconds equals N calls of one second; a person reaches the place of their next slot and is `inside` when it is indoor; nobody ever stands on a tile that is not walkable; tension left alone ends near the resting level; a tense and a calm person kept together move toward each other; a shock raises nearby people more than distant ones and decays afterwards; over 28 game days with 12 people the mood stays strictly between 2% and 90% in every part; `drain` empties the list.

## Packet V: `voice`

Depends on `kernel` and `world`. It turns a moment into one short line of speech, by rules. Later a language model can implement the same trait.

```rust
/// Why someone is speaking.
pub enum Occasion {
    /// Said in passing, to nobody in particular.
    Passing,
    /// The player walked up and addressed them.
    Addressed,
    /// A calm exchange with another local.
    Chat,
    /// A quarrel with another local.
    Quarrel,
    /// Just after a shock.
    Startled,
}

/// Everything the voice may use. It must not invent facts beyond these.
pub struct Cue<'a> {
    pub speaker: &'a world::Person,
    pub tension: world::Tension,
    pub activity: world::Activity,
    pub occasion: Occasion,
    /// Hour of the day, 0 to 23.
    pub hour: u32,
    /// The locality's mood.
    pub mood: world::Tension,
    /// The locality's name.
    pub town: &'a str,
    /// The other local in a chat or quarrel.
    pub other: Option<&'a world::Person>,
    /// Varies the choice among lines that fit. The same cue and salt give the same line.
    pub salt: u64,
}

/// Something that can word a cue.
pub trait Voice {
    /// One line, at most 72 characters, printable ASCII only.
    fn say(&mut self, cue: &Cue) -> String;
}

/// The built-in voice: rules and small tables.
pub struct RuleVoice;
impl Voice for RuleVoice { .. }
```

**What the lines must do.** A player who only reads them should be able to tell the town's mood. So the choice depends, in this order, on the occasion, the speaker's strongest part of tension and how strong it is (low, middle, high), then temperament (a warm person is kinder to a stranger, a sociable one says more), then activity and hour for colour. When the town's mood is tense, calm people remark on it ("Everyone's on edge today."). Lines may use the town's name, the speaker's trade, the hour of day and the other person's first name, and nothing else as fact.

- `Addressed` to a stranger: welcoming when calm and warm, curt when irritable, guarded or questioning when suspicious, hurried when anxious.
- `Passing`: mutters about work, weather-free small talk, worries.
- `Chat` and `Quarrel`: one line from the speaker to `other`.
- `Startled`: a short exclamation.

**Size.** Build lines from fragments so that a small table gives many results: aim for at least 300 distinct lines from under 6 KB of text in total. No line may be a quotation from anywhere.

**Tests.** Every line for a grid of cues (each occasion × each dominant part × three strengths × several temperaments and salts) is non-empty, at most 72 characters, and printable ASCII; the same cue gives the same line; different salts give at least four different lines for a typical cue; over the grid there are at least 300 distinct lines; lines for high irritability differ from lines for low tension on the same occasion; the text in the tables totals under 6,000 bytes (sum the lengths of the table strings in a test).

## Packet D: `present` (extension)

Add three modules to the existing crate `crates/present`. Do not change `canvas.rs`, `font.rs` or the existing palette constants (you may add colours in unused indexes below 64 to every palette if a design needs them). `present` depends on `platform` only and must not depend on `world`, so the types below are its own. Read `crates/present/src/canvas.rs` and `palette.rs`, and `crates/app-game/src/draw.rs`, which has a first walker and five tiles to start from.

**`sprite`**

```rust
pub enum Facing { Down, Up, Left, Right }
pub enum Face { Content, Neutral, Worried, Angry, Wary }

/// How to draw one person.
pub struct Figure {
    pub skin: u8,        // 0..4, offset into palette::SKIN
    pub hair: u8,        // 0..8, offset into palette::HAIR
    pub hair_style: u8,  // 0 short, 1 long, 2 bald on top, 3 covered (a cap or scarf in the cloth colour)
    pub cloth: u8,       // 0..8, offset into palette::CLOTH and CLOTH_DARK
    pub build: u8,       // 0 slight, 1 medium, 2 broad
    pub facing: Facing,
    pub face: Face,
    /// Walk animation phase: 0 standing, otherwise alternate legs on odd and even.
    pub stride: u32,
}

/// Draws a person with the middle of their feet at (x, y). `unit` is the tile size divided by 16.
pub fn person(c: &mut Canvas, x: i32, y: i32, unit: i32, f: &Figure)
```

A person is rows of rectangles on a grid about 10 units wide and 22 tall: hair, a face of 6×6 units, a body with arms, legs. The face must read at `unit` 1 and be clearly different for the five expressions at `unit` 2: eyes (dots, wide, narrowed), brows (flat, raised, slanted) and a mouth (up, flat, down, open). Facing `Up` shows hair only; `Left` and `Right` show one eye. Values out of range wrap.

**`tiles`**

```rust
pub enum TileArt { Grass, Tuft, Dirt, Path, Water, Tree, Rock, Field, Fence, Wall, Roof, Door, Well, Stall, Bridge }

/// Draws one tile with its top-left corner at (x, y). `variant` differs from tile to tile
/// (the caller passes a hash of the position) and `age` counts frames, for water.
pub fn tile(c: &mut Canvas, x: i32, y: i32, size: i32, art: TileArt, variant: u32, age: u64)
```

Everything is drawn in units of `size / 16` so it works for sizes 16, 24 and 32. Roof tiles tile seamlessly into a larger roof, with a pattern (rows of shingles) that makes the building read as a roof from above; a wall shows boards or stones and may have a window on some variants; a door is a wall with a door in it.

**`ui`**

```rust
/// A framed panel in paper colour with an ink border.
pub fn panel(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32)
/// Splits text into lines of at most `width` pixels at scale 1, breaking at spaces.
pub fn wrap(text: &str, width: i32) -> Vec<String>
/// A speech bubble whose tail points at (x, y), kept on screen. Wraps to at most 3 lines of about 160 pixels.
pub fn bubble(c: &mut Canvas, x: i32, y: i32, text: &str)
/// A dialogue box across the bottom of the screen with a name and wrapped text.
pub fn dialogue(c: &mut Canvas, name: &str, text: &str)
/// A small labelled bar from 0 to 65535, for the developer overlay.
pub fn meter(c: &mut Canvas, x: i32, y: i32, label: &str, value: u16)
```

**Tests.** Nothing panics for any tile art at sizes 16, 24 and 32 at any position including off screen; every tile art fills its whole square (no pixel of a sentinel colour left) and never draws outside it; the five faces give five different images at unit 2 and at unit 1; the four hair styles and three builds differ; `wrap` never returns a line wider than asked unless a single word is wider, and loses no words; a bubble near each screen corner stays on screen. Also add an example `examples/sheet.rs` that writes `sheet.bmp` (an 8-bit BMP with the first palette; write the file format yourself) showing every tile at size 32, people of several looks with all five faces and four facings at unit 2, a bubble and the dialogue box. Run it, convert the image to PNG with Python's PIL if available, look at it, fix what does not read, and delete the image files afterwards.
