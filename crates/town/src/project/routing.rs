//! Shared routes: trips whose ends lie close together.

use super::*;

pub(super) fn near(a: Pos, b: Pos) -> bool {
    (a.x - b.x).abs().max((a.y - b.y).abs()) <= REACH
}

/// The last tile before the first tree on the straight line from `p` to `q`, or `p`.
pub(super) fn edge(map: &Map, p: Pos, q: Pos) -> Pos {
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    let n = dx.abs().max(dy.abs());
    let mut prev = p;
    for i in 1..=n {
        let t = Pos::new(p.x + dx * i / n, p.y + dy * i / n);
        if !map.contains(t) {
            break;
        }
        if map.get(t) == Tile::Tree {
            return prev;
        }
        prev = t;
    }
    p
}

/// Both ends of a trip snapped to the edge of whatever stands between them.
pub(super) fn snapped(map: &Map, a: Pos, b: Pos) -> (Pos, Pos) {
    let (a, b) = norm(a, b);
    (edge(map, a, b), edge(map, b, a))
}

/// Whether two trips cross the same obstacle at about the same place.
pub(super) fn same_route(map: &Map, x: (Pos, Pos), y: (Pos, Pos)) -> bool {
    let (s, t) = (snapped(map, x.0, x.1), snapped(map, y.0, y.1));
    near(s.0, t.0) && near(s.1, t.1)
}

/// Groups the trips that have a detour into routes, strongest first. The proposer of
/// a route is the user with the largest own detour; the lowest id breaks ties.
pub(super) fn routes(terrain: &Terrain, trips: &[(PersonId, Pos, Pos)]) -> Vec<Route> {
    let map = terrain.map();
    let legs: Vec<(PersonId, Pos, Pos)> = trips.iter().filter(|t| t.1 != t.2).map(|&(w, a, b)| {
        let (a, b) = norm(a, b);
        (w, a, b)
    }).collect();
    let mut keys: Vec<(Pos, Pos)> = legs.iter().map(|l| (l.1, l.2)).collect();
    keys.sort();
    keys.dedup();
    let det: Vec<u32> = keys.iter().map(|&(a, b)| walk_steps(map, a, b).map_or(u32::MAX, |s| s.saturating_sub(a.steps_to(b)))).collect();
    let mut items: Vec<(u32, PersonId, Pos, Pos)> = legs
        .iter()
        .filter_map(|&(w, a, b)| {
            let d = det[keys.binary_search(&(a, b)).ok()?];
            (d > 0).then_some((d, w, a, b))
        })
        .collect();
    items.sort_by(|x, y| y.0.cmp(&x.0).then(x.2.cmp(&y.2)).then(x.3.cmp(&y.3)).then(x.1.cmp(&y.1)));
    let mut clusters: Vec<((Pos, Pos), Vec<usize>)> = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let s = snapped(map, it.2, it.3);
        match clusters.iter_mut().find(|c| near(c.0 .0, s.0) && near(c.0 .1, s.1)) {
            Some(c) => c.1.push(i),
            None => clusters.push((s, vec![i])),
        }
    }
    let mut out = Vec::new();
    for (_, members) in clusters {
        let mut own: Vec<(PersonId, u64)> = Vec::new();
        for &i in &members {
            match own.binary_search_by_key(&items[i].1, |o| o.0) {
                Ok(k) => own[k].1 += items[i].0 as u64,
                Err(k) => own.insert(k, (items[i].1, items[i].0 as u64)),
            }
        }
        let mut proposer = own[0];
        for &o in &own {
            if o.1 > proposer.1 {
                proposer = o;
            }
        }
        let rep = members.iter().map(|&i| &items[i]).find(|it| it.1 == proposer.0).unwrap_or(&items[members[0]]);
        out.push(Route { from: rep.2, to: rep.3, detour: rep.0, trips: members.len() as u32, total: members.iter().map(|&i| items[i].0 as u64).sum(), proposer: proposer.0 });
    }
    out
}
