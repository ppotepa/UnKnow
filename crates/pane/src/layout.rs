//! The layout as a table: splits, tab stacks and widgets, solved to rectangles.
//!
//! One line per named node: `name = kind child child:len ...`. Kinds are `row`,
//! `column`, `layers` and `tabs`. A length is `N` (a share of what remains),
//! `Npx` (pixels) or `Nl` (text lines). A child with no line of its own is a
//! widget. Integers only.

use crate::Rect;
use std::collections::{BTreeMap, BTreeSet};

/// Height of one text line, and the padding added to a run of lines.
const LINE: i32 = crate::Role::Body.spec().line;
const PAD: i32 = 4;

/// How long a child is along its parent's axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Len {
    Px(i32),
    /// Text lines of 10 px plus 4 px padding.
    Lines(i32),
    /// A share of what remains.
    Part(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    /// A leaf, by id.
    Widget(String),
    /// Children side by side, left to right.
    Row(Vec<(Len, Node)>),
    /// Children top to bottom.
    Column(Vec<(Len, Node)>),
    /// A tab stack: its own id, and the ids of its pages.
    Tabs(String, Vec<String>),
    /// Children share the same rectangle.
    Layers(Vec<Node>),
    /// A named container: placed with its own id, then its content.
    Named(String, Box<Node>),
}

/// A placed widget or tab stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub id: String,
    pub rect: Rect,
    /// For a page: the id of its tab stack.
    pub parent_tabs: Option<String>,
}

/// The default table: docs/gameplay.md.
pub const DEFAULT: &str = "\
# The world on the left, the player's side on the right.
root  = row     world:60 side:40
world = layers  view bubbles prompt hint toasts keys
side  = column  status:2l focus:96px book:45 chat:55
book  = tabs    self things people requests journal
chat  = column  threads:1l lines:1 composer:4l
";

/// The game's table: the chat in a dock along the foot of the window, 15 % of its height,
/// the full width; the world and the side share the rest (owner decision 2026-12-14).
pub const DOCKED: &str = "\
# The world and the player's side above, the chat in a dock along the foot.
root  = column  main:85 dock:15
main  = row     world:60 side:40
world = layers  view bubbles prompt hint toasts keys
side  = column  status:2l focus:96px book:1
book  = tabs    self things people requests journal
dock  = column  threads:1l lines:1
";

fn parse_len(s: &str) -> Result<Len, String> {
    let bad = || format!("bad length '{s}'");
    let num = |t: &str| t.parse::<i32>().ok().filter(|n| *n >= 0).ok_or_else(bad);
    if let Some(n) = s.strip_suffix("px") {
        Ok(Len::Px(num(n)?))
    } else if let Some(n) = s.strip_suffix('l') {
        Ok(Len::Lines(num(n)?))
    } else {
        Ok(Len::Part(num(s)? as u32))
    }
}

struct Line {
    kind: String,
    items: Vec<String>,
}

/// Reads a table of text into a tree rooted at `root`.
pub fn parse(table: &str) -> Result<Node, String> {
    let mut defs: BTreeMap<String, Line> = BTreeMap::new();
    for (no, raw) in table.lines().enumerate() {
        let text = raw.split('#').next().unwrap_or("").trim();
        if text.is_empty() {
            continue;
        }
        let at = no + 1;
        let (name, rhs) = text
            .split_once('=')
            .ok_or_else(|| format!("line {at}: expected 'name = kind ...'"))?;
        let name = name.trim();
        if name.is_empty() || name.contains(char::is_whitespace) {
            return Err(format!("line {at}: bad name '{name}'"));
        }
        let mut words = rhs.split_whitespace();
        let kind = words.next().ok_or_else(|| format!("line {at}: '{name}' has no kind"))?;
        if !matches!(kind, "row" | "column" | "layers" | "tabs") {
            return Err(format!("line {at}: unknown kind '{kind}'"));
        }
        let items: Vec<String> = words.map(str::to_string).collect();
        if items.is_empty() {
            return Err(format!("line {at}: '{name}' has no children"));
        }
        let line = Line { kind: kind.to_string(), items };
        if defs.insert(name.to_string(), line).is_some() {
            return Err(format!("line {at}: '{name}' is defined twice"));
        }
    }
    if !defs.contains_key("root") {
        return Err("missing root: no line 'root = ...'".to_string());
    }
    let mut used = BTreeSet::new();
    let mut stack = Vec::new();
    let node = build("root", &defs, &mut stack, &mut used)?;
    let mut loose: Vec<&String> = defs.keys().filter(|k| !used.contains(*k)).collect();
    loose.sort();
    if let Some(name) = loose.first() {
        return Err(format!("'{name}' is defined but nothing uses it"));
    }
    Ok(node)
}

fn build(
    name: &str,
    defs: &BTreeMap<String, Line>,
    stack: &mut Vec<String>,
    used: &mut BTreeSet<String>,
) -> Result<Node, String> {
    if stack.iter().any(|s| s == name) {
        return Err(format!("cycle: {} -> {name}", stack.join(" -> ")));
    }
    if !used.insert(name.to_string()) {
        return Err(format!("'{name}' is used twice"));
    }
    let Some(line) = defs.get(name) else {
        return Ok(Node::Widget(name.to_string()));
    };
    stack.push(name.to_string());
    let node = match line.kind.as_str() {
        "row" | "column" => {
            let mut kids = Vec::new();
            for item in &line.items {
                let (child, len) = match item.split_once(':') {
                    Some((c, l)) => (c, parse_len(l).map_err(|e| format!("in '{name}': {e}"))?),
                    None => (item.as_str(), Len::Part(1)),
                };
                kids.push((len, build(child, defs, stack, used)?));
            }
            if line.kind == "row" { Node::Row(kids) } else { Node::Column(kids) }
        }
        "layers" => {
            let mut kids = Vec::new();
            for item in &line.items {
                if item.contains(':') {
                    return Err(format!("in '{name}': layers take no lengths ('{item}')"));
                }
                kids.push(build(item, defs, stack, used)?);
            }
            Node::Layers(kids)
        }
        _ => {
            for item in &line.items {
                if item.contains(':') {
                    return Err(format!("in '{name}': tabs take no lengths ('{item}')"));
                }
                if !used.insert(item.clone()) {
                    return Err(format!("'{item}' is used twice"));
                }
            }
            Node::Tabs(name.to_string(), line.items.clone())
        }
    };
    stack.pop();
    Ok(match node {
        Node::Tabs(..) => node,
        _ => Node::Named(name.to_string(), Box::new(node)),
    })
}

/// Cuts `total` pixels among children: fixed ones first, then the parts, the last
/// part taking the rounding remainder.
fn split(kids: &[(Len, Node)], total: i32, gap: i32) -> Vec<i32> {
    let gaps = i64::try_from(kids.len().saturating_sub(1)).unwrap_or(i64::MAX);
    let reserved = i64::from(gap).saturating_mul(gaps);
    let mut room = (i64::from(total).saturating_sub(reserved)).max(0) as i32;
    let mut sizes = vec![0; kids.len()];
    for (i, (len, _)) in kids.iter().enumerate() {
        let want = match len {
            Len::Px(p) => *p,
            Len::Lines(l) => l.saturating_mul(LINE).saturating_add(PAD),
            Len::Part(_) => continue,
        };
        sizes[i] = want.clamp(0, room);
        room -= sizes[i];
    }
    let sum: i64 = kids
        .iter()
        .map(|(l, _)| if let Len::Part(p) = l { *p as i64 } else { 0 })
        .sum();
    let last = kids.iter().rposition(|(l, _)| matches!(l, Len::Part(_)));
    let mut left = room;
    for (i, (len, _)) in kids.iter().enumerate() {
        if let Len::Part(p) = len {
            let share = if Some(i) == last {
                left
            } else {
                (room as i64 * *p as i64 / sum.max(1)) as i32
            };
            sizes[i] = share.min(left);
            left -= sizes[i];
        }
    }
    sizes
}

fn fit_gap(total: i32, children: usize, gap: i32) -> i32 {
    let count = i32::try_from(children.saturating_sub(1)).unwrap_or(i32::MAX).max(1);
    gap.min(total.max(0) / count)
}

fn place(node: &Node, r: Rect, gap: i32, out: &mut Vec<Placed>) {
    match node {
        Node::Widget(id) => out.push(Placed { id: id.clone(), rect: r, parent_tabs: None }),
        Node::Tabs(id, pages) => {
            out.push(Placed { id: id.clone(), rect: r, parent_tabs: None });
            for p in pages {
                out.push(Placed { id: p.clone(), rect: r, parent_tabs: Some(id.clone()) });
            }
        }
        Node::Named(id, inner) => {
            out.push(Placed { id: id.clone(), rect: r, parent_tabs: None });
            place(inner, r, gap, out);
        }
        Node::Layers(kids) => kids.iter().for_each(|k| place(k, r, gap, out)),
        Node::Row(kids) => {
            let local_gap = fit_gap(r.w, kids.len(), gap);
            let sizes = split(kids, r.w, local_gap);
            let mut x = r.x;
            for ((_, k), w) in kids.iter().zip(sizes) {
                place(k, Rect::new(x, r.y, w, r.h), gap, out);
                x = x.saturating_add(w).saturating_add(local_gap);
            }
        }
        Node::Column(kids) => {
            let local_gap = fit_gap(r.h, kids.len(), gap);
            let sizes = split(kids, r.h, local_gap);
            let mut y = r.y;
            for ((_, k), h) in kids.iter().zip(sizes) {
                place(k, Rect::new(r.x, y, r.w, h), gap, out);
                y = y.saturating_add(h).saturating_add(local_gap);
            }
        }
    }
}

/// Every widget, container and tab stack with its rectangle; pages get the stack's rectangle.
pub fn solve(root: &Node, frame: Rect, gap: i32) -> Vec<Placed> {
    let mut out = Vec::new();
    place(root, frame, gap.max(0), &mut out);
    out
}

pub fn find<'a>(placed: &'a [Placed], id: &str) -> Option<&'a Placed> {
    placed.iter().find(|p| p.id == id)
}

/// Ids whose rectangle is under a given smallest width or height.
pub fn too_small(placed: &[Placed], min: &[(&str, i32, i32)]) -> Vec<String> {
    min.iter()
        .filter(|(id, w, h)| find(placed, id).is_some_and(|p| p.rect.w < *w || p.rect.h < *h))
        .map(|(id, _, _)| id.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn very_large_line_counts_fit_the_remaining_pixels() {
        let kids = [
            (Len::Lines(i32::MAX), Node::Widget("large".into())),
            (Len::Part(1), Node::Widget("rest".into())),
        ];
        assert_eq!(split(&kids, 4, 1), [3, 0]);
        assert_eq!(split(&kids, 4, i32::MAX), [0, 0]);
        let layout = parse("root = column large:2147483647l rest:1").unwrap();
        let actual = solve(&layout, Rect::new(0, 0, 2, 4), 1);
        assert_eq!(rect_of(&actual, "large"), Rect::new(0, 0, 2, 3));
        assert_eq!(rect_of(&actual, "rest"), Rect::new(0, 4, 2, 0));
    }

    #[test]
    fn large_gaps_keep_children_inside_tiny_frames() {
        let layout = parse("root = column top middle bottom
                            middle = row left centre right").unwrap();
        for (w, h) in [(0, 0), (1, 1), (2, 4), (5, 2)] {
            let frame = Rect::new(10, 20, w, h);
            for gap in [2, i32::MAX] {
                for part in solve(&layout, frame, gap) {
                    assert_eq!(part.rect.intersect(frame), part.rect, "{} at {w}x{h}, gap {gap}", part.id);
                }
            }
        }
    }

    fn rect_of(p: &[Placed], id: &str) -> Rect {
        find(p, id).unwrap_or_else(|| panic!("no {id}")).rect
    }

    fn apart(a: Rect, b: Rect) -> bool {
        a.w == 0 || a.h == 0 || b.w == 0 || b.h == 0 || a.intersect(b).w * a.intersect(b).h == 0
    }

    #[test]
    fn default_fits_every_frame() {
        let root = parse(DEFAULT).unwrap();
        for (w, h) in [(960, 540), (640, 480), (640, 360)] {
            let frame = Rect::new(0, 0, w, h);
            let p = solve(&root, frame, 2);
            for q in &p {
                assert_eq!(q.rect.intersect(frame), q.rect, "{} leaves {w}x{h}", q.id);
            }
            // Siblings of a row or column never overlap.
            for set in [
                &["world", "side"][..],
                &["status", "focus", "book", "chat"],
                &["threads", "lines", "composer"],
            ] {
                for (i, a) in set.iter().enumerate() {
                    for b in &set[i + 1..] {
                        assert!(apart(rect_of(&p, a), rect_of(&p, b)), "{a} meets {b} at {w}x{h}");
                    }
                }
            }
            // Sizes add up exactly.
            let (wd, sd) = (rect_of(&p, "world"), rect_of(&p, "side"));
            assert_eq!(wd.w + 2 + sd.w, w);
            let chat = rect_of(&p, "chat");
            assert_eq!(rect_of(&p, "status").h + 2 + rect_of(&p, "focus").h + 2
                + rect_of(&p, "book").h + 2 + chat.h, h);
            // The layers share the world; the pages share the stack.
            assert_eq!(rect_of(&p, "toasts"), wd);
            let page = find(&p, "journal").unwrap();
            assert_eq!(page.parent_tabs.as_deref(), Some("book"));
            assert_eq!(page.rect, rect_of(&p, "book"));
        }
    }

    #[test]
    fn world_takes_sixty_percent() {
        let p = solve(&parse(DEFAULT).unwrap(), Rect::new(0, 0, 960, 540), 2);
        let w = rect_of(&p, "world").w;
        assert!((w - 576).abs() <= 2, "world is {w}");
        assert_eq!(rect_of(&p, "side").x, w + 2);
    }

    #[test]
    fn moving_chat_changes_only_chat_and_book() {
        let frame = Rect::new(0, 0, 960, 540);
        let before = solve(&parse(DEFAULT).unwrap(), frame, 2);
        let moved = DEFAULT.replace("book:45 chat:55", "chat:55 book:45");
        assert_ne!(moved, DEFAULT);
        let after = solve(&parse(&moved).unwrap(), frame, 2);
        let own = ["chat", "book", "threads", "lines", "composer", "self", "things", "people",
            "requests", "journal"];
        for a in &after {
            let b = find(&before, &a.id).unwrap();
            if own.contains(&a.id.as_str()) {
                continue;
            }
            assert_eq!(a.rect, b.rect, "{} moved", a.id);
        }
        assert!(rect_of(&after, "chat").y < rect_of(&after, "book").y);
        assert_ne!(rect_of(&after, "chat"), rect_of(&before, "chat"));
        assert_ne!(rect_of(&after, "book"), rect_of(&before, "book"));
    }

    #[test]
    fn parse_errors_are_clear() {
        let err = |t: &str| parse(t).unwrap_err();
        assert!(err("a = row x y").contains("missing root"));
        assert!(err("root = blob x").contains("unknown kind"));
        assert!(err("root = row a:1 b:xyz").contains("bad length"));
        assert!(err("root = row a:-3 b").contains("bad length"));
        assert!(err("root = row a b\na = row root").contains("cycle"));
        assert!(err("root = row a b\nstray = row c d").contains("nothing uses it"));
        assert!(err("root = row a a").contains("used twice"));
        assert!(err("root = row a\nroot = row b").contains("defined twice"));
        assert!(err("root row a").contains("expected"));
    }

    #[test]
    fn small_frame_flags_chat() {
        let p = solve(&parse(DEFAULT).unwrap(), Rect::new(0, 0, 320, 200), 2);
        let c = find(&p, "chat").unwrap().rect;
        // Width alone: the chat is tall enough, too narrow.
        assert_eq!(too_small(&p, &[("chat", c.w + 1, c.h)]), vec!["chat".to_string()]);
        // Height alone: the chat is wide enough, too short.
        assert_eq!(too_small(&p, &[("chat", c.w, c.h + 1)]), vec!["chat".to_string()]);
        // Exactly its size is enough.
        assert!(too_small(&p, &[("chat", c.w, c.h)]).is_empty());
    }

    #[test]
    fn default_world_is_sixty_percent_of_the_frame() {
        for (w, h) in [(640, 480), (800, 600), (960, 540), (1280, 720)] {
            let p = solve(&parse(DEFAULT).unwrap(), Rect::new(0, 0, w, h), 0);
            let world = find(&p, "world").unwrap().rect;
            let side = find(&p, "side").unwrap().rect;
            assert!((world.w - w * 60 / 100).abs() <= 1, "{w}: world {}", world.w);
            assert_eq!(side.x, world.x + world.w);
            assert_eq!(side.x + side.w, w);
        }
    }

    #[test]
    fn the_docked_table_fits_every_frame_and_its_dock_is_fifteen_percent() {
        let root = parse(DOCKED).unwrap();
        for (w, h) in [(640, 480), (960, 540), (1280, 720), (640, 360)] {
            let frame = Rect::new(0, 0, w, h);
            for gap in [0, 2] {
                let p = solve(&root, frame, gap);
                for q in &p {
                    assert_eq!(q.rect.intersect(frame), q.rect, "{} leaves {w}x{h}", q.id);
                }
                for set in [&["main", "dock"][..], &["world", "side"], &["status", "focus", "book"], &["threads", "lines"]] {
                    for (i, a) in set.iter().enumerate() {
                        for b in &set[i + 1..] {
                            assert!(apart(rect_of(&p, a), rect_of(&p, b)), "{a} meets {b} at {w}x{h}");
                        }
                    }
                }
                let dock = rect_of(&p, "dock");
                assert_eq!((dock.x, dock.w, dock.y + dock.h), (0, w, h));
                if gap == 0 {
                    assert!((dock.h - h * 15 / 100).abs() <= 1, "{h}: dock {}", dock.h);
                    let (wd, sd) = (rect_of(&p, "world"), rect_of(&p, "side"));
                    assert_eq!((wd.w + sd.w, wd.h + dock.h, sd.h + dock.h), (w, h, h));
                    assert!((wd.w - w * 60 / 100).abs() <= 1);
                }
            }
        }
    }
}
