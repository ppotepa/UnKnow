# Art study: which native size, and one generator for everything drawn

This is Packet E0, brought up to date by 5G5 and 5G6. The new crate `crates/art` draws a small
scene and a sheet of people at four native tile sizes (16, 24, 32 and 48 pixels) so that the
owner can choose by looking. Since 5G4b the game draws its people (figure, card and chat
portraits) with the crate's layered figure; the scene, the buildings and the other kinds are not
drawn by the game with `art` yet. The figure and the portrait have a fifth size, 64 (5G5); the
other categories have 16 and 32. The size chosen for the game is in "Chosen size" below.

## The pictures

Each `scene-N.png` is a 1920x1080 screen showing the game's 640x480 frame at scale 2, as the game
would look full screen on a 1920x1080 monitor (black bars at the sides and top). N is the native
tile size. The scene holds ground with grass and flowers, a road, water, a fenced field, a house
(roof, door, windows), a tree, a bush, a barrel, a campfire, two people (one with an axe, a hat and
a leather jerkin), a boar, and the axe-carrier's portrait in the interface strip. The strip also
shows how the game's 8x8 text sits.

Each `people-N.png` shows twelve people made from seeds, each figure beside its portrait, then one
person walking and facing four ways, then three beasts. The sheets are shown at scale 2 as well.

To make them again: `cargo run -p art --example study <folder>` writes BMP frames, then
`python docs/art-study/make_png.py <folder> docs/art-study` turns them into the PNG files here.
(`examples/closeup.rs` draws one person large, `examples/measure.rs` prints the measurements below.)

## What each size gives and asks

Measured (frame 640x480, scale 2, the figure is one tile wide and one and a half tiles tall, the
portrait is two tiles square):

| native tile | tile on screen | tiles in the full frame | figure (px) | portrait (px) | head, figure / portrait (px wide) | person pixels drawn |
|---|---|---|---|---|---|---|
| 16 | 32 | 40 x 30 | 16 x 24 | 32 x 32 | 6 / 16 | 241 |
| 24 | 48 | 26 x 20 | 24 x 36 | 48 x 48 | 9 / 24 | 466 |
| 32 | 64 | 20 x 15 | 32 x 48 | 64 x 64 | 11 / 32 | 774 |
| 48 | 96 | 13 x 10 | 48 x 72 | 96 x 96 | 13 / 48 | 1681 |

(In the study scene the bottom strip takes 52 to 108 pixels of the frame, so fewer rows show.)

What I saw in the pictures (observation):

- **16:** grass, water, a road and a roof read well, because they are textures. A house is a red
  block with a door of 3 pixels. Trees and bushes are clear shapes. People are a hat, a body of one
  colour and legs; the face is two dark dots. An axe or a bow shows as a few pixels and a helmet
  as a grey cap, so equipment is readable, but a face is not. The portrait at 32 pixels has a
  head 16 pixels wide: eyes of one white and one dark pixel, a mouth, hair and hat.
- **24:** the first size where a window has a cross, a door a frame and a
  centre plank, trees have bright tops, and a field shows sprouts with a second leaf. Figures
  gain a belt, a collar and hands. Portraits show a nose and brows.
- **32:** bricks differ in tone, roofs have shutters beside windows, rounded shingle joints, the field rows have leafy plants,
  fences have caps, the boar has bristles, tusks and an eye. Figures show a face (eyes, nose,
  mouth), a beard or fringe, buttons, a lacing on a jerkin, a mail pattern. Portraits have an iris
  with a glint, lips and, for the old, wrinkles.
- **48:** the same rules plus the last tier: moss and nails on wood, fruit on trees, berries on
  bushes, window boxes, specks in stone, a flower with a ring of petals, bark lines. Portraits
  have eyes five pixels wide, a defined nose and a two-row mouth. Figures are 72 pixels tall, so a
  hand holds an axe whose edge and binding can be seen.

Measured, and surprising: of 300 people made from seeds, the number of different silhouettes
is 205 at 16, 216 at 24 and 221 at 32 and 48; the number of different figures is 299 or 300 at
every size. So most of the telling apart at a glance comes from colours, hat, hair, build and
what is held; size adds the faces and the small equipment. Portraits are what tell people apart
at 24 and up. In this study every portrait is twice the tile; a portrait at 16 would be 32 pixels.

What each size asks, measured and estimated:

- **Drawing code:** the whole generator is 2,553 lines of Rust with tests and the scene; the
  drawing of kinds is about 2,100 lines: people 1,086, buildings 199, ground 184, plants 155,
  beasts 131, things 75, effects 51, shared drawing tools 273. The same code draws every size;
  what differs is the detail rules: the code has 20 rules that start at tier 1 (24 pixels), 28 that
  start at tier 2 (32 pixels), 18 that start at tier 3 (48 pixels), and 44 that read the pixel size
  of a head or torso. A native size larger than 48 would need new rules (opinion: 64 would
  need about as many again to avoid a blown-up look); 16 needs only the base rules.
- **Time to draw:** a figure at 48 is 3,456 pixels of cell against 384 at 16, nine times more
  to fill, but still tiny next to the 307,200 pixels of a frame (not measured in time).
- **Text and interface:** the font is 8x8 pixels and is not scaled. A letter is half a tile at 16,
  a third at 24, a quarter at 32 and a sixth at 48. At 16 the text looks big next to the world
  (one line of 80 letters is as wide as 40 tiles); at 48 the text is small and 13
  columns of tiles are visible, but the interface strip can hold a 96-pixel portrait with several
  lines of text beside it. At 32 a 64-pixel portrait and 4 lines of text fit in a strip of 76 pixels.
- **Whole-number scale:** all four sizes use the same frame and the same scale (2), so the
  screen-size of a tile is 32, 48, 64 and 96 pixels. With the frame fixed, a smaller native size
  shows more world and gives less detail per thing; a larger one shows less world and more detail.

## Which frame goes with which size

The frame is 640x480 (4:3). On a 1920x1080 screen it is shown at scale 2: 1280x960, 59 percent of
the screen, with bars on both sides (measured). A 16:9 frame fills the screen with no bars when its
size divides 1920x1080: 640x360 at scale 3, 960x540 at scale 2, 480x270 at scale 4, 384x216 at
scale 5. For example, native 32 in a 960x540 frame shows 30 x 16 tiles at 64 screen pixels each,
twice the area of world that native 32 shows in 640x480 (20 x 15), for no change in drawing. Native
16 in a 480x270 frame is 30 x 17 tiles at 64 screen pixels each, the same screen size of tile as
native 32 at scale 2 but with a quarter of the pixels to draw per tile.
A wider frame means changing `SCREEN_W` and `SCREEN_H` in `platform` and every place that
assumes 640x480 (interface layout, the town view, the trace); on a 4:3 monitor or a window it
would show bars the other way. (That is a decision for the owner; I did not touch it.)

## Level 64, timings and the chosen size (5G5)

The figure and the portrait have a 64 level: the same rules as 16, 24, 32 and 48 (tier 3 from 40
pixels on, the pixel measures scale with the size), with no layer over the eyes (the portrait's
eye test runs at 128, the portrait of the size 64). The shipped sizes keep their pixels: a golden
fingerprint of the figures and portraits of seeds 1 to 64 at 16, 24, 32 and 48 is a test
(`the_shipped_sizes_keep_their_pixels`), and it was written before the 64 level was added.

Times, release build, `cargo run --release -p art --example timing` (1000 draws of one figure and
one portrait after 50 warm-up draws, the mean in microseconds, median of three runs; this
Windows machine, not the game's; they compare the sizes with each other):

| native size | figure (us) | portrait, 2x size (us) |
|---|---|---|
| 16 | 21 | 41 |
| 24 | 43 | 85 |
| 32 | 75 | 142 |
| 48 | 154 | 295 |
| 64 | 257 | 513 |

The times grow with the pixels drawn: the figure takes about 12 times as long at 64 as at 16, where the
cell has 16 times the pixels. A
crowd of 30 figures drawn with no cache would cost about 2.3 ms at 32 and 7.7 ms at 64 in one frame;
the game draws each asset once through the cache, so this matters only for the first draw of a key.

The game's tile is 32 pixels at zoom 1 and the zoom steps are whole, 1x to 3x (4G1), so a tile is 32,
64 or 96 frame pixels. A native size shows at a whole scale only if the tile is a whole multiple of it:

| zoom | tile (frame px) | sizes with a whole scale |
|---|---|---|
| 1x | 32 | 32 (x1), 16 (x2) |
| 2x | 64 | 64 (x1), 32 (x2), 16 (x4) |
| 3x | 96 | 48 (x2), 32 (x3), 24 (x4), 16 (x6) |

So 32 serves all three steps, 16 serves all three but has no faces, 64 serves 2x exactly (and 1x only
if the game's base tile becomes 64, a decision for the owner, which would show a quarter of the
world at 1x), and 48 and 24 serve 3x only.

## Chosen size (5G5)

**Native 32 for the game, at every zoom step** (x1 at 1x, x2 at 2x, x3 at 3x). Of the sizes whole at
all three steps, 16 and 32 are the only ones, and 16 has no faces; 32 is the smallest size with a
face and a portrait that matches the figure (the reasons in the recommendation below). The 64 level
is kept in the figure and the portrait: at 2x it is exact (one native pixel per frame pixel), so it
is the candidate for a finer 2x later. Nothing in the game draws it yet, and changing the game's
base tile to 64 is a decision for the owner, not made here.

## Reference sheets (5G6)

`docs/art-study/sheets/<category>.png` and `<category>.txt` are the ten reference sheets of the
generator: the category packed into one picture by the studio, every kind at seeds 1 to 4 (the
characters at seeds 1 to 3 and scale 1, so the sheet stays under 2 MB; the others at scale 2) and
at each level of detail (16 and 32; 16, 32 and 64 for the characters). The index `.txt` names
each asset's rectangle. They are regenerated with

    cargo run -p art --example studio -- --atlas <category> --out docs/art-study/sheets --seeds 1..4 --lod all

(with `--scale 1 --seeds 1..3` for `characters`). The test `reference_sheets_match_the_generator`
in `crates/art/examples/studio.rs` fails when a stored sheet or index is not what the generator
draws now, or when a sheet is over 2 MB.

## Recommendation (opinion, adopted in 5G5)

Native tile **32 pixels**, in a 640x480 frame for now and a 16:9 frame (960x540 at scale 2) as a
later step.

- 32 is the first size at which the three things the owner asked for all show: people have faces
  that can be told apart, a portrait that matches the figure (64 pixels, same hair, hat, beard
  and equipment), and equipment that is more than a smudge (an axe has a poll, a blade and a
  bright edge; a helmet has a nasal bar and rivets from the portrait).
- 24 is cheaper, and its figures read well, but a face is 9 pixels wide, so people are told
  apart by clothes and hats only; portraits at 48 pixels are good but need the tiles around them to
  be 24, so the world looks plainer than the portrait.
- 48 gives the richest pictures, but 13 tiles across is a narrow view for a game about a town,
  and a character 72 pixels tall needs a lot of drawing rules to avoid a blown-up look.
- 16 looks like what the game has now, but a person has no face; it stays the right choice
  only if the aim is a wide view and portraits do all the work of showing who someone is.
- Because the generator is written in units (each shape is placed on a 64-unit grid and detail
  turns on by pixel measures), the choice is not final: changing the size later means changing
  one number and looking at the pictures again, not redrawing by hand.

## The generator, first form

`crates/art`, no external crates and no image files, floats nowhere:

- `ground` (grass, water, soil, field, road), `plants` (tree, bush, flower),
  `buildings` (wall, roof, door, window, fence), `people` (figure, portrait; layers body, garment,
  head, hair, face, beard, headwear, body wear, held item), `beasts` (boar, wolf, deer),
  `things` (barrel, crate, rock), `effects` (flame, smoke, sparkle).
- Every leaf takes a description, a seed and a native size and returns a `Cell` of palette
  indexes (255 is see-through). `art::draw(Leaf, seed, size)` reaches them all.
- A `Person` is one description: build, age band, skin, hair style and colour, beard, garment
  kind and colour, what is held, what is on the head (hat, helmet, hood), what is worn over the
  garment (jerkin, mail). The figure (four facings, walk of four frames) and the portrait are both
  drawn from it, sharing the head and garment code, so a helmet or an axe shows on both.
- Colour variants use the 64 indexes of `present::palette`; no index was added.

## Not done

- The game draws only its people with the generator (5G4b). The `world` has no `Appearance` type
  yet; `art::people::Person` is the description the game builds from the world's record.
- Not drawn: day and night variants beyond what the palette gives, shores and edges between
  kinds of ground, roofs that join at a ridge, walls that turn corners, animated water, a child's
  or a beast's portrait, beasts in four facings, speech and mood in faces (expression).
- Not drawn well: side views of faces under hats or hoods at 16 and 24, long robes in the walk,
  the deer's back legs.
- The sizes between (20, 28, 40) were not tried; the detail tiers change at 20, 28 and 40.
