//! Solids and their picture: the drawing of the world (decision 437, `docs/gameplay.md` section 10).
//!
//! A translation of the mock-up `spikes/world-2d5` (`kit.js`, `draw.js`, `paint.js`, `finish.js`, `palette.js`,
//! `styles.js`, `looks.js`), made to give the same picture. This crate depends on nothing. What a thing looks like is
//! in `scenery`; what the game shows is in `app-game`.
//!
//! Numbers: metres; x east, y up, z south. A number that the mock-up keeps in a 32-bit array (corners of a mesh,
//! places of corners on the picture, keys of a map, the colours before the finish) is kept in `f32` here and worked
//! out in `f64`, and every sum is made in the mock-up's order.

pub mod fill;
pub mod finish;
pub mod fixtures;
pub mod json;
pub mod kit;
pub mod layer;
pub mod lens;
pub mod light;
pub mod looks;
pub mod math;
pub mod mesh;
pub mod paint;
pub mod palette;
pub mod shade;
pub mod style;
pub mod styles;
pub mod tex;
pub mod view;
pub mod world;
pub mod yard;

pub use fill::{Fill, Near, Scratch, Touched};
pub use finish::{Finish, Frame, Glow};
pub use json::Val;
pub use kit::{BallOpt, BeamOpt, BoxMats, BoxOpt, Hole, Kit, LatheOpt, More, SheetOpt, TubeOpt, Turn, WallMats};
pub use layer::{Area, Layer, PointFinish, PointPalette};
pub use lens::{Camera, Lens};
pub use light::{Light, LitLamp, Moment, Weather};
pub use looks::Look;
pub use math::{Draw, M3, V3};
pub use mesh::{Hit, Lamp, Material, Mesh, Stuff, Tex, When};
pub use paint::{Falling, Streak};
pub use palette::{Palette, PaletteChoice, PaletteUse, Seen};
pub use shade::Shade;
pub use style::{Drawing, Edges, Style};
pub use styles::{palette_for, style_for, wrong_styling, LayerKind, Renderer, Styling, ViewKind};
// `view::Glow` is the view's own stand-in; the finish's is the one exported here.
pub use view::{Finishing, Show, Sight, Spot, Styles, View};
pub use world::{Lump, Take, World};
