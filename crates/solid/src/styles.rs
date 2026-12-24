//! Styles of the renderers (`styles.js`): two views, and in each a renderer for what stands still and one for what lives.
//!
//! Each of the four has a style of its own, or follows another one and says only what differs. A `Styling` is all that
//! can be set, plain data that a file or a game keeps; `styles/file.rs` reads and writes the mock-up's file, and
//! `styles/table.rs` holds the numbers and their limits. The mock-up puts a style at work with `using`; here a `Style` is
//! handed to whoever draws.
use crate::looks::Look;
use crate::math::{clamp, fixed, round};
use crate::palette::PaletteChoice;
use crate::style::{Drawing, Edges, Style};

mod file;
mod table;

pub use file::{palette_val, style_from, style_val, wrong_styling};
pub use table::{Knob, DRAWINGS, EDGES, GROUPS, NUMBERS};

/// The two views (`WORLD_VIEWS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewKind {
    /// From above.
    Above,
    /// In a room.
    Room,
}
impl ViewKind {
    /// Both, in the mock-up's order.
    pub const ALL: [ViewKind; 2] = [ViewKind::Above, ViewKind::Room];
    /// The key in the style file.
    pub fn name(self) -> &'static str {
        match self {
            ViewKind::Above => "above",
            ViewKind::Room => "room",
        }
    }
    /// What a control calls it.
    pub fn label(self) -> &'static str {
        match self {
            ViewKind::Above => "From above",
            ViewKind::Room => "In a room",
        }
    }
}

/// The two layers (`LAYERS`): what stands still, painted once for a camera, and what lives or can be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    /// What stands still.
    Still,
    /// What lives or can be used.
    Live,
}
impl LayerKind {
    /// Both, in the mock-up's order.
    pub const ALL: [LayerKind; 2] = [LayerKind::Still, LayerKind::Live];
    /// The key in the style file.
    pub fn name(self) -> &'static str {
        match self {
            LayerKind::Still => "still",
            LayerKind::Live => "live",
        }
    }
    /// What a control calls it.
    pub fn label(self) -> &'static str {
        match self {
            LayerKind::Still => "Background",
            LayerKind::Live => "Live",
        }
    }
}

/// One of the four renderers (`RENDERERS`): a layer of a view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renderer {
    /// From above, what stands still.
    AboveStill,
    /// From above, what lives.
    AboveLive,
    /// In a room, what stands still.
    RoomStill,
    /// In a room, what lives.
    RoomLive,
}
impl Renderer {
    /// All four, in the mock-up's order.
    pub const ALL: [Renderer; 4] = [Renderer::AboveStill, Renderer::AboveLive, Renderer::RoomStill, Renderer::RoomLive];
    /// The renderer of a layer of a view.
    pub fn of(view: ViewKind, layer: LayerKind) -> Renderer {
        match (view, layer) {
            (ViewKind::Above, LayerKind::Still) => Renderer::AboveStill,
            (ViewKind::Above, LayerKind::Live) => Renderer::AboveLive,
            (ViewKind::Room, LayerKind::Still) => Renderer::RoomStill,
            (ViewKind::Room, LayerKind::Live) => Renderer::RoomLive,
        }
    }
    /// Its view.
    pub fn view(self) -> ViewKind {
        match self {
            Renderer::AboveStill | Renderer::AboveLive => ViewKind::Above,
            Renderer::RoomStill | Renderer::RoomLive => ViewKind::Room,
        }
    }
    /// The key in the style file.
    pub fn name(self) -> &'static str {
        match self {
            Renderer::AboveStill => "above.still",
            Renderer::AboveLive => "above.live",
            Renderer::RoomStill => "room.still",
            Renderer::RoomLive => "room.live",
        }
    }
    /// What a control calls it.
    pub fn label(self) -> &'static str {
        match self {
            Renderer::AboveStill => "From above, background",
            Renderer::AboveLive => "From above, live",
            Renderer::RoomStill => "Room, background",
            Renderer::RoomLive => "Room, live",
        }
    }
    /// The renderer of this key.
    pub fn named(name: &str) -> Option<Renderer> {
        Renderer::ALL.into_iter().find(|r| r.name() == name)
    }
}

/// What one key of a style is set to: a number, or one of the two choices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Set {
    /// One of the numbers of `NUMBERS`.
    Number(f64),
    /// How the layer is drawn: `draw`.
    Draw(Drawing),
    /// Which edges get a line: `edges`.
    Edges(Edges),
}
impl Set {
    /// Puts it into a style under a key; nothing happens when the key takes another kind of value.
    pub fn put(self, style: &mut Style, key: &str) {
        match (key, self) {
            ("draw", Set::Draw(d)) => style.draw = d,
            ("edges", Set::Edges(e)) => style.edges = e,
            (key, Set::Number(n)) => {
                style.set(key, n);
            }
            _ => {}
        }
    }
    /// What a style has under a key.
    pub fn of(style: &Style, key: &str) -> Option<Set> {
        match key {
            "draw" => Some(Set::Draw(style.draw)),
            "edges" => Some(Set::Edges(style.edges)),
            _ => style.get(key).map(Set::Number),
        }
    }
}

/// What is set for one renderer (`STYLING.renderers[id]`).
#[derive(Clone, Debug, PartialEq)]
pub struct Rendering {
    /// `from`: the renderer it follows; then `profile` and `much` are asleep.
    pub from: Option<Renderer>,
    /// `profile`: the ready look it starts from.
    pub profile: &'static Look,
    /// `much`: 0 the plain style, 1 the look as it is meant, up to 1.5 stronger.
    pub much: f64,
    /// `own`: what differs from that, in the order it was set.
    pub own: Vec<(&'static str, Set)>,
}
impl Rendering {
    /// A renderer that has just the look (`freshRenderer`).
    pub fn fresh(profile: &'static Look) -> Rendering {
        Rendering { from: None, profile, much: 1.0, own: Vec::new() }
    }
}

/// How palettes are shared out (`PALETTE_SCOPES`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteScope {
    /// One for everything.
    All,
    /// One for each view.
    View,
    /// One for each renderer.
    Renderer,
}
impl PaletteScope {
    /// All three, in the mock-up's order.
    pub const ALL: [PaletteScope; 3] = [PaletteScope::All, PaletteScope::View, PaletteScope::Renderer];
    /// The word in the style file.
    pub fn name(self) -> &'static str {
        match self {
            PaletteScope::All => "all",
            PaletteScope::View => "view",
            PaletteScope::Renderer => "renderer",
        }
    }
    /// What a control calls it.
    pub fn label(self) -> &'static str {
        match self {
            PaletteScope::All => "One for everything",
            PaletteScope::View => "One for each view",
            PaletteScope::Renderer => "One for each renderer",
        }
    }
    /// The place where the palette of a renderer is kept (`paletteKey`).
    pub fn place(self, id: Renderer) -> PalettePlace {
        match self {
            PaletteScope::All => PalettePlace::All,
            PaletteScope::View => PalettePlace::View(id.view()),
            PaletteScope::Renderer => PalettePlace::Renderer(id),
        }
    }
}

/// Where a palette is kept: the keys of `STYLING.palette.of`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PalettePlace {
    /// The one for everything.
    All,
    /// The one of a view.
    View(ViewKind),
    /// The one of a renderer.
    Renderer(Renderer),
}
impl PalettePlace {
    /// The key in the style file.
    pub fn name(self) -> &'static str {
        match self {
            PalettePlace::All => "all",
            PalettePlace::View(v) => v.name(),
            PalettePlace::Renderer(r) => r.name(),
        }
    }
    /// The place of this key.
    pub fn named(name: &str) -> Option<PalettePlace> {
        let view = ViewKind::ALL.into_iter().find(|v| v.name() == name).map(PalettePlace::View);
        view.or(Renderer::named(name).map(PalettePlace::Renderer)).or((name == "all").then_some(PalettePlace::All))
    }
}

/// The shape of the picture (`frame`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameShape {
    /// As wide as there is room.
    Whole,
    /// Four wide, three high.
    FourToThree,
}
impl FrameShape {
    /// The word in the style file.
    pub fn name(self) -> &'static str {
        match self {
            FrameShape::Whole => "whole",
            FrameShape::FourToThree => "4:3",
        }
    }
}

/// All that can be set (`STYLING`). `looks::start()` is what the mock-up starts with.
#[derive(Clone, Debug, PartialEq)]
pub struct Styling {
    renderers: [Rendering; 4],
    stand_out: [f64; 2],
    /// `palette.scope`: how palettes are shared out.
    pub scope: PaletteScope,
    /// `palette.of`: the palettes, in the order they were first used.
    pub palettes: Vec<(PalettePlace, PaletteChoice)>,
    /// `frame`: the shape of the picture.
    pub frame: FrameShape,
}
impl Styling {
    /// The four renderers in the order of `Renderer::ALL`, how much live things stand out from above and in a room,
    /// and one palette for all.
    pub fn new(renderers: [Rendering; 4], stand_out: [f64; 2], palette: PaletteChoice) -> Styling {
        Styling { renderers, stand_out, scope: PaletteScope::All, palettes: vec![(PalettePlace::All, palette)], frame: FrameShape::Whole }
    }
    /// What is set for a renderer.
    pub fn of(&self, id: Renderer) -> &Rendering {
        &self.renderers[id as usize]
    }
    /// The same, to be changed.
    pub fn of_mut(&mut self, id: Renderer) -> &mut Rendering {
        &mut self.renderers[id as usize]
    }
    /// `standOut`: how much what lives stands out in a view, 0 to 1.
    pub fn stand_out(&self, view: ViewKind) -> f64 {
        self.stand_out[view as usize]
    }
    /// Sets how much what lives stands out in a view.
    pub fn set_stand_out(&mut self, view: ViewKind, much: f64) {
        self.stand_out[view as usize] = clamp(much, 0.0, 1.0);
    }
    /// The palette kept at a place, if one is.
    pub fn palette(&self, place: PalettePlace) -> Option<&PaletteChoice> {
        self.palettes.iter().find(|(p, _)| *p == place).map(|(_, c)| c)
    }
    /// Whom a renderer follows, itself last; a ring is cut (`followed`).
    pub fn followed(&self, id: Renderer) -> Vec<Renderer> {
        let mut out = vec![id];
        let mut at = self.of(id).from;
        while let Some(next) = at.filter(|r| !out.contains(r)) {
            out.insert(0, next);
            at = self.of(next).from;
        }
        out
    }
    /// Sets one key of a renderer: kept only when it differs from what the renderer follows (`setStyle`). False when
    /// no style has such a key.
    pub fn set(&mut self, id: Renderer, key: &str, value: Set) -> bool {
        let Some(key) = table::key(key) else { return false };
        self.of_mut(id).own.retain(|(k, _)| *k != key);
        if Set::of(&style_for(self, id), key) != Some(value) {
            self.of_mut(id).own.push((key, value));
        }
        true
    }
}

/// The numbers a look gives (`worldLook`). `much`: 0 the plain style, 1 as it is meant, up to 1.5 stronger.
pub fn world_look(look: &Look, much: f64) -> Style {
    let plain = Style::plain();
    let mut to = plain.clone();
    for (key, value) in look.numbers {
        value.put(&mut to, key);
    }
    let mut out = to.clone();
    // the lines of the picture are not a strength: they are taken as they are
    for n in NUMBERS.iter().filter(|n| n.key != "lines") {
        let meant = to.get(n.key).unwrap_or(n.plain);
        out.set(n.key, fixed(clamp(round((n.plain + (meant - n.plain) * much) / n.step) * n.step, n.least, n.most), 4));
    }
    if much < 0.5 {
        (out.draw, out.edges) = (plain.draw, plain.edges);
    }
    out
}

/// All numbers of one of the four renderers (`styleFor`): the look of the one it follows at last, then what each on
/// the way says of its own.
pub fn style_for(styling: &Styling, id: Renderer) -> Style {
    let chain = styling.followed(id);
    let root = styling.of(chain[0]);
    let mut out = world_look(root.profile, root.much);
    for r in chain {
        for (key, value) in &styling.of(r).own {
            value.put(&mut out, key);
        }
    }
    out
}

/// The palette of a renderer (`paletteFor`). A place used for the first time starts from what was in use and is kept
/// from then on, hence `&mut`.
pub fn palette_for(styling: &mut Styling, id: Renderer) -> &PaletteChoice {
    let place = styling.scope.place(id);
    let at = styling.palettes.iter().position(|(p, _)| *p == place).unwrap_or_else(|| {
        let of_view = styling.palette(PalettePlace::View(id.view())).filter(|_| place != PalettePlace::All);
        let choice = of_view.or(styling.palette(PalettePlace::All)).cloned().unwrap_or_default();
        styling.palettes.push((place, choice));
        styling.palettes.len() - 1
    });
    &styling.palettes[at].1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::looks::start;

    #[test]
    fn a_ring_of_followers_is_cut() {
        let mut s = start();
        s.of_mut(Renderer::AboveStill).from = Some(Renderer::AboveLive);
        assert_eq!(s.followed(Renderer::AboveLive), [Renderer::AboveStill, Renderer::AboveLive]);
        style_for(&s, Renderer::AboveLive);
    }

    #[test]
    fn a_number_is_kept_only_when_it_differs() {
        let mut s = start();
        assert!(s.set(Renderer::AboveLive, "lines", Set::Number(200.0)));
        assert_eq!(style_for(&s, Renderer::AboveLive).lines, 200.0);
        assert_eq!(style_for(&s, Renderer::AboveStill).lines, 360.0);
        assert!(s.set(Renderer::AboveLive, "lines", Set::Number(360.0)));
        assert!(s.of(Renderer::AboveLive).own.is_empty());
        assert!(!s.set(Renderer::AboveLive, "heads", Set::Number(3.0)));
    }

    #[test]
    fn a_place_for_a_palette_starts_from_what_was_in_use() {
        let mut s = start();
        s.scope = PaletteScope::Renderer;
        let all = s.palette(PalettePlace::All).cloned();
        assert_eq!(Some(palette_for(&mut s, Renderer::RoomLive).clone()), all);
        assert_eq!(s.palettes.len(), 2);
    }
}
