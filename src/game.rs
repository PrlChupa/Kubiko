//! Pure game rules: no rendering, no platform code.

use std::sync::OnceLock;

pub const N: usize = 8;
pub const COLORS: u8 = 6;

pub type Cells = &'static [(u8, u8)];

/// Saved games refer to shapes by index: only ever append.
pub const SHAPES: &[Cells] = &[
    &[(0, 0)],
    &[(0, 0), (1, 0)],
    &[(0, 0), (0, 1)],
    &[(0, 0), (1, 0), (2, 0)],
    &[(0, 0), (0, 1), (0, 2)],
    &[(0, 0), (1, 0), (0, 1)],
    &[(0, 0), (1, 0), (1, 1)],
    &[(0, 0), (0, 1), (1, 1)],
    &[(1, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (2, 0), (3, 0)],
    &[(0, 0), (0, 1), (0, 2), (0, 3)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
    &[(0, 0), (0, 1), (0, 2), (0, 3), (0, 4)],
    &[(0, 0), (1, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)],
    &[(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)],
    &[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2), (2, 2)],
    &[(0, 0), (1, 0), (2, 0), (1, 1)],
    &[(1, 0), (0, 1), (1, 1), (2, 1)],
    &[(0, 0), (0, 1), (0, 2), (1, 2)],
    &[(1, 0), (1, 1), (1, 2), (0, 2)],
    &[(1, 0), (2, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (1, 1), (2, 1)],
    &[(0, 0), (1, 0), (2, 0), (0, 1), (0, 2)],
    &[(0, 0), (1, 0), (2, 0), (2, 1), (2, 2)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1), (3, 1)],
    &[(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2), (0, 3), (1, 3)],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub shape: usize,
    /// 1..=COLORS
    pub color: u8,
}

impl Piece {
    pub fn cells(&self) -> Cells {
        SHAPES[self.shape]
    }

    /// Width and height in cells.
    pub fn size(&self) -> (usize, usize) {
        let w = self.cells().iter().map(|c| c.0).max().unwrap_or(0);
        let h = self.cells().iter().map(|c| c.1).max().unwrap_or(0);
        (w as usize + 1, h as usize + 1)
    }
}

/// Shapes that look alike share a family; a tray never repeats one.
const FAMILY: [u8; SHAPES.len()] = [
    0, // single
    1, 1, 1, 1, // short lines
    2, 2, 2, 2, // small corners
    9, 9, 9, 9, // long lines
    3, // square
    4, 4, // blocks 3x2
    10, // large square
    5, 5, // T
    6, 6, // L
    7, 7, // S
    8, 8, // large corners
    4, 4, // blocks 4x2
];

/// Occupancy bitboard: bit `y * 8 + x`.
pub type Mask = u64;

pub fn shape_mask(shape: usize, x: usize, y: usize) -> Option<Mask> {
    let mut m = 0;
    for &(dx, dy) in SHAPES[shape] {
        let (cx, cy) = (x + dx as usize, y + dy as usize);
        if cx >= N || cy >= N {
            return None;
        }
        m |= 1u64 << (cy * N + cx);
    }
    Some(m)
}

/// Bit `i` of the first value: row `i` is full. Same for columns in the second.
pub fn full_lines(m: Mask) -> (u8, u8) {
    let (mut rows, mut cols) = (0u8, 0u8);
    for i in 0..N {
        let row = 0xFFu64 << (i * N);
        let col = 0x0101_0101_0101_0101u64 << i;
        if m & row == row {
            rows |= 1 << i;
        }
        if m & col == col {
            cols |= 1 << i;
        }
    }
    (rows, cols)
}

fn clear_full(m: Mask) -> Mask {
    let (rows, cols) = full_lines(m);
    let mut kill = 0;
    for i in 0..N {
        if rows & (1 << i) != 0 {
            kill |= 0xFFu64 << (i * N);
        }
        if cols & (1 << i) != 0 {
            kill |= 0x0101_0101_0101_0101u64 << i;
        }
    }
    m & !kill
}

pub fn fits_anywhere(m: Mask, shape: usize) -> bool {
    (0..N).any(|y| (0..N).any(|x| shape_mask(shape, x, y).is_some_and(|s| s & m == 0)))
}

/// Every board mask each shape can occupy.
fn placements(shape: usize) -> &'static [Mask] {
    static ALL: OnceLock<Vec<Vec<Mask>>> = OnceLock::new();
    &ALL.get_or_init(|| {
        (0..SHAPES.len())
            .map(|s| (0..N * N).filter_map(|i| shape_mask(s, i % N, i / N)).collect())
            .collect()
    })[shape]
}

/// True if no choice of order and places can ever leave one of these shapes
/// without room.
pub fn safe(m: Mask, shapes: &[usize]) -> bool {
    if !shapes.iter().all(|&s| placements(s).iter().any(|p| p & m == 0)) {
        return false;
    }
    if shapes.len() < 2 {
        return true;
    }
    (0..shapes.len()).all(|i| {
        if shapes[..i].contains(&shapes[i]) {
            return true;
        }
        let mut rest = [0usize; 2];
        let others = shapes.iter().enumerate().filter(|&(j, _)| j != i);
        for (slot, (_, &s)) in rest.iter_mut().zip(others) {
            *slot = s;
        }
        placements(shapes[i])
            .iter()
            .filter(|&&p| p & m == 0)
            .all(|&p| safe(clear_full(m | p), &rest[..shapes.len() - 1]))
    })
}

/// Worth of finishing this many lines with one piece. Several at once count
/// for far more than the same lines one by one; a lone line earns nothing extra.
fn reward(lines: u32) -> i32 {
    [0, 0, 30, 140, 200, 240][lines.min(5) as usize]
}

/// How pleasant a board is to continue on: empty and without ragged edges.
fn tidiness(m: Mask) -> i32 {
    const LEFT: Mask = 0x7F7F_7F7F_7F7F_7F7F;
    let across = ((m ^ (m >> 1)) & LEFT).count_ones();
    let down = ((m ^ (m >> 8)) & (Mask::MAX >> 8)).count_ones();
    -2 * m.count_ones() as i32 - 3 * (across + down) as i32
}

/// The best clear a single large piece could make here next.
fn promise(m: Mask) -> i32 {
    const LARGE: [usize; 7] = [11, 12, 14, 15, 16, 25, 26];
    LARGE
        .iter()
        .flat_map(|&s| placements(s))
        .filter(|&&p| p & m == 0)
        .map(|&p| {
            let (rows, cols) = full_lines(m | p);
            reward(rows.count_ones() + cols.count_ones())
        })
        .max()
        .unwrap_or(0)
}

/// A partly planned tray.
#[derive(Clone, Copy)]
struct Plan {
    shapes: [usize; 3],
    board: Mask,
    /// Reward collected so far, and the estimate used for ranking.
    earned: i32,
    rank: i32,
}

#[derive(Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.0.max(1);
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, n: u32) -> u32 {
        ((self.next() >> 32) % n as u64) as u32
    }
}

pub struct Move {
    pub placed: Vec<(usize, usize)>,
    /// Cleared cells with the color they had.
    pub cleared: Vec<(usize, usize, u8)>,
    pub lines: u32,
    pub combo: u32,
    pub gained: u32,
    pub perfect: bool,
    pub dealt: bool,
}

/// Tuned with the `rhythm` test below.
const BEAM: usize = 24;
const BULK: i32 = 6;
const LUCK: u32 = 30;
const SEEN: i32 = 12;

#[derive(Clone)]
pub struct Game {
    pub board: [[u8; N]; N],
    pub tray: [Option<Piece>; 3],
    pub score: u32,
    pub combo: u32,
    /// Moves since the last cleared line; the combo survives four misses, long
    /// enough to build up for the next big clear.
    pub misses: u32,
    pub rng: Rng,
    /// Recently dealt shapes, so the next trays look different. Not saved.
    recent: Vec<usize>,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut g = Game {
            board: [[0; N]; N],
            tray: [None; 3],
            score: 0,
            combo: 0,
            misses: 0,
            rng: Rng(seed | 1),
            recent: Vec::new(),
        };
        g.deal();
        g
    }

    pub fn mask(&self) -> Mask {
        let mut m = 0;
        for y in 0..N {
            for x in 0..N {
                if self.board[y][x] != 0 {
                    m |= 1u64 << (y * N + x);
                }
            }
        }
        m
    }

    pub fn can_place(&self, piece: Piece, x: usize, y: usize) -> bool {
        shape_mask(piece.shape, x, y).is_some_and(|s| s & self.mask() == 0)
    }

    /// Rows and columns that would be completed by dropping `piece` here.
    pub fn preview(&self, piece: Piece, x: usize, y: usize) -> (u8, u8) {
        match shape_mask(piece.shape, x, y) {
            Some(s) if s & self.mask() == 0 => full_lines(self.mask() | s),
            _ => (0, 0),
        }
    }

    pub fn place(&mut self, slot: usize, x: usize, y: usize) -> Option<Move> {
        let piece = (*self.tray.get(slot)?)?;
        if !self.can_place(piece, x, y) {
            return None;
        }
        let mut placed = Vec::new();
        for &(dx, dy) in piece.cells() {
            let (cx, cy) = (x + dx as usize, y + dy as usize);
            self.board[cy][cx] = piece.color;
            placed.push((cx, cy));
        }
        self.tray[slot] = None;

        let (rows, cols) = full_lines(self.mask());
        let lines = rows.count_ones() + cols.count_ones();
        let mut cleared = Vec::new();
        for cy in 0..N {
            for cx in 0..N {
                if rows & (1 << cy) != 0 || cols & (1 << cx) != 0 {
                    cleared.push((cx, cy, self.board[cy][cx]));
                    self.board[cy][cx] = 0;
                }
            }
        }

        let mut gained = placed.len() as u32;
        let perfect = lines > 0 && self.mask() == 0;
        if lines > 0 {
            self.combo += 1;
            self.misses = 0;
            gained += 10 * lines * lines + 10 * (self.combo - 1) * lines;
            if perfect {
                gained += 300;
            }
        } else {
            self.misses += 1;
            if self.misses >= 5 {
                self.combo = 0;
            }
        }
        self.score = self.score.saturating_add(gained);

        let dealt = self.tray.iter().all(Option::is_none);
        if dealt {
            self.deal();
        }
        Some(Move {
            placed,
            cleared,
            lines,
            combo: self.combo,
            gained,
            perfect,
            dealt,
        })
    }

    pub fn has_move(&self) -> bool {
        let m = self.mask();
        self.tray.iter().flatten().any(|p| fits_anywhere(m, p.shape))
    }

    pub fn deal(&mut self) {
        let board = self.mask();
        let shapes = self.choose(board);
        let mut colors: [u8; COLORS as usize] = [1, 2, 3, 4, 5, 6];
        for (i, (slot, &shape)) in self.tray.iter_mut().zip(shapes.iter()).enumerate() {
            // Three different colors.
            let j = i + self.rng.below((colors.len() - i) as u32) as usize;
            colors.swap(i, j);
            *slot = Some(Piece { shape, color: colors[i] });
        }
        self.recent.extend(shapes);
        let extra = self.recent.len().saturating_sub(6);
        self.recent.drain(..extra);
    }

    /// Three shapes that are *safe*: whatever order and places the player
    /// picks, the rest still fit. So nothing ever has to be swapped or rescued.
    ///
    /// Among safe trays it prefers large pieces that together wipe out several
    /// lines at once, or prepare that for the next tray.
    fn choose(&mut self, board: Mask) -> [usize; 3] {
        for bulk in [BULK, 0, -8] {
            for plan in self.plan(board, bulk) {
                if safe(board, &plan.shapes) {
                    return self.shuffled(plan.shapes);
                }
            }
        }
        // A crowded board: the smallest safe shapes, repeating one only if forced.
        let mut order: Vec<usize> = (0..SHAPES.len()).collect();
        for i in (1..order.len()).rev() {
            let j = self.rng.below(i as u32 + 1) as usize;
            order.swap(i, j);
        }
        order.sort_by_key(|&s| SHAPES[s].len());
        let mut tray = [0usize; 3]; // single cells are always safe
        let mut chosen = 0;
        for &shape in &order {
            let mut trial = tray;
            trial[chosen] = shape;
            // All three together: the singles still to be replaced count too.
            if shape != 0 && safe(board, &trial) {
                tray = trial;
                chosen += 1;
                if chosen == 3 {
                    break;
                }
            }
        }
        tray
    }

    /// Plan whole trays: play three pieces of different families in a row in
    /// the best places, keeping the most promising lines of play (beam search).
    /// `bulk` is the bonus per cell of a piece. Best trays come first.
    fn plan(&mut self, board: Mask, bulk: i32) -> Vec<Plan> {
        // Luck and recent trays shift each shape's appeal, so games differ.
        let appeal: Vec<i32> = (0..SHAPES.len())
            .map(|s| {
                let seen = self.recent.iter().filter(|&&r| r == s).count() as i32;
                bulk * SHAPES[s].len() as i32 + self.rng.below(LUCK) as i32 - SEEN * seen
            })
            .collect();
        let mut beam = vec![Plan { shapes: [0; 3], board, earned: 0, rank: 0 }];
        for n in 0..3 {
            let mut next = Vec::with_capacity(beam.len() * SHAPES.len());
            for plan in &beam {
                for shape in 0..SHAPES.len() {
                    if plan.shapes[..n].iter().any(|&s| FAMILY[s] == FAMILY[shape]) {
                        continue;
                    }
                    let best = placements(shape)
                        .iter()
                        .filter(|&&p| p & plan.board == 0)
                        .map(|&p| {
                            let full = plan.board | p;
                            let (rows, cols) = full_lines(full);
                            let after = clear_full(full);
                            let gain = reward(rows.count_ones() + cols.count_ones());
                            (gain + tidiness(after), gain, after)
                        })
                        .max_by_key(|b| b.0);
                    let Some((_, gain, after)) = best else { continue };
                    let mut shapes = plan.shapes;
                    shapes[n] = shape;
                    let earned = plan.earned + gain + appeal[shape];
                    let rank = earned + tidiness(after);
                    next.push(Plan { shapes, board: after, earned, rank });
                }
            }
            // Look further ahead for the best few only.
            next.sort_unstable_by_key(|p| -p.rank);
            next.truncate(BEAM * 3);
            for p in &mut next {
                p.rank += promise(p.board) * 3 / 5;
            }
            next.sort_unstable_by_key(|p| -p.rank);
            next.truncate(BEAM);
            beam = next;
        }
        beam
    }

    /// The order to play is the player's to find.
    fn shuffled(&mut self, mut shapes: [usize; 3]) -> [usize; 3] {
        for i in (1..3).rev() {
            let j = self.rng.below(i as u32 + 1) as usize;
            shapes.swap(i, j);
        }
        shapes
    }

    pub fn serialize(&self) -> String {
        let board: String = self
            .board
            .iter()
            .flatten()
            .map(|&c| char::from(b'0' + c))
            .collect();
        let tray: Vec<String> = self
            .tray
            .iter()
            .map(|p| match p {
                Some(p) => format!("{}:{}", p.shape, p.color),
                None => "-".into(),
            })
            .collect();
        format!(
            "{board};{};{};{};{};{}",
            tray.join(","),
            self.score,
            self.combo,
            self.misses,
            self.rng.0
        )
    }

    pub fn deserialize(s: &str) -> Option<Self> {
        let f: Vec<&str> = s.split(';').collect();
        // Version 0.2 also stored two rescue counters before the random state.
        if !matches!(f.len(), 6 | 8) || f[0].len() != N * N {
            return None;
        }
        let mut board = [[0; N]; N];
        for (i, b) in f[0].bytes().enumerate() {
            let c = b.checked_sub(b'0').filter(|&c| c <= COLORS)?;
            board[i / N][i % N] = c;
        }
        let mut tray = [None; 3];
        for (slot, item) in tray.iter_mut().zip(f[1].split(',')) {
            if item == "-" {
                continue;
            }
            let (shape, color) = item.split_once(':')?;
            let shape: usize = shape.parse().ok().filter(|&s| s < SHAPES.len())?;
            let color: u8 = color.parse().ok().filter(|c| (1..=COLORS).contains(c))?;
            *slot = Some(Piece { shape, color });
        }
        if tray.iter().all(Option::is_none) {
            return None;
        }
        let mut game = Game {
            board,
            tray,
            score: f[2].parse().ok()?,
            combo: f[3].parse().ok()?,
            misses: f[4].parse().ok()?,
            rng: Rng(f[f.len() - 1].parse().ok()?),
            recent: Vec::new(),
        };
        // A tray saved by an older version may not be safe: deal it afresh,
        // once, while loading.
        let shapes: Vec<usize> = game.tray.iter().flatten().map(|p| p.shape).collect();
        if !safe(game.mask(), &shapes) {
            game.deal();
        }
        Some(game)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_row_is_cleared_and_scored() {
        let mut g = Game::new(1);
        g.board = [[0; N]; N];
        g.board[0] = [1, 1, 1, 1, 1, 1, 1, 0];
        g.tray = [Some(Piece { shape: 0, color: 2 }), None, None];
        let mv = g.place(0, 7, 0).unwrap();
        assert_eq!(mv.lines, 1);
        assert_eq!(mv.cleared.len(), N);
        assert!(mv.perfect);
        assert_eq!(g.score, 1 + 10 + 300);
    }

    #[test]
    fn occupied_and_outside_are_rejected() {
        let mut g = Game::new(1);
        g.board = [[0; N]; N];
        g.tray[0] = Some(Piece { shape: 1, color: 1 });
        assert!(g.place(0, 7, 0).is_none());
        g.board[0][0] = 1;
        assert!(g.place(0, 0, 0).is_none());
    }

    #[test]
    fn every_fresh_deal_is_safe() {
        let mut g = Game::new(7);
        let mut rng = Rng(99);
        for _ in 0..300 {
            g.board = [[0; N]; N];
            for y in 0..N {
                for x in 0..N {
                    if rng.below(100) < 60 {
                        g.board[y][x] = 1;
                    }
                }
                g.board[y][rng.below(N as u32) as usize] = 0;
            }
            for x in 0..N {
                g.board[rng.below(N as u32) as usize][x] = 0;
            }
            g.deal();
            let shapes: Vec<usize> = g.tray.iter().flatten().map(|p| p.shape).collect();
            assert!(safe(g.mask(), &shapes));
        }
    }

    #[test]
    fn a_new_game_starts_empty_with_three_different_pieces() {
        for seed in 1..200 {
            let g = Game::new(seed);
            assert_eq!(g.mask(), 0);
            let t: Vec<Piece> = g.tray.iter().flatten().copied().collect();
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                assert_ne!(FAMILY[t[a].shape], FAMILY[t[b].shape]);
                assert_ne!(t[a].color, t[b].color);
            }
        }
    }

    #[test]
    fn save_round_trip() {
        let g = Game::new(1234);
        let back = Game::deserialize(&g.serialize()).unwrap();
        assert_eq!(back.tray, g.tray);
        assert_eq!(back.board, g.board);
        assert!(Game::deserialize("garbage").is_none());
    }

    #[test]
    fn old_saves_still_load() {
        let board = "0".repeat(N * N);
        let g = Game::deserialize(&format!("{board};1:1,-,-;50;2;0;3;4;99")).unwrap();
        assert_eq!((g.score, g.combo, g.rng.0), (50, 2, 99));
    }

    #[test]
    fn an_unsafe_tray_from_an_old_save_is_dealt_again() {
        // Only scattered single holes: the big square cannot fit.
        let board: String = (0..N * N).map(|i| if i % N == i / N { '0' } else { '1' }).collect();
        let g = Game::deserialize(&format!("{board};16:1,-,-;0;0;0;5")).unwrap();
        assert!(g.has_move());
    }

    #[test]
    fn however_it_is_played_no_piece_is_ever_left_without_room() {
        let (mut trays, mut repeated, mut filled) = (0u32, 0u32, 0u32);
        for seed in 1..=40u64 {
            let mut g = Game::new(seed);
            let mut rng = Rng(seed ^ 0xABCD);
            for _ in 0..1000 {
                let mut options = Vec::new();
                for slot in 0..3 {
                    let Some(p) = g.tray[slot] else { continue };
                    let before = options.len();
                    for i in 0..N * N {
                        if g.can_place(p, i % N, i / N) {
                            options.push((slot, i % N, i / N));
                        }
                    }
                    assert!(options.len() > before, "a piece has no room left");
                }
                let c = options[rng.below(options.len() as u32) as usize];
                if g.place(c.0, c.1, c.2).unwrap().dealt {
                    let t: Vec<usize> = g.tray.iter().flatten().map(|p| p.shape).collect();
                    trays += 1;
                    repeated += u32::from(t[0] == t[1] || t[0] == t[2] || t[1] == t[2]);
                }
                filled += g.mask().count_ones();
            }
        }
        println!("random taps: {repeated} of {trays} trays repeat a shape, {} cells", filled / 40_000);
    }

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Player {
        /// Thinks the whole tray through.
        Thoughtful,
        /// Takes the biggest clear of the moment, else stays tidy.
        Greedy,
        Random,
    }

    #[derive(Debug, Default)]
    struct Stats {
        /// Moves by number of lines cleared at once (last entry: 5 or more).
        lines: [u32; 6],
        filled: u32,
        moves: u32,
        cells: u32,
        repeats: u32,
        slowest_ms: u128,
    }

    /// Best first move for the remaining tray, looking at every order.
    fn think(m: Mask, tray: &[(usize, usize)], depth: usize) -> (i32, usize, Mask) {
        let mut options = Vec::new();
        for &(slot, shape) in tray {
            for &p in placements(shape).iter().filter(|&&p| p & m == 0) {
                let (r, c) = full_lines(m | p);
                let after = clear_full(m | p);
                let gain = reward(r.count_ones() + c.count_ones());
                options.push((gain + tidiness(after), gain, slot, p, after));
            }
        }
        options.sort_unstable_by_key(|o| -o.0);
        options.truncate(if depth == 0 { 40 } else { 12 });
        let mut best = (i32::MIN, 0, 0);
        for (_, gain, slot, p, after) in options {
            let rest: Vec<_> = tray.iter().copied().filter(|t| t.0 != slot).collect();
            let value = gain
                + if rest.is_empty() {
                    tidiness(after) + promise(after) * 3 / 5
                } else {
                    think(after, &rest, depth + 1).0
                };
            if value > best.0 {
                best = (value, slot, p);
            }
        }
        best
    }

    fn rhythm(player: Player, games: u64, moves: u32) -> Stats {
        let mut st = Stats::default();
        for seed in 1..=games {
            let mut g = Game::new(seed);
            let mut rng = Rng(seed ^ 0xABCD);
            for _ in 0..moves {
                let tray: Vec<(usize, usize)> =
                    (0..3).filter_map(|i| g.tray[i].map(|p| (i, p.shape))).collect();
                let m = g.mask();
                let (slot, spot) = match player {
                    Player::Thoughtful => {
                        let (_, slot, p) = think(m, &tray, 0);
                        (slot, p)
                    }
                    _ => {
                        let mut options = Vec::new();
                        for &(slot, shape) in &tray {
                            for &p in placements(shape).iter().filter(|&&p| p & m == 0) {
                                let (r, c) = full_lines(m | p);
                                let lines = (r.count_ones() + c.count_ones()) as i32;
                                options.push((lines * 1000 + tidiness(clear_full(m | p)), slot, p));
                            }
                        }
                        let o = if player == Player::Greedy {
                            *options.iter().max().unwrap()
                        } else {
                            options[rng.below(options.len() as u32) as usize]
                        };
                        (o.1, o.2)
                    }
                };
                let shape = g.tray[slot].unwrap().shape;
                let at = (0..N * N).find(|i| shape_mask(shape, i % N, i / N) == Some(spot)).unwrap();
                let start = std::time::Instant::now();
                let mv = g.place(slot, at % N, at / N).unwrap();
                st.slowest_ms = st.slowest_ms.max(start.elapsed().as_millis());
                st.lines[mv.lines.min(5) as usize] += 1;
                st.filled += g.mask().count_ones();
                st.moves += 1;
                st.cells += SHAPES[shape].len() as u32;
                if mv.dealt {
                    let t: Vec<usize> = g.tray.iter().flatten().map(|p| p.shape).collect();
                    st.repeats += u32::from(t[0] == t[1] || t[0] == t[2] || t[1] == t[2]);
                }
            }
        }
        st
    }

    fn report(player: Player, st: &Stats) {
        let pct = |n: u32| n as f32 * 100.0 / st.moves as f32;
        println!(
            "{player:?}: 1 line {:.0}%, 2 {:.0}%, 3 {:.0}%, 4 {:.0}%, 5+ {:.0}% of moves; board {} cells, piece {:.1}, repeats {}, slowest {} ms",
            pct(st.lines[1]), pct(st.lines[2]), pct(st.lines[3]), pct(st.lines[4]), pct(st.lines[5]),
            st.filled / st.moves, st.cells as f32 / st.moves as f32, st.repeats, st.slowest_ms,
        );
    }

    #[test]
    fn a_thoughtful_player_clears_many_lines_at_once_on_an_open_board() {
        let st = rhythm(Player::Thoughtful, 10, 300);
        report(Player::Thoughtful, &st);
        let massive: u32 = st.lines[3..].iter().sum();
        assert!(massive * 100 >= st.moves * 12);
        assert!(st.filled / st.moves <= 14);
        assert_eq!(st.repeats, 0);
    }

    #[test]
    fn a_greedy_player_keeps_the_board_open_too() {
        let st = rhythm(Player::Greedy, 10, 600);
        report(Player::Greedy, &st);
        assert!(st.filled / st.moves <= 14);
        assert_eq!(st.repeats, 0);
    }

    #[test]
    fn random_taps_never_get_stuck() {
        report(Player::Random, &rhythm(Player::Random, 10, 600));
    }
}
