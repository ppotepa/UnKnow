//! The research panel (`--research`): what player mode must never show, about the person
//! in the ring or else the nearest one. Their affect, their mind, how the last lines said
//! reached each listener, the living world's ledger and projects, and what a frame cost.
//!
//! It reads state and changes none, and no decision of the town reads it (rule W7 of
//! docs/overmind.md). Without the flag `Game::research` is `None`, no
//! model is built and nothing is drawn, so every digest and picture is as it was. Numbers
//! are shown here on purpose; the player's side keeps none of other people's feelings.
//!
//! The panel is drawn over the whole side. `model` builds the words and numbers from the
//! game; `draw` only paints them, whole rows at a time, inside its rectangle.

use town::item_words::ThingWords;
use super::focus;
use crate::game::{Game, Target};
use kernel::{Fx, PersonId};
use mind::{Module, Profile, Topology};
use overmind::affect::{Channel, CHANNELS};
use pane::widgets::{fit, wrap2};
use pane::{Font, FrameSurface, Input, Painter, Pointer, Rect, Role, Theme, Ui};
use town::speech::Reach;

/// What the research panel keeps between frames: the shared topology of the minds, to read
/// their modules, and the last frame's cost. In no hash.
pub(crate) struct Research {
    topo: Option<Topology>,
    /// Microseconds the last simulation step took, by the platform's clock.
    step_us: Option<u32>,
    /// Microseconds the last drawing of the world and side took, by the same clock.
    draw_us: Option<u32>,
}

impl Research {
    /// Reads the minds of the game, which must be set up (`--will`, `--affect`) before.
    pub(crate) fn new(g: &Game) -> Research {
        let seed = g.sim.world().params.seed;
        let units = g.life.minds().and_then(|m| m.state(PersonId(0))).map(|s| s.h.len());
        let topo = [Profile::P64, Profile::P128, Profile::P256].into_iter().find(|p| Some(p.units as usize) == units).map(|p| Topology::build(p, seed));
        Research { topo, step_us: None, draw_us: None }
    }

    /// Records what the last frame cost, in microseconds.
    pub(crate) fn time(&mut self, step_us: u64, draw_us: u64) {
        self.step_us = Some(step_us.min(u64::from(u32::MAX)) as u32);
        self.draw_us = Some(draw_us.min(u64::from(u32::MAX)) as u32);
    }
}

/// A bar: a label, a value in percent (0..=100, or -100..=100 when `signed`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Bar {
    pub label: String,
    pub value: i32,
    pub signed: bool,
}

/// The affect of the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AffectView {
    /// What a face shows: calm, glad, tense, afraid, angry, sad, curious, ashamed.
    pub expression: String,
    /// Valence, arousal and control as bars.
    pub axes: Vec<Bar>,
    /// The strongest channels, in percent, strongest first (those above zero, at most five).
    pub channels: Vec<(String, u8)>,
}

/// The mind of the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MindView {
    /// The configuration's version.
    pub version: String,
    /// Mean absolute activation of each module in percent of full scale, negative when the
    /// mean activation is negative.
    pub modules: Vec<Bar>,
    /// The decision last credited to the person and what it chose, or why it is not shown.
    pub decision: String,
    /// The top units of its explanation: where, and the signed contribution in percent.
    pub units: Vec<(String, i32)>,
    pub pending: usize,
    pub updates: u32,
    pub credited: usize,
}

/// One line said, and what became of it for each listener.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ChatView {
    pub head: String,
    /// Listeners within range and what became of the line for each.
    pub listeners: Vec<(String, &'static str)>,
    pub out_of_range: usize,
}

/// What the research panel shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Model {
    pub who: String,
    pub timing: Vec<String>,
    pub affect: Option<AffectView>,
    pub mind: Option<MindView>,
    pub chat: Vec<ChatView>,
    /// The ledger's balance line and the reconcile verdict; `None` while the living world is off.
    pub ledger: Option<String>,
    pub projects: Vec<String>,
}

const CHANNEL_NAMES: [(Channel, &str); CHANNELS] = [
    (Channel::Joy, "joy"),
    (Channel::Relief, "relief"),
    (Channel::Hope, "hope"),
    (Channel::Gratitude, "gratitude"),
    (Channel::Pride, "pride"),
    (Channel::Fear, "fear"),
    (Channel::Anxiety, "anxiety"),
    (Channel::Suspicion, "suspicion"),
    (Channel::Surprise, "surprise"),
    (Channel::Sadness, "sadness"),
    (Channel::Frustration, "frustration"),
    (Channel::Anger, "anger"),
    (Channel::Shame, "shame"),
    (Channel::Guilt, "guilt"),
    (Channel::Interest, "interest"),
    (Channel::Boredom, "boredom"),
];

/// Short names of the modules, in `Module::ALL` order.
const MODULE_WORDS: [&str; 10] = ["Sens", "Attn", "Assc", "Work", "Emot", "Soc", "Pred", "Motv", "Exec", "Lang"];

/// Decisions of the minds count from 1; an outcome id is the decision shifted left by two
/// with the ending; the chat's promise outcomes have bit 40 set and belong to no decision.
const PROMISE_BIT: u64 = 1 << 40;

/// Fixed point (16 fractional bits) as a signed percent.
fn percent(v: i32) -> i32 {
    (i64::from(v) * 100 / 65_536) as i32
}

/// The person the panel is about: the one in the ring or in the open talk, else the nearest
/// who is where the player is, however far.
pub(crate) fn subject(g: &Game) -> Option<PersonId> {
    if let Some(Target::Person(who)) = focus::target(g) {
        return Some(who);
    }
    let mut best: Option<(i32, PersonId)> = None;
    for i in 0..g.player.0 {
        let who = PersonId(i);
        if !g.with_player(who) {
            continue;
        }
        let (px, py) = g.feet(who);
        let far = (px - g.x).abs().max((py - g.y).abs());
        if best.is_none_or(|(d, _)| far < d) {
            best = Some((far, who));
        }
    }
    best.map(|(_, who)| who)
}

pub(crate) fn name_of(g: &Game, who: PersonId) -> String {
    if who == g.player {
        "You".to_string()
    } else {
        g.sim.world().people.get(who.index()).map_or_else(|| format!("visitor {}", who.0), |p| p.name.clone())
    }
}

fn reach_word(r: Reach) -> &'static str {
    match r {
        Reach::OutOfRange => "out of range",
        Reach::Heard => "heard",
        Reach::Understood => "understood",
        Reach::Attentive => "attentive",
        Reach::Responding => "responding",
        Reach::Ignored => "ignored",
    }
}

/// A duration in microseconds as milliseconds with two decimals.
fn millis(us: u32) -> String {
    format!("{}.{:02} ms", us / 1000, us % 1000 / 10)
}

pub(crate) fn affect_view(g: &Game, who: PersonId) -> Option<AffectView> {
    let a = g.soc.affect_of(who, g.sim.tension(who))?;
    let bar = |label: &str, v: i32, signed: bool| Bar { label: label.to_string(), value: v.clamp(if signed { -100 } else { 0 }, 100), signed };
    let axes = vec![bar("Valence", percent(a.valence.0), true), bar("Arousal", percent(a.arousal.0), false), bar("Control", percent(a.control.0), true)];
    let mut channels: Vec<(String, u8)> = CHANNEL_NAMES.iter().map(|&(c, n)| (n.to_string(), a.percent(c))).filter(|c| c.1 > 0).collect();
    channels.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
    channels.truncate(5);
    Some(AffectView { expression: format!("{:?}", a.expression()).to_lowercase(), axes, channels })
}

/// The module bars from the activations `h` of one mind. Each bar's length is the mean of the
/// absolute activations of the module's units; its number is that mean in whole percent, made
/// negative when the mean activation itself is negative. Integer math only.
fn module_bars(topo: &Topology, h: &[Fx]) -> Vec<Bar> {
    Module::ALL
        .iter()
        .zip(MODULE_WORDS)
        .map(|(&m, word)| {
            let r = topo.range(m);
            let n = r.len() as i64;
            let (abs_sum, signed_sum) = r.filter_map(|u| h.get(u)).fold((0i64, 0i64), |(a, s), v| (a + i64::from(v.0.unsigned_abs()), s + i64::from(v.0)));
            let size = if n == 0 { 0 } else { (abs_sum * 100 / (i64::from(Fx::ONE.0) * n)).clamp(0, 100) as i32 };
            let value = if signed_sum < 0 { -size } else { size };
            Bar { label: word.to_string(), value, signed: false }
        })
        .collect()
}

pub(crate) fn mind_view(g: &Game, who: PersonId) -> Option<MindView> {
    let minds = g.life.minds()?;
    let state = minds.state(who)?;
    let topo = g.research.as_ref()?.topo.as_ref()?;
    let modules = module_bars(topo, &state.h);
    let module_of = |unit: u32| Module::ALL.iter().position(|&m| topo.range(m).contains(&(unit as usize))).map_or("?", |i| MODULE_WORDS[i]);
    let last = state.credited().iter().rev().copied().find(|&c| c < PROMISE_BIT).map(|c| c >> 2);
    let (decision, units) = match last {
        None => ("No decision credited yet".to_string(), Vec::new()),
        Some(id) => match minds.explains().iter().find(|e| e.0 == id) {
            None => (format!("Decision {id}: its explanation is no longer kept"), Vec::new()),
            Some((_, ex)) => {
                let kind = town::Kind::ALL.get(ex.output as usize).map_or("?", |k| k.word());
                (format!("Decision {id}: {kind}"), ex.parts.iter().take(4).map(|&(u, c)| (format!("unit {u} {}", module_of(u)), percent(c.0))).collect())
            }
        },
    };
    Some(MindView { version: minds.version(), modules, decision, units, pending: state.pending_len(), updates: state.updates(), credited: state.credited().len() })
}

fn chat_views(g: &Game) -> Vec<ChatView> {
    let recent = g.life.chat().recent();
    recent
        .iter()
        .skip(recent.len().saturating_sub(3))
        .map(|s| {
            let head = format!("{}: \"{}\"", name_of(g, s.speaker), s.text);
            let listeners = s.deliveries.iter().filter(|d| d.reach != Reach::OutOfRange).map(|d| (name_of(g, d.listener), reach_word(d.reach))).collect();
            ChatView { head, listeners, out_of_range: s.deliveries.iter().filter(|d| d.reach == Reach::OutOfRange).count() }
        })
        .collect()
}

/// The ledger's balance line and the projects with their state, when the living world is on.
pub(crate) fn town_view(g: &Game) -> (Option<String>, Vec<String>) {
    let Some(l) = g.life.living() else { return (None, Vec::new()) };
    let b = l.ledger.balance(&l.things);
    let flows: Vec<String> = b.kinds.iter().filter(|k| k.1 != 0 || k.2 != 0).map(|(k, i, o, n)| format!("{} +{i} -{o} ={n}", k.name())).collect();
    let verdict = match l.reconcile() {
        Ok(()) => "reconciles".to_string(),
        Err(e) => format!("does not reconcile: {e}"),
    };
    let line = format!("Coins {} of {} declared; {}; {verdict}", b.coins_total, b.coins_declared, if flows.is_empty() { "no flows yet".to_string() } else { flows.join(", ") });
    let projects = g
        .life
        .projects()
        .list()
        .iter()
        .map(|p| format!("Project {} {:?} by {}: {}/{} done, {} pledges, {:?}", p.id.0, p.kind, name_of(g, p.proposer), p.done, p.plan.len(), p.pledges.len(), p.state))
        .collect();
    (Some(line), projects)
}

/// What the panel shows now.
pub(crate) fn model(g: &Game) -> Model {
    let timing = match g.research.as_ref().and_then(|r| r.step_us.zip(r.draw_us)) {
        Some((s, d)) => vec![format!("CPU: step {}, draw {}", millis(s), millis(d)), "GPU: unavailable".to_string()],
        None => vec!["CPU: not timed in this run".to_string(), "GPU: unavailable".to_string()],
    };
    let (ledger, projects) = town_view(g);
    let mut m = Model { who: "nobody in sight".to_string(), timing, chat: chat_views(g), ledger, projects, ..Model::default() };
    if let Some(who) = subject(g) {
        m.who = format!("{} (person {})", name_of(g, who), who.0);
        m.affect = affect_view(g, who);
        m.mind = mind_view(g, who);
    }
    m
}

// ---------------------------------------------------------------------------------------
// Drawing.
// ---------------------------------------------------------------------------------------

enum Row {
    Head(String),
    Text(String),
    Bars(Bar, Option<Bar>),
}

impl Row {
    fn height(&self) -> i32 {
        match self {
            Row::Head(_) => 12,
            _ => 10,
        }
    }
}

/// The model as rows that fit `w` pixels.
fn rows(font: &Font, m: &Model, w: i32) -> Vec<Row> {
    let mut out = Vec::new();
    let text = |out: &mut Vec<Row>, s: &str, indent: i32| {
        for (i, l) in wrap2(font, s, w - indent, w - indent - 6).into_iter().enumerate() {
            out.push(Row::Text(if i == 0 { format!("{}{l}", " ".repeat((indent / 4) as usize)) } else { format!("{}  {l}", " ".repeat((indent / 4) as usize)) }));
        }
    };
    for t in &m.timing {
        text(&mut out, t, 0);
    }
    out.push(Row::Head("Affect".into()));
    match &m.affect {
        None => text(&mut out, "Off. Run with --affect on to see feelings.", 0),
        Some(a) => {
            text(&mut out, &format!("Expression: {}", a.expression), 0);
            for b in &a.axes {
                out.push(Row::Bars(b.clone(), None));
            }
            if !a.channels.is_empty() {
                let list: Vec<String> = a.channels.iter().map(|(n, p)| format!("{n} {p}")).collect();
                text(&mut out, &format!("Channels: {}", list.join(", ")), 0);
            }
        }
    }
    out.push(Row::Head("Mind".into()));
    match &m.mind {
        None => text(&mut out, "Off. Run with --will net or compare to see minds.", 0),
        Some(v) => {
            text(&mut out, &format!("Version {}", v.version), 0);
            for pair in v.modules.chunks(2) {
                out.push(Row::Bars(pair[0].clone(), pair.get(1).cloned()));
            }
            text(&mut out, &v.decision, 0);
            for (u, c) in &v.units {
                text(&mut out, &format!("{u} {c:+}"), 8);
            }
            text(&mut out, &format!("Pending {}, updates {}, credited {}", v.pending, v.updates, v.credited), 0);
        }
    }
    out.push(Row::Head("Last lines".into()));
    if m.chat.is_empty() {
        text(&mut out, "Nothing said yet.", 0);
    }
    for c in &m.chat {
        text(&mut out, &c.head, 0);
        let list: Vec<String> = c.listeners.iter().map(|(n, r)| format!("{n} {r}")).collect();
        let tail = if c.out_of_range > 0 { format!("{} out of range", c.out_of_range) } else { String::new() };
        let all = [list.join(", "), tail].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("; ");
        if !all.is_empty() {
            text(&mut out, &all, 8);
        }
    }
    out.push(Row::Head("Town".into()));
    match &m.ledger {
        None => text(&mut out, "Living world off. Run with --living on.", 0),
        Some(l) => text(&mut out, l, 0),
    }
    for p in &m.projects {
        text(&mut out, p, 0);
    }
    out
}

/// The filled length of an unsigned bar `w` wide: its value's size (sign ignored) in percent of `w`.
fn unsigned_fill(w: i32, value: i32) -> i32 {
    w * value.abs().min(100) / 100
}

/// One bar in a column `w` wide from `x`: label, track and value.
fn bar(ui: &mut Ui, x: i32, y: i32, w: i32, label_w: i32, b: &Bar) {
    let t = *ui.theme;
    let label = fit(ui.font, &b.label, label_w - 2);
    ui.label(x, y, &label, t.ink);
    let num = if b.signed { format!("{:+}", b.value) } else { b.value.to_string() };
    let num_w = ui.font.measure_as("-100", Role::Body);
    let track = Rect::new(x + label_w, y + 1, (w - label_w - num_w - 3).max(8), 7);
    ui.p.fill(track, t.frame);
    let inner = track.inset(1);
    ui.p.fill(inner, t.paper_dark);
    if b.signed {
        let mid = inner.x + inner.w / 2;
        let len = inner.w / 2 * b.value.abs() / 100;
        let start = if b.value < 0 { mid - len } else { mid };
        if len > 0 {
            ui.p.fill(Rect::new(start, inner.y, len, inner.h), t.accent);
        }
        ui.p.fill(Rect::new(mid, inner.y, 1, inner.h), t.ink);
    } else {
        let len = unsigned_fill(inner.w, b.value);
        if len > 0 {
            ui.p.fill(Rect::new(inner.x, inner.y, len, inner.h), t.accent);
        }
    }
    ui.label(track.x + track.w + 3, y, &num, t.ink);
}

/// Draws the panel into `r`, whole rows only, with `+N more` when rows do not fit.
pub(crate) fn draw(ui: &mut Ui, r: Rect, m: &Model) {
    let old = ui.p.set_clip(r);
    let t = *ui.theme;
    let title = fit(ui.font, &format!("Research: {}", m.who), r.w - 10);
    let c = ui.panel(r, Some(&title));
    let all = rows(ui.font, m, c.w);
    let mut used = 0;
    let mut shown = 0;
    for row in &all {
        let more = if shown + 1 < all.len() { 10 } else { 0 };
        if used + row.height() + more > c.h {
            break;
        }
        used += row.height();
        shown += 1;
    }
    let mut y = c.y;
    for row in &all[..shown] {
        match row {
            Row::Head(s) => {
                ui.font.draw_as(ui.p, c.x, y + 2, s, t.ink, Role::Heading);
            }
            Row::Text(s) => {
                ui.label(c.x, y, s, t.ink);
            }
            Row::Bars(a, None) => bar(ui, c.x, y, c.w, 56, a),
            Row::Bars(a, Some(b)) => {
                let cw = (c.w - 6) / 2;
                bar(ui, c.x, y, cw, 34, a);
                bar(ui, c.x + cw + 6, y, cw, 34, b);
            }
        }
        y += row.height();
    }
    if shown < all.len() {
        ui.label(c.x, y, &format!("+{} more", all.len() - shown), t.faint);
    }
    ui.p.set_clip(old);
}

/// Draws the panel over the whole side of the frame; nothing when research mode is off.
pub(crate) fn draw_over(frame: &mut platform::Frame, g: &Game) {
    if g.research.is_none() {
        return;
    }
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
    let theme = Theme::generate(g.sim.world().params.seed, &colors);
    let font = Font::proportional();
    let input = Input { pointer: Pointer { x: -1000, y: -1000, ..Default::default() }, nav: Vec::new() };
    let side = g.screen.side;
    let m = model(g);
    let mut surface = FrameSurface::new(frame);
    let mut painter = Painter::new(&mut surface);
    painter.set_clip(side);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, side, false);
    draw(&mut ui, side, &m);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::Screen;
    use town::minds::{Config, Minds, Mode};
    use world::Params;

    /// The demo town at noon with minds, affect and the living world on, and research on.
    fn researched() -> Game {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
        let folk = g.sim.world().people.len();
        g.life.set_minds(Minds::new(Config::with(Mode::Net, true), 1, folk));
        g.life.set_affect(true, &mut g.soc);
        g.enable_living();
        g.enable_research();
        g
    }

    #[test]
    fn without_the_flag_nothing_is_built_or_drawn() {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
        assert!(g.research.is_none());
        let mut frame = crate::screen::test_frame();
        frame.pixels.fill(7);
        draw_over(&mut frame, &g);
        assert!(frame.pixels.iter().all(|&p| p == 7));
    }

    #[test]
    fn the_model_holds_the_modules_and_affect_of_the_town() {
        let g = researched();
        let who = subject(&g).expect("somebody is in the town");
        let m = model(&g);
        assert!(m.who.contains(&g.sim.world().person(who).name));
        // The affect values are the town's own.
        let a = g.soc.affect_of(who, g.sim.tension(who)).unwrap();
        let v = m.affect.as_ref().expect("affect is on");
        assert_eq!(v.expression, format!("{:?}", a.expression()).to_lowercase());
        assert_eq!(v.axes.iter().map(|b| b.value).collect::<Vec<_>>(), vec![percent(a.valence.0).clamp(-100, 100), percent(a.arousal.0).clamp(0, 100), percent(a.control.0).clamp(-100, 100)]);
        for (name, p) in &v.channels {
            let c = CHANNEL_NAMES.iter().find(|c| c.1 == name).unwrap().0;
            assert_eq!(*p, a.percent(c));
        }
        // The modules are the mean activation of each module's units, from the town's state.
        let mv = m.mind.as_ref().expect("minds are on");
        let minds = g.life.minds().unwrap();
        let st = minds.state(who).unwrap();
        let topo = Topology::build(Profile::P128, 1);
        assert_eq!(st.h.len(), topo.units());
        assert_eq!(mv.modules.len(), Module::ALL.len());
        for (bar, module) in mv.modules.iter().zip(Module::ALL) {
            let r = topo.range(module);
            let abs_sum: i64 = r.clone().map(|u| i64::from(st.h[u].0.abs())).sum();
            let signed_sum: i64 = r.clone().map(|u| i64::from(st.h[u].0)).sum();
            let sign = if signed_sum < 0 { -1 } else { 1 };
            assert_eq!(i64::from(bar.value), sign * (abs_sum * 100 / (65_536 * r.len() as i64)), "{}", bar.label);
        }
        assert_eq!(mv.version, minds.version());
        assert_eq!((mv.pending, mv.updates, mv.credited), (st.pending_len(), st.updates(), st.credited().len()));
        assert!(m.ledger.as_deref().is_some_and(|l| l.starts_with("Coins ")));
        assert_eq!(m.timing.last().map(String::as_str), Some("GPU: unavailable"));
    }

    #[test]
    fn the_module_bars_hold_known_activations_as_percent_and_length() {
        use mind::{MindId, MindState};
        let topo = Topology::build(Profile::P128, 1);
        let mut st = MindState::new(&topo, 1, MindId(0));
        st.h.fill(Fx(0));
        for u in topo.range(Module::Attention) {
            st.h[u] = Fx(Fx::ONE.0 / 2);
        }
        for u in topo.range(Module::Social) {
            st.h[u] = Fx(-Fx::ONE.0 / 4);
        }
        let bars = module_bars(&topo, &st.h);
        assert_eq!(bars.len(), Module::ALL.len());
        let attention = &bars[Module::Attention as usize];
        let social = &bars[Module::Social as usize];
        let language = &bars[Module::Language as usize];
        assert_eq!((attention.value, social.value, language.value), (50, -25, 0));
        // On a track 200 wide: half, a quarter and nothing, whatever the sign.
        assert_eq!((unsigned_fill(200, attention.value), unsigned_fill(200, social.value), unsigned_fill(200, language.value)), (100, 50, 0));
    }

    #[test]
    fn a_line_said_shows_what_became_of_it_for_each_listener() {
        let mut g = researched();
        g.sim.advance(0);
        let from = town::speech::resident_stands(&g.sim)[0];
        let utter = town::speech::Utter { id: 90, speaker: from.who, from, text: "Good day.".into(), volume: town::speech::Volume::Say, to: None };
        {
            let mut cx = town::Ctx { sim: &mut g.sim, soc: &mut g.soc, board: &mut g.board };
            g.life.say(utter, &mut cx);
        }
        let m = model(&g);
        let last = m.chat.last().expect("the line is kept");
        assert!(last.head.contains("Good day."));
        assert!(last.listeners.len() + last.out_of_range >= 1);
    }

    #[test]
    fn the_panel_draws_only_inside_its_rectangle() {
        const MARK: u8 = 251;
        let g = researched();
        let m = model(&g);
        for (w, h) in [(384, 540), (256, 480), (200, 200)] {
            let mut frame = crate::screen::test_frame();
            present::palette::apply(&present::palette::PALETTES[0], &mut frame);
            frame.pixels.fill(MARK);
            let r = Rect::new(120, 30, w, h.min(crate::screen::test_frame().h as i32 - 40));
            let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
            let theme = Theme::generate(1, &colors);
            let font = Font::proportional();
            let input = Input { pointer: Pointer { x: -1000, y: -1000, ..Default::default() }, nav: Vec::new() };
            {
                let mut surface = FrameSurface::new(&mut frame);
                let mut painter = Painter::new(&mut surface);
                let mut ui = Ui::docked(&mut painter, &theme, &font, &input, r, false);
                draw(&mut ui, r, &m);
            }
            let fw = frame.w as i32;
            let mut inside = false;
            for y in 0..frame.h as i32 {
                for x in 0..fw {
                    let px = frame.pixels[(y * fw + x) as usize];
                    if r.contains(x, y) {
                        inside |= px != MARK;
                    } else {
                        assert_eq!(px, MARK, "drew at {x},{y} outside {r:?}");
                    }
                }
            }
            assert!(inside, "nothing drawn at {w}x{h}");
        }
    }
}
