//! The backwards search (packet P25 part 1). Reads only: the resident's own holdings and purse, its beliefs
//! about stock elsewhere (`minds.state`), and the prices it was quoted (`Trade::open`). Nothing is written.

use kernel::{GameTime, PersonId};
use lingua::english::Register;
use world::things::Kind;

use crate::answers::exchange::Standing;
use crate::answers::place::{known_places, Ask};
use crate::ledger::{Account, Recipe};
use crate::motive::{person_key, place_key};
use crate::reply::{self, Trade};
use crate::speech::Ground;

use super::{Goal, Method, Route, Search, Source, State, Step, What, Why, MAX_ALTERNATIVES, MAX_DEPTH, MAX_EXPANSIONS};

/// How the resident could come by the goal. Alternatives, each only where the engine has an executor:
/// already held (`reply::own_things`); bought (`Deed::Sell`, for what `reply::ask_for` prices); given or lent
/// (`reply::bring`, `reply::borrow`); made (`Ledger::make`, from `Recipe::info`). Gathering (felling, harvest) runs
/// only on the town's schedule (`Living`), so it is not a method here.
pub(crate) fn how(goal: &Goal, who: PersonId, g: &Ground, now: GameTime, tr: &Trade) -> Search {
    let mut walk = Walk { who, g, now, tr, expansions: 0, open: Vec::new() };
    walk.solve(goal, 0)
}

struct Walk<'a, 'g, 't> {
    who: PersonId,
    g: &'a Ground<'g>,
    now: GameTime,
    tr: &'a Trade<'t>,
    expansions: u32,
    /// The goals now open, outermost first: a goal that stands in it is refused.
    open: Vec<Goal>,
}

/// Whether the engine prices this kind: the rule of `reply::ask_for` (a loaf by its trade rule; grain and flour in
/// organic mode). A good it does not price has no sale to carry out.
fn priced(kind: Kind, tr: &Trade) -> bool {
    reply::item_of(kind).is_some() || (tr.organic && matches!(kind, Kind::Grain | Kind::Flour))
}

fn rank(s: Standing) -> u8 {
    match s {
        Standing::Held => 0,
        Standing::Believed => 1,
        Standing::Unknown => 2,
    }
}

/// How a finished search stands for the goal above it, and how firmly.
fn summary(s: &Search) -> (State, Standing) {
    let Some(best) = s.methods.first() else {
        let state = match s.refused {
            Some(Why::OutOfBudget) => State::Unknown(Why::OutOfBudget),
            Some(why) => State::Blocked(why),
            None => State::Blocked(Why::NoSource),
        };
        return (state, Standing::Unknown);
    };
    let standing = best.steps.iter().map(|st| st.standing).max_by_key(|&st| rank(st)).unwrap_or(Standing::Unknown);
    if best.complete() {
        (State::Holds, standing)
    } else {
        (best.reason().unwrap_or(State::Unknown(Why::NotAsked)), standing)
    }
}

impl<'a, 'g, 't> Walk<'a, 'g, 't> {
    fn held(&self, kind: Kind) -> u32 {
        reply::own_things(self.g, self.who, kind).iter().map(|&(_, q)| u32::from(q)).sum()
    }

    fn coins(&self) -> Option<u32> {
        self.g.living.map(|l| l.ledger.coins(Account::Person(self.who)))
    }

    /// What the resident believes `who` or a place holds of the kind (none: it believes nothing of it).
    fn believed(&self, key: know::state::StateKey) -> Option<i32> {
        self.g.soc.minds.state(self.who, key, self.now).and_then(|v| v.value)
    }

    fn solve(&mut self, goal: &Goal, depth: u8) -> Search {
        let Goal::Have { concept, qty } = *goal;
        let mut out = Search { goal: *goal, methods: Vec::new(), cut: false, refused: None };
        if self.open.iter().any(|o| matches!(o, Goal::Have { concept: c, .. } if *c == concept)) {
            out.refused = Some(Why::Cycle);
            return out;
        }
        if self.expansions >= MAX_EXPANSIONS {
            out.cut = true;
            out.refused = Some(Why::OutOfBudget);
            return out;
        }
        self.expansions += 1;
        let Some(kind) = reply::kind_of(concept) else {
            out.refused = Some(Why::NoKind);
            return out;
        };
        let held = self.held(kind);
        if held >= u32::from(qty) {
            let step = Step { what: What::Holds { kind, qty }, state: State::Holds, standing: Standing::Held };
            out.methods.push(Method { route: Route::Held, steps: vec![step], inputs: Vec::new() });
            return out;
        }
        let need = u16::try_from(u32::from(qty) - held).unwrap_or(u16::MAX);
        self.open.push(*goal);
        let mut methods = self.bought(kind, need);
        methods.extend(self.given(kind, need));
        methods.extend(self.made(kind, need, depth, &mut out.cut));
        self.open.pop();
        // A stable sort keeps the order of building (people by id, then places by id, then recipes) among equals.
        methods.sort_by_key(|m| (m.blocked(), m.unknown(), m.steps.len(), m.route));
        if methods.len() > MAX_ALTERNATIVES {
            methods.truncate(MAX_ALTERNATIVES);
            out.cut = true;
        }
        if methods.iter().flat_map(|m| m.inputs.iter()).any(|s| s.cut) {
            out.cut = true;
        }
        out.methods = methods;
        out
    }

    /// The stock step for a source, from what the resident believes of it.
    fn stock_step(&self, from: Source, kind: Kind, believed: i32, need: u16) -> Step {
        let state = if believed >= i32::from(need) { State::Holds } else { State::Blocked(Why::NoStock) };
        Step { what: What::Stock { from, kind }, state, standing: Standing::Believed }
    }

    /// Whether the coins reach a sale from this seller: a price quoted to the resident is compared with them; no price
    /// is a state of its own. Never a number in the result.
    fn pay_state(&self, seller: Option<PersonId>, kind: Kind, qty: u16) -> State {
        let Some(own) = self.coins() else { return State::Unknown(Why::PriceUnknown) };
        let quoted = self.tr.open.iter().find(|q| {
            Some(q.me) == seller && q.asker == self.who && q.qty == qty
                && self.g.living.and_then(|l| l.things.get(q.thing)).is_some_and(|t| t.kind == kind && t.qty >= qty)
        });
        match quoted {
            Some(q) if own >= q.coins => State::Holds,
            Some(_) => State::Blocked(Why::NoCoins),
            None if own == 0 => State::Blocked(Why::NoCoins),
            None => State::Unknown(Why::PriceUnknown),
        }
    }

    /// Bought: from the people and known places the resident believes hold some. The seller at a place is not
    /// named (nobody is known to be there), so a place sale is a step like any other and the price is unknown.
    fn bought(&self, kind: Kind, need: u16) -> Vec<Method> {
        let mut out = Vec::new();
        if !priced(kind, self.tr) {
            return out;
        }
        let mut sources: Vec<(Source, i32)> = Vec::new();
        for p in &self.g.sim.world().people {
            if p.id == self.who {
                continue;
            }
            if let Some(v) = self.believed(person_key(kind, p.id)) {
                sources.push((Source::Person(p.id), v));
            }
        }
        let ask = Ask { me: self.who, asker: self.who, now: self.now, reg: Register::Plain, g: self.g };
        for place in known_places(&ask) {
            if let Some(v) = self.believed(place_key(kind, place)) {
                sources.push((Source::Place(place), v));
            }
        }
        for (from, v) in sources {
            let seller = match from {
                Source::Person(p) => Some(p),
                Source::Place(_) => None,
            };
            let stock = self.stock_step(from, kind, v, need);
            let state = match stock.state {
                State::Holds => self.pay_state(seller, kind, need),
                state => state,
            };
            let pay = Step { what: What::Buy { from, kind, qty: need }, state, standing: Standing::Held };
            out.push(Method { route: Route::Bought, steps: vec![stock, pay], inputs: Vec::new() });
        }
        out
    }

    /// Given or lent: by the people believed to hold some. Asking finds out; the answer is theirs.
    fn given(&self, kind: Kind, need: u16) -> Vec<Method> {
        let mut out = Vec::new();
        for p in &self.g.sim.world().people {
            if p.id == self.who {
                continue;
            }
            let Some(v) = self.believed(person_key(kind, p.id)).filter(|&v| v >= i32::from(need)) else { continue };
            let stock = self.stock_step(Source::Person(p.id), kind, v, need);
            let ask = Step { what: What::Ask { whom: p.id, kind }, state: State::Unknown(Why::NotAsked), standing: Standing::Unknown };
            let arrives = Step { what: What::Receive { from: p.id, kind, qty: need }, state: State::Unknown(Why::NotAsked), standing: Standing::Unknown };
            out.push(Method { route: Route::Given, steps: vec![stock, ask, arrives], inputs: Vec::new() });
        }
        out
    }

    /// Whether the engine's routines would run this recipe for this resident: `Living::saw_planks` runs `Saw` for a
    /// carpenter at the workshop, and `Living::cook` runs `Mill`, `Bake` and `Stew` for the cook of a tavern (the
    /// place with an oven). The trade is read only to know which routine is the resident's; it says nothing of stock.
    fn runs_for_me(&self, recipe: Recipe) -> bool {
        let world = self.g.sim.world();
        let Some(me) = world.people.get(self.who.index()) else { return false };
        match recipe {
            Recipe::Saw => me.trade == "carpenter",
            _ => self.at_tavern(),
        }
    }

    fn at_tavern(&self) -> bool {
        let world = self.g.sim.world();
        world.people.get(self.who.index()).and_then(|me| world.places.get(me.work.index())).is_some_and(|p| p.kind == world::PlaceKind::Tavern)
    }

    /// Made: each recipe whose outputs include the kind; every input and tool is a goal again.
    fn made(&mut self, kind: Kind, need: u16, depth: u8, cut: &mut bool) -> Vec<Method> {
        let mut out = Vec::new();
        for recipe in Recipe::ALL {
            let info = recipe.info();
            let Some(&(_, per_run)) = info.outputs.iter().find(|&&(k, _)| k == kind) else { continue };
            let runs = need.div_ceil(per_run.max(1));
            let work_state = if self.runs_for_me(recipe) { State::Holds } else { State::Blocked(Why::NotMyWork) };
            let mut steps = vec![Step { what: What::Make { recipe, runs }, state: work_state, standing: Standing::Held }];
            if recipe == Recipe::Bake {
                let state = if self.at_tavern() { State::Holds } else { State::Blocked(Why::NoOven) };
                steps.push(Step { what: What::Facility, state, standing: Standing::Held });
            }
            let mut inputs = Vec::new();
            let needs: Vec<(Kind, u16, bool)> = info.inputs.iter().map(|&(k, n)| (k, n.saturating_mul(runs), false))
                .chain(info.tool.map(|k| (k, 1u16, true))).collect();
            for (k, n, tool) in needs {
                let what = if tool { What::Tool { kind: k } } else { What::Input { kind: k, qty: n } };
                let sub = match reply::concept_of(k) {
                    Some(concept) if depth < MAX_DEPTH => Some(self.solve(&Goal::Have { concept, qty: n }, depth + 1)),
                    _ => None,
                };
                let (state, standing) = match &sub {
                    Some(s) => {
                        if s.cut {
                            *cut = true;
                        }
                        summary(s)
                    }
                    None => {
                        // beyond the depth limit, or a kind with no word: only what is held counts
                        if depth >= MAX_DEPTH {
                            *cut = true;
                            (State::Unknown(Why::TooDeep), Standing::Unknown)
                        } else if self.held(k) >= u32::from(n) {
                            (State::Holds, Standing::Held)
                        } else {
                            (State::Blocked(Why::NoSource), Standing::Unknown)
                        }
                    }
                };
                steps.push(Step { what, state, standing });
                if let Some(s) = sub {
                    inputs.push(s);
                }
            }
            out.push(Method { route: Route::Made, steps, inputs });
        }
        out
    }
}
