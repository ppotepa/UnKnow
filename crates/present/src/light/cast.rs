//! The light a source casts tile by tile (decision 344): which tiles within its reach it lights
//! fully, in penumbra, or not at all. Symmetric shadowcasting over the four quadrants round the
//! source, with slopes kept as `(num, den)` pairs (`den > 0`) and compared by cross-multiplication.
//! Integers only: the same blockers give the same grid on every machine.

/// What one source lights around its tile: 0 in shadow, 1 in penumbra, 2 fully lit. The grid
/// covers the square of `reach` tiles round the origin; outside it nothing is lit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    origin: (i32, i32),
    reach: i32,
    side: i32,
    lit: Vec<u8>,
}

impl Grid {
    /// The light on the tile (tx, ty): 0 in shadow, 1 in penumbra, 2 fully lit; 0 outside the square.
    pub fn lit(&self, tx: i32, ty: i32) -> u8 {
        let gx = tx - self.origin.0 + self.reach;
        let gy = ty - self.origin.1 + self.reach;
        if gx < 0 || gy < 0 || gx >= self.side || gy >= self.side {
            return 0;
        }
        self.lit[(gy * self.side + gx) as usize]
    }

    /// The tile the source stands on.
    pub fn origin(&self) -> (i32, i32) {
        self.origin
    }

    /// How far the grid reaches, in tiles.
    pub fn reach(&self) -> i32 {
        self.reach
    }
}

/// The lit grid of a source on the tile `origin`, reaching `reach` tiles. `blocks(x, y)` says
/// whether a tile stops light. A blocking tile is lit on its face (value 2) but hides the tiles
/// behind it; the origin is lit; tiles beyond the reach are not in the grid. Then the penumbra:
/// an unlit, non-blocking tile inside the circle that touches a fully lit, non-blocking tile becomes
/// 1: the lit face of a wall casts no penumbra behind it.
pub fn lit_grid(origin: (i32, i32), reach: i32, blocks: impl Fn(i32, i32) -> bool) -> Grid {
    let reach = reach.max(0);
    let side = 2 * reach + 1;
    let mut caster = Caster { origin, reach, side, lit: vec![0; (side * side) as usize], blocks: &blocks };
    caster.light(0, 0);
    for q in Quadrant::ALL {
        caster.scan(q, Row { depth: 1, start: (-1, 1), end: (1, 1) });
    }
    let mut lit = caster.lit;
    // Only lit ground that does not block light makes penumbra: a lit wall face casts no glow.
    let open: Vec<u8> = lit
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let (gx, gy) = ((i as i32) % side, (i as i32) / side);
            if v == 2 && !blocks(origin.0 + gx - reach, origin.1 + gy - reach) {
                2
            } else {
                0
            }
        })
        .collect();
    for gy in 0..side {
        for gx in 0..side {
            let i = (gy * side + gx) as usize;
            let (dx, dy) = (gx - reach, gy - reach);
            if lit[i] == 0 && in_circle(dx, dy, reach) && !blocks(origin.0 + dx, origin.1 + dy) && touches_lit(&open, side, gx, gy) {
                lit[i] = 1;
            }
        }
    }
    Grid { origin, reach, side, lit }
}

/// The four quadrants round the source; each one is scanned outwards row by row.
#[derive(Clone, Copy)]
enum Quadrant {
    North,
    South,
    East,
    West,
}

impl Quadrant {
    const ALL: [Quadrant; 4] = [Quadrant::North, Quadrant::South, Quadrant::East, Quadrant::West];

    /// The offset from the origin of the tile `depth` rows out and `col` across in this quadrant.
    fn offset(self, depth: i32, col: i32) -> (i32, i32) {
        match self {
            Quadrant::North => (col, -depth),
            Quadrant::South => (col, depth),
            Quadrant::East => (depth, col),
            Quadrant::West => (-depth, col),
        }
    }
}

/// One row of a scan: its depth, and the slopes its tiles lie between, as `(num, den)`.
#[derive(Clone, Copy)]
struct Row {
    depth: i32,
    start: (i64, i64),
    end: (i64, i64),
}

/// The state of one grid under construction.
struct Caster<'a, F: Fn(i32, i32) -> bool> {
    origin: (i32, i32),
    reach: i32,
    side: i32,
    lit: Vec<u8>,
    blocks: &'a F,
}

impl<F: Fn(i32, i32) -> bool> Caster<'_, F> {
    /// Marks the tile at the offset (dx, dy) from the origin as fully lit, if it lies in the circle.
    fn light(&mut self, dx: i32, dy: i32) {
        if in_circle(dx, dy, self.reach) {
            let i = (dy + self.reach) * self.side + dx + self.reach;
            self.lit[i as usize] = 2;
        }
    }

    /// Whether the tile `depth` rows out and `col` across in `q` blocks light.
    fn wall(&self, q: Quadrant, depth: i32, col: i32) -> bool {
        let (dx, dy) = q.offset(depth, col);
        (self.blocks)(self.origin.0 + dx, self.origin.1 + dy)
    }

    /// Scans one row of a quadrant, and the rows beyond it that the gaps between walls reach. A
    /// wall is lit on its face whenever it is met. A floor tile is lit when its centre lies between
    /// the row's slopes, which makes the cast symmetric: a floor tile sees another exactly when
    /// that one sees it.
    fn scan(&mut self, q: Quadrant, mut row: Row) {
        if row.depth > self.reach {
            return;
        }
        let d = i64::from(row.depth);
        let first = round_up(d * row.start.0, row.start.1);
        let last = round_down(d * row.end.0, row.end.1);
        // Whether the previous tile was a wall; None before the first tile.
        let mut prev: Option<bool> = None;
        for col in first..=last {
            let col = col as i32;
            let wall = self.wall(q, row.depth, col);
            if wall || symmetric(&row, col) {
                let (dx, dy) = q.offset(row.depth, col);
                self.light(dx, dy);
            }
            match prev {
                // A gap opens: the slopes of the row begin at its left edge.
                Some(true) if !wall => row.start = edge(row.depth, col),
                // A wall closes a gap: the gap so far is scanned one row further out.
                Some(false) if wall => self.scan(q, Row { depth: row.depth + 1, start: row.start, end: edge(row.depth, col) }),
                _ => {}
            }
            prev = Some(wall);
        }
        if prev == Some(false) {
            self.scan(q, Row { depth: row.depth + 1, ..row });
        }
    }
}

/// Whether the offset (dx, dy) lies in the circle of `reach`.
fn in_circle(dx: i32, dy: i32, reach: i32) -> bool {
    let (dx, dy, r) = (i64::from(dx), i64::from(dy), i64::from(reach));
    dx * dx + dy * dy <= r * r
}

/// Whether a tile of the grid square touches (among its eight neighbours) a fully lit tile of
/// `open`: the grid as it stood before the penumbra, with the blocking tiles set to 0.
fn touches_lit(open: &[u8], side: i32, gx: i32, gy: i32) -> bool {
    (-1..=1).any(|ny| {
        (-1..=1).any(|nx| {
            let (x, y) = (gx + nx, gy + ny);
            x >= 0 && y >= 0 && x < side && y < side && open[(y * side + x) as usize] == 2
        })
    })
}

/// Whether the tile at `col` lies between the slopes of `row`, so that its centre is seen from
/// the source along the row's middle.
fn symmetric(row: &Row, col: i32) -> bool {
    let (c, d) = (i64::from(col), i64::from(row.depth));
    c * row.start.1 >= d * row.start.0 && c * row.end.1 <= d * row.end.0
}

/// The slope of the edge between the columns `col - 1` and `col` at `depth`: (2 col - 1) / (2 depth).
fn edge(depth: i32, col: i32) -> (i64, i64) {
    (2 * i64::from(col) - 1, 2 * i64::from(depth))
}

/// n / d rounded to the nearest whole number, halves up: floor(n / d + 1/2). `d > 0`.
fn round_up(n: i64, d: i64) -> i64 {
    (2 * n + d).div_euclid(2 * d)
}

/// n / d rounded to the nearest whole number, halves down: ceil(n / d - 1/2). `d > 0`.
fn round_down(n: i64, d: i64) -> i64 {
    -((d - 2 * n).div_euclid(2 * d))
}
