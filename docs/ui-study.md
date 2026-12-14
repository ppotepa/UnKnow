# Study: an interface layer for the game

A study with small prototypes, written 2026-12-14. Nothing in the game was changed. The owner
decides; this document recommends.

Every fact carries a mark:

- **[measured]**: I ran it on the owner's machine and give the number.
- **[docs]**: read in the crate's own documentation (docs.rs or its README).
- **[source]**: read in the crate's source as downloaded by cargo.
- **[crates.io]**: taken from the crates.io API on 2026-12-14.
- **[recalled]**: from memory, not checked here.
- **(opinion)**: my judgement.

Machine and toolchain for every measurement: Windows 10 IoT Enterprise LTSC 2021 (10.0.19044),
`rustc 1.99.0 (b940084d7 2026-09-28)`, stable, `x86_64-pc-windows-msvc`, the workspace's release
profile (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`).

## 1. What I read first, and what I found

- **Decision 24** says nothing is taken from outside: pixels, font, tiles, sound and words are the
  project's own, "no outside assets, libraries or services". **Section 14.1 principle 5** and
  **AGENTS.md rule 3** allow an exception with a written reason and a measured size.
- **Decision 28** says everything runs on an ordinary processor, with no graphics processor.
- **Decision 34** sets the cost and size budgets aside for now; every build still reports its size.
- **Is an interface layer a core crate?** The foundation never lists the core crates by name.
  What it does say: the functional core is the simulation and everything that touches the
  machine is an adapter (14.1); `present` holds "interface state, drawing into a Canvas" (14.2);
  `app-headless` "runs a world without a window" and depends on "core crates" only, so a crate it
  does not need is not core by that reading. Core crates in the code declare themselves in their
  first doc comment (`chronicle`, `lingua`, `town`); `present` does not. The architecture test of
  14.4, which would settle it, I did not find in `crates/` [searched: no test names the forbidden
  imports]. **My reading: an interface layer is presentation, not a core crate, so the rule "no
  floating point" does not bind it by the letter.** But two things still demand determinism of it:
  every screen is tested by `--keys` and `--shot`, and `present` already pins the hash of a
  drawing in a test. So the interface must give the same picture on every run, and floating
  point may never reach the simulation (it would not, as long as the interface hands back only
  integers: an index chosen, a key, a window id).
- **Section 13.1** has rows 33 to 37 of the decision table pasted into the table of tile sizes
  (seen 2026-12-14, probably from a concurrent edit). I did not touch it; the owner should know.
- The game as built for this study (`app-game`, stable, release profile) is **761,856 bytes**
  [measured]: above the 500 KB target before any interface library.

## 2. The problems, seen in the game today

The "before" pictures were taken from the game with seed 1 at 12:00 on day 61, with
`--shot` and these keys: the book `--keys "Tab"` (and `Tab,Right` ... for the other tabs), the
shop `--at store --keys "Z,Down,Z"`, the notice board `--at board --keys "Z,Z"`. They are in
[ui-study/before](ui-study/before).

| Before | What it shows |
|---|---|
| ![](ui-study/before/book.png) | The book covers the whole world. Text at scale 2 is coarse. The list has two rows and a large empty box. |
| ![](ui-study/before/book-journal.png) | One line on an empty page: no hierarchy, nothing to look at. |
| ![](ui-study/before/shop.png) | The shop is a full-screen talk screen; four of eight wares show, with no sign that the list scrolls except "1/8". |
| ![](ui-study/before/board.png) | The board is full screen; tabs are boxes with a one-pixel border, the selected row is a red band. |
| ![](ui-study/before/street-label.png) | The corner label breaks "a middle-aged grey-haired stranger in yellow" every twelve letters. |

The seven problems of the task are all visible: no layer (`present::ui` has `panel`, `bubble`,
`dialogue`, `meter`, and every screen places its own pixels); no windows; hit rectangles kept
apart from drawing (`book::tabs` and `tab_at` repeat the numbers of `book::book`, and
`pointer.rs` is 439 lines of such mapping [measured: line count]); one look; one fixed-width
font; empty areas; and fixed coordinates that a 16:9 frame would break.

## 3. The candidates

First reading, from crates.io on 2026-12-14 [crates.io] and their documentation [docs]:

| Candidate | Version, last release | Licence | Kind | First reading |
|---|---|---|---|---|
| egui + egui_software_backend | egui 0.38.0 (2026-12-01); backend 0.0.3 (2026-03-29), which requires egui 0.34 | MIT OR Apache-2.0; default fonts add OFL-1.1 and the Ubuntu font licence | immediate-mode GUI, CPU rasteriser into `[u8; 4]` [docs] | **finalist (route A)** |
| Slint, software renderer | 1.19.1 (2026-11-24) | GPL-3.0, or the Royalty-free 2.0 licence, which requires an "About Slint" widget or a badge on a public web page and forbids exposing Slint's API [docs: slint.dev/legal/royalty-free] | declarative UI language compiled at build time; renders to `Rgb565Pixel`, `PremultipliedRgbaColor` [docs] | measured for size only; licence condition and its own language make it a poor fit (opinion) |
| iced, tiny-skia backend | iced 0.14.0 (2025-12-07); iced_tiny_skia 0.14.1 | MIT | Elm-style GUI; headless use through `iced_test` (`Simulator`, `screenshot`) [docs] | not built (see "Not checked") |
| embedded-graphics | 0.8.2 (2026-02-15) | MIT OR Apache-2.0 | integer 2D primitives and monospaced bitmap fonts over a `DrawTarget` with any colour type [docs, measured] | measured; a drawing library, not an interface layer |
| taffy | 0.16.1 (2026-11-30) | MIT | flexbox and grid layout only, f32 [source] | **finalist as part of route B** |
| tiny-skia | 0.12.0 (2026-02-02) | BSD-3-Clause | anti-aliased 2D into RGBA, f32 [source] | **finalist as part of route B** |
| fontdue | 0.9.5 (2026-10-19) | MIT OR Apache-2.0 OR Zlib | TrueType rasteriser [docs] | measured; needs an outside font file, which decision 24 forbids |
| cosmic-text | 0.19.0 (2026-04-22) | MIT OR Apache-2.0 | shaping, layout, rasterising with fonts from a font database [docs] | measured; same font problem, much larger |
| microui (Rust ports) | `microui` 0.2.5 (2023-12-22, 23 downloads in 90 days); `microui-redux` 0.8.0 (2026-09-03, 26 recent) | BSD-3-Clause; redux: BSD-3 AND MIT AND OFL-1.1 AND Apache-2.0 AND CC0 | tiny immediate-mode GUI | not built; very little use (opinion: a port of a 1,100-line C library is easier to rewrite than to adopt) |
| kolibri-embedded-gui (found) | 0.1.0 (2025-02-25) | MIT OR Apache-2.0 | immediate-mode GUI over embedded-graphics | not built; one release, no windows [docs: README not read in full] |
| morphorm (found) | 0.10.0 (2026-12-01) | MIT | layout only, as used by one GUI | not built |
| buoyant (found) | 0.7.1 (2026-10-10) | MIT OR Apache-2.0 | declarative layout over embedded-graphics | not built |

Finalists, as the task asks for at most three, one of them route C:

- **A**: egui drawn by `egui_software_backend` into RGBA over the world, then fitted to the
  palette (nearest colour).
- **B**: our own widgets, laid out by taffy, shapes by tiny-skia (anti-aliased RGBA), fitted to the
  palette, then text and portraits drawn as indexes. Text uses our own font, because fontdue or
  cosmic-text would need a TrueType file from outside.
- **C**: `pane`, our own crate on `present::Canvas`, no external crates.

## 4. Measurements

### 4.1 Size

Each probe is a small release program in [spikes/ui-size](../spikes/ui-size) that builds a window,
a list or a line of text with the candidate and writes the frame to a file named on the command
line. `base` is the same program without any library. All built alone:
`cargo build --release --bin <name> --features <name>`. [measured]

| Program | Bytes | Added over base | Crates outside the project | Licences in the graph |
|---|---:|---:|---:|---|
| base | 119,296 | 0 | 0 | |
| **C: pane** (window, tabs, list, tooltip) | 135,680 | **+16,384** | **0** | the project's own |
| embedded-graphics (rounded box and 6x10 text) | 122,880 | +3,584 | 7 | MIT, Apache-2.0, Unlicense |
| taffy (a window of 6 boxes) | 189,440 | +70,144 | 3 | MIT, Zlib, Apache-2.0 |
| fontdue (one line; font read from a file at run time) | 209,920 | +90,624 | 8 | MIT, Apache-2.0, Zlib |
| tiny-skia (rounded box, gradient) | 380,928 | +261,632 | 8 | BSD-3, BSD-2, MIT, Apache-2.0, Zlib |
| **B: taffy + tiny-skia** (sum of the two rows above; not built as one probe) | | **about +331,800** | 11 | as above |
| cosmic-text (one wrapped paragraph; font read from a file) | 1,538,048 | +1,418,752 | 38 | MIT, Apache-2.0, Zlib, GPL-2.0 or Apache-2.0 (one crate) |
| **A: egui + software backend, without fonts** | 3,360,768 | **+3,241,472** | 46 | MIT, Apache-2.0, Zlib, BSD-2 |
| **A: egui + software backend, default fonts** | 4,776,448 | **+4,657,152** | 47 | adds OFL-1.1 and the Ubuntu font licence |
| Slint, software renderer, one component | 5,258,752 | +5,139,456 | 156 | GPL-3.0 or Slint's own licences; Unicode-3.0 |

The whole prototypes, each with a 307 KB world picture embedded: `ui-pane` 479,232 bytes,
`ui-blocks` 804,864, `ui-egui` 5,145,600 [measured]. egui's default fonts are four TrueType files
of 1,380 KB in all (Ubuntu-Light, Hack, Noto Emoji, an icon font) [measured: file sizes].
egui without fonts cannot draw text; it needs a TrueType font from somewhere [docs, recalled].

### 4.2 The other questions

| Question | A: egui | B: taffy + tiny-skia | C: pane |
|---|---|---|---|
| Draws into an indexed 640x480 frame | by conversion: RGBA, then nearest of 64 colours [measured] | by conversion for shapes; text and portraits straight as indexes [measured] | directly, through `present::Canvas` or a buffer of any size [measured] |
| What the palette does | the book: 1,025 distinct RGB colours before, 23 in a text crop after; anti-aliased text keeps its shape but its grey edges snap to the nearest of SHADE, ROCK, WALL; the window shadow becomes a band of one colour [measured, see 5.2] | 61 colours in a crop before, 15 after; the title gradient becomes four bands; a 28 % alpha shadow becomes one darker colour; a 70 % hover becomes a different hue (an orange from the palette) [measured] | nothing to convert: colours are palette roles chosen by the theme [measured] |
| Graphics processor | no [docs, measured] | no [measured] | no |
| System font | no, but a TrueType font is required; default fonts are outside assets [docs, measured] | no (our font); with fontdue or cosmic-text a font file would be required [measured] | no: the project's 8x8 font, spaced by each glyph's ink [measured] |
| Threads | none started in the library code [source: the one `thread::spawn` in epaint is in a test]; the backend has an optional `rayon` feature, off [source] | none [source] | none |
| Wall clock | none: time is passed in by the caller as `RawInput::time` [docs]; the backend reads `Instant` only with its `raster_stats` feature [source] | none outside a debug helper of taffy [source] | none: animation would count frames |
| Floating point | everywhere in layout and drawing (f32, 601 mentions in egui's source, 399 in epaint) [source]; the interface hands back booleans and indexes, so it need not touch simulation state | taffy and tiny-skia are f32 throughout [source]; positions are rounded to whole pixels before use | none [measured: no `f32` or `f64` in `pane`] |
| Same picture on every run | yes, two runs of each screen gave identical files [measured]; but the backend chooses an SSE4.1 path at run time [source], so another processor might give other pixels (not checked) | yes, identical [measured] | yes, identical, 11 pictures [measured] |
| Windows that move and stack, focus | yes [docs]; shown: two windows stacked | not provided; built by us | yes: `Desk` stacks, raises on click, moves by the title bar, gives keys to the top window [measured: board-drag picture] |
| Tabs, lists, scrolling, tooltips, wrapped text | yes, all [docs, measured] | built by us; scrolling list and tooltip shown | yes, all shown |
| Keyboard and mouse together | yes; arrow keys move egui's own focus, not the game's; keys were mapped in the app [measured] | ours | yes: one `Input` with `Pointer` (from `platform::Mouse`) and `Nav` keys |
| Look generated from a seed and the palette | colours, corner radii, strokes and shadows are data (`Visuals`) and can be filled from the palette [measured]; frames are always rounded rectangles; pixel-art frames, dithered shadows or our own icons would need custom painting | anything tiny-skia can draw, but every soft edge is lost or recoloured by the palette | roles chosen by lightness of the current palette, frame style, corners, shadow depth, title fill and icons from the seed [measured: four palettes, three seeds] |
| One layout for another frame size | yes [docs] | yes, flexbox [measured: 960x540] | yes: rectangles are cut from the frame's size [measured: 960x540 and 640x360] |
| Driven by `--keys`, captured by `--shot` | yes, by feeding `RawInput` events [measured]; a tooltip needs 40 idle frames of simulated time to appear | yes [measured] | yes [measured] |

## 5. Before and after

All three prototypes draw the same three screens over the same captured street (seed 1, 12:00),
with the same text copied from the "before" pictures and the game's own sprite code for faces.
Each shows a window over the live world, a scrolling list (the shop's eight wares) and a hover
state (a row under the pointer; in the book a tooltip). In each grid: top left the game now, top
right C, bottom left A, bottom right B.

### 5.1 Side by side

![The book](ui-study/compare-book.png)

![The shop](ui-study/compare-shop.png)

![The notice board](ui-study/compare-board.png)

The pictures one by one: [after-pane](ui-study/after-pane), [after-egui](ui-study/after-egui)
(each with its RGBA original as `*-rgba.png`), [after-blocks](ui-study/after-blocks).

### 5.2 What the palette does to anti-aliased output

Top: the RGBA picture as the library drew it. Bottom: after fitting to the 64 colours. Four
times enlarged.

egui: ![](ui-study/palette-fit-egui.png)

taffy + tiny-skia: ![](ui-study/palette-fit-blocks.png)

What I see (observation): egui's text survives the palette well, because the paper and ink
greys happen to have neighbours in the palette; the soft shadow under the tooltip turns into a
hard band, and the hover of a row becomes a flat block. In B the gradient bands, and the
translucent hover lands on another hue. Both pictures look like a desktop program painted over
a pixel-art game: smooth type of another height beside the game's own 8x8 text in the status
strip (opinion).

### 5.3 Route C only: what a generated look and a changed frame give

| | |
|---|---|
| ![](ui-study/after-pane/book-seed5-dusk.png) seed 5, dusk palette | ![](ui-study/after-pane/shop-seed3-night.png) seed 3, night palette: the theme chose another frame colour by contrast |
| ![](ui-study/after-pane/board-seed9-mono.png) seed 9, monochrome palette | ![](ui-study/after-pane/board-drag.png) the note window dragged by its title bar, over the board |
| ![](ui-study/after-pane/book-960x540.png) the same code at 960x540 | ![](ui-study/after-pane/shop-640x360.png) at 640x360: the list shrinks and scrolls |
| ![](ui-study/after-pane/book-people.png) the People tab | ![](ui-study/after-pane/book-journal.png) an empty section with a large generated mark |

Note on the 16:9 pictures: the world behind is the captured 640x480 street repeated; the game
itself cannot yet draw a wider world. That is the point of the picture: the windows needed no
change.

## 6. What each route costs in work

Estimates, not measurements (opinion), in lines of Rust and in packets as AGENTS.md describes
them.

- **C (pane).** The prototype library is 803 lines with its tests [measured]. A production crate
  needs, beyond it: a text field for typed lines, a button, a choice list for the composer, a
  scroll position kept per window, open and close transitions counted in frames, a contract test
  suite for `Surface`, and a pinned hash per widget. About 1,500 lines in all. Moving the screens
  (book 314 lines, shop 224, notices 206, the talk screen and composer in `view.rs`, and the
  hit-testing half of `pointer.rs`) is about one packet per screen, and should remove more lines
  than it adds, because hit rectangles disappear. Five to seven packets in all.
- **A (egui).** The prototype is 240 lines [measured]. The screens would be shorter than today.
  The work moves elsewhere: a font (either egui's default fonts, which decision 24 forbids, or a
  TrueType file generated from our 8x8 font, which is a project of its own); a palette fitting
  pass every frame; holding egui at 0.34 because the backend requires it while egui is at 0.38;
  and an exception to decision 24 for 46 crates and 3.2 to 4.7 MB. Mapping the game's keys to
  egui's focus model is extra work too. About as many packets as C, plus the font.
- **B (taffy + tiny-skia).** The prototype is 440 lines and still lacks windows that move, focus
  and every widget [measured]. It is route C's work plus two libraries, a palette fitting pass,
  and an exception to decision 24 for 11 crates and about 330 KB. Layout by flexbox is the only
  thing it gives that C does not, and C's cut rectangles were enough for all three screens.

## 7. Recommendation

**Route C: build the interface in-house as a crate `pane` on `present::Canvas`, with no external
crates.**

The reasons, measured first:

1. **It adds 16 KB and no outside crate**; A adds 3.2 to 4.7 MB and 46 crates, B about 330 KB and
   11 crates. The game is already at 762 KB.
2. **It works in palette indexes**, so nothing is converted, nothing is lost, and a palette switch
   recolours the interface for free, as section 13.2 intends. A and B draw in RGBA and lose their
   soft edges and translucency to the palette.
3. **It keeps the project's own font**, made proportional by measuring each glyph's ink, which
   fixes the twelve-letter breaks without a TrueType file from outside. A needs one; B would
   need one for anything better than our font.
4. **Integers only, no clock, no threads**, and the same picture on every run, measured on 11
   pictures; A's backend picks an instruction set at run time.
5. **The look is generated**: palette roles chosen by lightness, frame, corners, shadow, title and
   icons from the seed, and the same layout at 640x480, 960x540 and 640x360 [measured].

And in my opinion: the egui pictures are the most polished as desktop software, but they do not
look like this game; route C's pictures look like the game with windows, and that is what the
genre's conventions ask for. Route C is also the one that solves problem 3 at its root, because
`Ui::list` and `Ui::tabs` draw and answer the pointer in one call.

What C does not give that A gives: years of work on text editing, accessibility, and a long tail
of widgets. The game needs a small, closed set of screens, so I do not count that against C.

## 8. Proposed decision for section 19 (for the owner; not entered)

> | 38 | The interface is built in-house: a crate `pane` over `present`'s canvas draws windows that stack, take focus and move, tabs, scrolling lists, wrapped text in the project's own font spaced by its glyphs, and tooltips, in palette indexes, with integers only. Its look (frames, corners, dithered shadows, icons, which palette roles it uses) is generated from a seed and the current palette, and its layout is cut from the frame's size, so a 16:9 frame needs no new coordinates. No interface library, font rasteriser or layout engine is taken from outside; egui, Slint, taffy, tiny-skia and fontdue were measured and set aside ([ui study](ui-study.md)). (2026-12-14) |

(Use the next free number if 38 is taken by then.)

## 9. Proposed public interface: crate `pane`

The prototype in [spikes/ui-pane/src/lib.rs](../spikes/ui-pane/src/lib.rs) has most of it. Place in
the graph: `pane` depends on `platform` and `present` only; `app-game` depends on `pane`;
nothing core depends on it. `#![forbid(unsafe_code)]`, no floats, no clock.

```rust
// Geometry and layout
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl Rect {
    pub fn contains(&self, x: i32, y: i32) -> bool;
    pub fn inset(self, d: i32) -> Rect;
    pub fn take_top(&mut self, h: i32) -> Rect;    // and take_bottom, take_left, take_right
    pub fn intersect(self, o: Rect) -> Rect;
    pub fn centred(self, w: i32, h: i32, margin: i32) -> Rect;
}
pub enum Anchor { Centre, Top, Bottom, Left, Right, Point(i32, i32) }
pub fn place(frame: Rect, want_w: i32, want_h: i32, anchor: Anchor, margin: i32) -> Rect;

// Where it draws
pub trait Surface {
    fn size(&self) -> (i32, i32);
    fn fill(&mut self, r: Rect, color: u8);          // r already clipped
}
impl Surface for present::Canvas<'_> { /* ... */ }
pub struct Buffer { pub w: i32, pub h: i32, pub px: Vec<u8> }   // any frame size
pub struct Painter<'a> { /* surface + clip */ }
impl Painter<'_> {
    pub fn set_clip(&mut self, r: Rect) -> Rect;
    pub fn fill(&mut self, r: Rect, c: u8);
    pub fn outline(&mut self, r: Rect, c: u8);
    pub fn dither(&mut self, r: Rect, c: u8);        // half-tone without alpha
    pub fn blit(&mut self, x: i32, y: i32, w: i32, px: &[u8], clear: u8);
    pub fn bits(&mut self, x: i32, y: i32, rows: &[u8], scale: i32, c: u8);
}

// Text
pub struct Font { pub line: i32, /* per-glyph offsets and widths */ }
impl Font {
    pub fn proportional() -> Font;                   // from present::font::GLYPHS
    pub fn fixed() -> Font;
    pub fn measure(&self, s: &str, scale: i32) -> i32;
    pub fn wrap(&self, s: &str, width: i32, scale: i32) -> Vec<String>;
    pub fn draw(&self, p: &mut Painter, x: i32, y: i32, s: &str, c: u8, scale: i32, bold: bool) -> i32;
}

// Look
pub enum Border { Single, Double, Bevel }
pub struct Theme { pub paper: u8, pub paper_dark: u8, pub ink: u8, pub faint: u8,
                   pub accent: u8, pub on_accent: u8, pub frame: u8, pub frame_light: u8,
                   pub shadow: u8, pub border: Border, pub corner: i32, pub drop: i32,
                   pub title_fill: u8, pub seed: u64 }
impl Theme { pub fn generate(seed: u64, palette: &[platform::Rgb; 64]) -> Theme; }
pub fn icon(seed: u64, word: &str) -> [u8; 8];

// Input, as plain data per frame
pub struct Pointer { pub x: i32, pub y: i32, pub down: bool, pub pressed: bool,
                     pub released: bool, pub wheel: i32 }
impl From<platform::Mouse> for Pointer;
pub enum Nav { Left, Right, Up, Down, Confirm, Cancel }
pub struct Input { pub pointer: Pointer, pub nav: Vec<Nav> }

// Windows
pub type WindowId = u32;
pub struct Desk { /* windows bottom first, drag state, pointer owner */ }
impl Desk {
    pub fn open(&mut self, id: WindowId, rect: Rect);
    pub fn close(&mut self, id: WindowId);
    pub fn raise(&mut self, id: WindowId);
    pub fn focused(&self) -> Option<WindowId>;
    pub fn order(&self) -> Vec<WindowId>;           // draw order
    pub fn begin(&mut self, input: &Input, frame: Rect);   // owner of the pointer, raise, drag
    pub fn ui<'d, 'p>(&self, id: WindowId, p: &'d mut Painter<'p>, theme: &'d Theme,
                      font: &'d Font, input: &'d Input, title: &str) -> (Ui<'d, 'p>, bool /* close */);
}

// Widgets: each call draws and answers the pointer from the same rectangle
pub struct ListState { pub cursor: usize, pub scroll: i32 }
pub struct RowLook { pub selected: bool, pub hovered: bool, pub ink: u8, pub faint: u8 }
pub struct Ui<'d, 'p> { pub area: Rect, /* painter, theme, font, pointer, keys if focused */ }
impl Ui<'_, '_> {
    pub fn hovered(&self, r: Rect) -> bool;
    pub fn clicked(&self, r: Rect) -> bool;
    pub fn label(&mut self, x: i32, y: i32, s: &str, c: u8) -> i32;
    pub fn text(&mut self, r: Rect, s: &str, c: u8) -> i32;          // wrapped, returns height
    pub fn well(&mut self, r: Rect);
    pub fn button(&mut self, r: Rect, label: &str) -> bool;          // to add
    pub fn tabs(&mut self, r: Rect, labels: &[&str], sel: &mut usize) -> bool;
    pub fn list(&mut self, r: Rect, st: &mut ListState, heights: &[i32],
                draw: &mut dyn FnMut(&mut Ui, usize, Rect, RowLook)) -> Option<usize>;
    pub fn meter(&mut self, r: Rect, label: &str, value: u8, c: u8);
    pub fn image(&mut self, r: Rect, w: i32, px: &[u8]);             // a portrait cell, to add
    pub fn field(&mut self, r: Rect, text: &mut String, chars: &[char]) -> bool; // to add
    pub fn tooltip(&mut self, s: &str);
}
pub fn draw_tips(p: &mut Painter, t: &Theme, f: &Font, tips: &[(i32, i32, String)]);
pub fn dim(p: &mut Painter, t: &Theme);             // modal shade by checkerboard

// What a game screen implements, so that app-game only routes input and calls draw
pub trait Screen<G> {
    fn id(&self) -> WindowId;
    fn title(&self, game: &G) -> String;
    fn place(&self, frame: Rect) -> Rect;            // from the frame's size, not constants
    fn ui(&mut self, ui: &mut Ui, game: &G) -> Vec<Action>;   // what the player chose
}
pub enum Action { Close, Choose(usize), Tab(usize), Use(usize) }
```

The game's screens would each become one `Screen`: the book, the shop, the board, the talk
screen with its composer, the inventory. `pointer.rs` keeps only the world clicks (people,
stalls, tiles); every click inside a window goes through `Desk`.

## 10. How to make the pictures again

The prototypes are outside the workspace, each with an empty `[workspace]`, as
`spikes/size-probe` is:

```
spikes/ui-common/     common.rs (world, palette, BMP, scripted input, text copied from the game),
                      world.bmp (the captured street), pictures.py (runs everything, makes the PNGs)
spikes/ui-pane/       route C: src/lib.rs is the crate, src/main.rs draws the three screens
spikes/ui-egui/       route A
spikes/ui-blocks/     route B
spikes/ui-size/       the size probes of section 4.1
```

```
set CARGO_TARGET_DIR=<a folder of your own>
cargo build --release --manifest-path spikes/ui-pane/Cargo.toml     (and ui-egui, ui-blocks)
ui-pane --screen book|shop|board --keys "Down:5,Move:300:300" --shot out.bmp [--size 960x540] [--palette N] [--seed N]
python -I spikes/ui-common/pictures.py <ui-pane.exe> <ui-egui.exe> <ui-blocks.exe> <work folder> docs/ui-study
cargo build --release --manifest-path spikes/ui-size/Cargo.toml --bin egui --features egui
```

`--keys` takes `Left`, `Right`, `Up`, `Down` (with `:n` to repeat), `Z`, `X`, `Move:x:y`,
`Click:x:y`, `Press:x:y`, `Release:x:y` and `Wheel:n`; each is one frame, and one idle frame
follows (40 for egui, so that its tooltip delay passes). Each prototype prints the hash of its
frame. `cargo test --release` in `spikes/ui-pane` runs 3 tests, which pass [measured].

## 11. Not checked

- **iced** was not built or measured; its headless path (`iced_test`) was read about only.
- **microui ports, kolibri-embedded-gui, morphorm, buoyant** were not built or measured.
- **Slint** was built and run as a size probe only; I did not look at its output, and did not
  check whether it drew any text without a font feature. No Slint prototype of the screens.
- **cosmic-text and fontdue** were measured for size with the font read from a file at run time;
  I did not run them with a font, and the size of a font that would be shipped is not included.
- **Route B as one program** was not measured; its size is the sum of two separate probes.
- **Determinism across machines**: every "same picture" result is two runs on one machine.
  Whether egui_software_backend's SSE4.1 path and its fallback give the same pixels was not
  checked; nor was any route run on another processor or operating system.
- **Speed**: no frame times were measured for any route.
- **The real game**: no prototype was connected to `app-game`; the screens draw copied text over
  a captured picture of the street, not the live game state. The 16:9 pictures repeat that
  picture.
- **Windows (the platform adapter)**: nothing was shown in a window; everything went through
  files.
- **Licences** were read from crates.io metadata, not from each crate's licence files; the Slint
  licence was read on its web page, not in its source.
- **egui's arrow-key focus** was not used; the prototype mapped keys itself.
- **Route C's text field, button, transitions and modal dimming** exist only as named functions
  (`dim`) or as "to add" in section 9; no picture shows them.
- **The 8x8 font made proportional** was judged by eye; no reader was asked.
- **The meter values** in the book (anxiety 10, irritability 8, suspicion 10, health 80) were read
  by eye from the before picture's bars, not from the game state.
- **The architecture test** of foundation 14.4 was searched for and not found; I did not look
  outside `crates/`.
