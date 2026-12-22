//! Pure game rules: no rendering, no platform code.

use std::sync::OnceLock;

pub const N: usize = 8;
pub const COLORS: u8 = 6;

pub type Cells = &'static [(u8, u8)];

/// (cells, weight when the board is open, weight when the board is crowded)
pub const SHAPES: &[(Cells, u32, u32)] = &[
    (&[(0, 0)], 2, 9),
    (&[(0, 0), (1, 0)], 4, 10),
    (&[(0, 0), (0, 1)], 4, 10),
    (&[(0, 0), (1, 0), (2, 0)], 6, 8),
    (&[(0, 0), (0, 1), (0, 2)], 6, 8),
    (&[(0, 0), (1, 0), (0, 1)], 5, 8),
    (&[(0, 0), (1, 0), (1, 1)], 5, 8),
    (&[(0, 0), (0, 1), (1, 1)], 5, 8),
    (&[(1, 0), (0, 1), (1, 1)], 5, 8),
    (&[(0, 0), (1, 0), (2, 0), (3, 0)], 6, 3),
    (&[(0, 0), (0, 1), (0, 2), (0, 3)], 6, 3),
    (&[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)], 4, 1),
    (&[(0, 0), (0, 1), (0, 2), (0, 3), (0, 4)], 4, 1),
    (&[(0, 0), (1, 0), (0, 1), (1, 1)], 8, 5),
    (&[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)], 5, 1),
    (&[(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)], 5, 1),
    (&[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2), (2, 2)], 3, 0),
    (&[(0, 0), (1, 0), (2, 0), (1, 1)], 3, 2),
    (&[(1, 0), (0, 1), (1, 1), (2, 1)], 3, 2),
    (&[(0, 0), (0, 1), (0, 2), (1, 2)], 3, 2),
    (&[(1, 0), (1, 1), (1, 2), (0, 2)], 3, 2),
    (&[(1, 0), (2, 0), (0, 1), (1, 1)], 2, 2),
    (&[(0, 0), (1, 0), (1, 1), (2, 1)], 2, 2),
    (&[(0, 0), (1, 0), (2, 0), (0, 1), (0, 2)], 2, 1),
    (&[(0, 0), (1, 0), (2, 0), (2, 1), (2, 2)], 2, 1),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub shape: usize,
    /// 1..=COLORS
    pub color: u8,
}

impl Piece {
    pub fn cells(&self) -> Cells {
        SHAPES[self.shape].0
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
    1, 1, 1, 1, // long lines
    3, // square
    4, 4, 4, // large blocks
    5, 5, // T
    6, 6, // L
    7, 7, // S
    8, 8, // large corners
];

/// Occupancy bitboard: bit `y * 8 + x`.
pub type Mask = u64;

pub fn shape_mask(shape: usize, x: usize, y: usize) -> Option<Mask> {
    let mut m = 0;
    for &(dx, dy) in SHAPES[shape].0 {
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

/// The most useful place for a shape: (lines cleared, how full it leaves the
/// lines it touches, board afterwards).
fn best_spot(m: Mask, shape: usize) -> Option<(u32, u32, Mask)> {
    (0..N * N)
        .filter_map(|i| shape_mask(shape, i % N, i / N).filter(|s| s & m == 0))
        .map(|s| {
            let full = m | s;
            let (rows, cols) = full_lines(full);
            let mut packing = 0;
            for i in 0..N {
                for line in [0xFFu64 << (i * N), 0x0101_0101_0101_0101u64 << i] {
                    if s & line != 0 {
                        let filled = (full & line).count_ones();
                        packing += filled * filled;
                    }
                }
            }
            // Per placed cell, or the biggest shape would always look best.
            let packing = packing * 8 / s.count_ones();
            (rows.count_ones() + cols.count_ones(), packing, clear_full(full))
        })
        .max_by_key(|p| (p.0, p.1))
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

#[derive(Clone)]
pub struct Game {
    pub board: [[u8; N]; N],
    pub tray: [Option<Piece>; 3],
    pub score: u32,
    pub combo: u32,
    /// Moves since the last cleared line; the combo survives two misses.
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
            if self.misses >= 3 {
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
    /// Among safe trays it prefers ones planned to clear lines, with shapes
    /// from different families.
    fn choose(&mut self, board: Mask) -> [usize; 3] {
        const ATTEMPTS: u32 = 120;
        for attempt in 0..ATTEMPTS {
            // Early tries aim for combos; later ones settle for smaller pieces.
            let shapes = self.plan(board, attempt * 100 / ATTEMPTS);
            if let Some(shapes) = shapes.filter(|s| safe(board, s)) {
                return shapes;
            }
        }
        // A crowded board: the smallest safe shapes, repeating one only if forced.
        let mut order: Vec<usize> = (0..SHAPES.len()).collect();
        for i in (1..order.len()).rev() {
            let j = self.rng.below(i as u32 + 1) as usize;
            order.swap(i, j);
        }
        order.sort_by_key(|&s| SHAPES[s].0.len());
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

    /// Pick shapes one after another, each planned on the board the previous
    /// one leaves behind: one that can finish a line there if possible,
    /// otherwise one that brings lines closest to full.
    fn plan(&mut self, mut board: Mask, caution: u32) -> Option<[usize; 3]> {
        let mut shapes = [0usize; 3];
        for n in 0..3 {
            let plans: Vec<Option<(u32, u32, Mask)>> =
                (0..SHAPES.len()).map(|shape| best_spot(board, shape)).collect();
            let can_clear = plans.iter().flatten().any(|p| p.0 > 0);
            let top = plans.iter().flatten().map(|p| p.1).max().unwrap_or(0);
            let small = self.rng.below(100) < caution;
            let weights: Vec<u32> = plans
                .iter()
                .enumerate()
                .map(|(shape, plan)| {
                    let Some((lines, packing, _)) = *plan else { return 0 };
                    if shapes[..n].iter().any(|&s| FAMILY[s] == FAMILY[shape]) {
                        return 0;
                    }
                    let size = SHAPES[shape].0.len() as u32;
                    let fit = if small { (10 - size).pow(2) } else { size.min(6).pow(2) };
                    let weight = if can_clear {
                        lines * lines * fit * 40
                    } else if packing * 10 >= top * 7 {
                        fit * 4
                    } else {
                        0
                    };
                    let seen = self.recent.iter().filter(|&&s| s == shape).count() as u32;
                    weight.div_ceil(1 + 4 * seen)
                })
                .collect();
            if weights.iter().all(|&w| w == 0) {
                return None;
            }
            shapes[n] = self.pick(&weights);
            board = plans[shapes[n]]?.2;
        }
        // Shuffle so the order to play is the player's to find.
        for i in (1..3).rev() {
            let j = self.rng.below(i as u32 + 1) as usize;
            shapes.swap(i, j);
        }
        Some(shapes)
    }

    fn pick(&mut self, weights: &[u32]) -> usize {
        let total: u32 = weights.iter().sum();
        let mut r = self.rng.below(total.max(1));
        for (i, &w) in weights.iter().enumerate() {
            if r < w {
                return i;
            }
            r -= w;
        }
        0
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

    /// Share of moves that clear a line, board fill and best combo.
    /// `sensible` takes the biggest clear, else packs lines; otherwise random.
    fn rhythm(sensible: bool) -> (u32, u32, u32) {
        let (mut clears, mut filled, mut combos, moves) = (0, 0, 0, 1000u32);
        for seed in 1..=20u64 {
            let mut g = Game::new(seed);
            let mut rng = Rng(seed ^ 0xABCD);
            let mut best = 0;
            for _ in 0..moves {
                let mut options = Vec::new();
                for slot in 0..3 {
                    let Some(p) = g.tray[slot] else { continue };
                    for i in 0..N * N {
                        if let Some(s) = shape_mask(p.shape, i % N, i / N).filter(|s| s & g.mask() == 0) {
                            let full = g.mask() | s;
                            let (r, c) = full_lines(full);
                            let after = clear_full(full);
                            let edges = ((after ^ (after >> 1)) & 0x7F7F_7F7F_7F7F_7F7F).count_ones()
                                + (after ^ (after >> 8)).count_ones();
                            let score = (r.count_ones() + c.count_ones()) * 1000 + 500 - edges;
                            options.push((score, slot, i % N, i / N));
                        }
                    }
                }
                let c = if sensible {
                    *options.iter().max().unwrap()
                } else {
                    options[rng.below(options.len() as u32) as usize]
                };
                let mv = g.place(c.1, c.2, c.3).unwrap();
                clears += u32::from(mv.lines > 0);
                filled += g.mask().count_ones();
                best = best.max(mv.combo);
            }
            combos += best;
        }
        (clears * 100 / (20 * moves), filled / (20 * moves), combos / 20)
    }

    #[test]
    fn combos_come_often() {
        let (clears, filled, combo) = rhythm(true);
        println!("sensible: {clears}% of moves clear, {filled} cells, best combo {combo}");
        assert!(clears >= 35);
        let (clears, filled, combo) = rhythm(false);
        println!("random: {clears}% of moves clear, {filled} cells, best combo {combo}");
    }
}
