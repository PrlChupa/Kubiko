//! Pure game rules: no rendering, no platform code.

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

/// Can every one of these shapes be placed, in some order?
/// The search is capped so dealing never stalls a frame; giving up counts as no.
pub fn solvable(m: Mask, shapes: &[usize]) -> bool {
    search(m, shapes, &mut 4_000)
}

fn search(m: Mask, shapes: &[usize], budget: &mut u32) -> bool {
    if shapes.is_empty() {
        return true;
    }
    for i in 0..shapes.len() {
        if shapes[..i].contains(&shapes[i]) {
            continue;
        }
        let mut rest = [0usize; 3];
        let mut len = 0;
        for (j, &s) in shapes.iter().enumerate() {
            if j != i {
                rest[len] = s;
                len += 1;
            }
        }
        for y in 0..N {
            for x in 0..N {
                let Some(s) = shape_mask(shapes[i], x, y).filter(|s| s & m == 0) else {
                    continue;
                };
                if *budget == 0 {
                    return false;
                }
                *budget -= 1;
                if search(clear_full(m | s), &rest[..len], budget) {
                    return true;
                }
            }
        }
    }
    false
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
    /// Nothing fitted any more, so the remaining pieces were quietly swapped.
    pub refreshed: bool,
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
        };
        g.lay_opening();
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
        let refreshed = self.refresh_if_stuck();
        Some(Move {
            placed,
            cleared,
            lines,
            combo: self.combo,
            gained,
            perfect,
            dealt,
            refreshed,
        })
    }

    pub fn has_move(&self) -> bool {
        let m = self.mask();
        self.tray.iter().flatten().any(|p| fits_anywhere(m, p.shape))
    }

    /// The game never ends: if no piece in the tray fits, swap them for ones
    /// that do. Every row always keeps a gap, so something always fits.
    pub fn refresh_if_stuck(&mut self) -> bool {
        if self.has_move() {
            return false;
        }
        let slots: Vec<usize> = (0..3).filter(|&i| self.tray[i].is_some()).collect();
        self.fill(&slots);
        true
    }

    pub fn deal(&mut self) {
        self.fill(&[0, 1, 2]);
    }

    /// Choose pieces for these tray slots so that combos keep coming.
    ///
    /// Each piece is planned on the board left by the previous one: if any shape
    /// can finish a line there, one of those is dealt, otherwise the one that
    /// brings lines closest to full. So the tray always has a good order.
    fn fill(&mut self, slots: &[usize]) {
        let mut board = self.mask();
        let mut shapes = [0usize; 3];
        for n in 0..slots.len() {
            // Best (lines cleared, packing, board afterwards) for every shape.
            let plans: Vec<Option<(u32, u32, Mask)>> =
                (0..SHAPES.len()).map(|shape| best_spot(board, shape)).collect();
            let can_clear = plans.iter().flatten().any(|p| p.0 > 0);
            let top = plans.iter().flatten().map(|p| p.1).max().unwrap_or(0);
            // A crowded board needs small pieces; otherwise bigger is better,
            // because clearing often takes many cells.
            let crowded = board.count_ones() > 30;
            let weights: Vec<u32> = plans
                .iter()
                .enumerate()
                .map(|(shape, plan)| {
                    let Some((lines, packing, _)) = *plan else { return 0 };
                    let size = SHAPES[shape].0.len() as u32;
                    let fit = if crowded {
                        (10 - size).pow(3) / 8
                    } else {
                        size.pow(3)
                    };
                    let weight = if can_clear {
                        lines * lines * fit * 10
                    } else if packing * 10 >= top * 9 {
                        fit
                    } else {
                        0
                    };
                    // Keep the tray varied.
                    if shapes[..n].contains(&shape) {
                        weight.div_ceil(6)
                    } else {
                        weight
                    }
                })
                .collect();
            shapes[n] = self.pick(&weights);
            if let Some((_, _, after)) = plans[shapes[n]] {
                board = after;
            }
        }
        // Shuffle so the order to play is the player's to find.
        for i in (1..slots.len()).rev() {
            let j = self.rng.below(i as u32 + 1) as usize;
            shapes.swap(i, j);
        }
        for (&slot, &shape) in slots.iter().zip(shapes.iter()) {
            let color = self.rng.below(COLORS as u32) as u8 + 1;
            self.tray[slot] = Some(Piece { shape, color });
        }
    }

    /// Nearly full rows with shared gaps, so the first moves already make combos.
    fn lay_opening(&mut self) {
        let width = 2 + self.rng.below(2) as usize;
        let gap = self.rng.below((N - width + 1) as u32) as usize;
        let other = (gap + 3) % (N - width + 1);
        for (y, start) in [(4, other), (5, gap), (6, gap), (7, other)] {
            for x in 0..N {
                if x < start || x >= start + width {
                    self.board[y][x] = self.rng.below(COLORS as u32) as u8 + 1;
                }
            }
        }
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
        };
        game.refresh_if_stuck();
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
    fn every_fresh_deal_is_placeable() {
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
            assert!(solvable(g.mask(), &shapes));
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
    fn a_stuck_tray_is_swapped_for_one_that_fits() {
        let mut g = Game::new(5);
        // Only scattered single holes are left: the big square cannot fit.
        for y in 0..N {
            for x in 0..N {
                g.board[y][x] = u8::from(x != y);
            }
        }
        g.tray = [Some(Piece { shape: 16, color: 1 }), None, None];
        assert!(g.refresh_if_stuck());
        assert!(g.has_move());
        assert!(g.tray[1].is_none() && g.tray[2].is_none());
    }

    /// Plays at random. Returns how often the tray had to be swapped and the
    /// average number of filled cells.
    fn play_randomly(seed: u64, moves: u32) -> (u32, u32) {
        let mut g = Game::new(seed);
        let mut rng = Rng(seed ^ 0xABCD);
        let (mut swaps, mut filled) = (0, 0);
        for _ in 0..moves {
            let mut options = Vec::new();
            for slot in 0..3 {
                let Some(p) = g.tray[slot] else { continue };
                for i in 0..N * N {
                    if g.can_place(p, i % N, i / N) {
                        options.push((slot, i % N, i / N));
                    }
                }
            }
            assert!(!options.is_empty(), "the game must never get stuck");
            let c = options[rng.below(options.len() as u32) as usize];
            swaps += u32::from(g.place(c.0, c.1, c.2).unwrap().refreshed);
            filled += g.mask().count_ones();
        }
        (swaps, filled / moves)
    }

    #[test]
    fn even_random_taps_can_go_on_forever() {
        let (mut swaps, mut filled) = (0, 0);
        for seed in 1..=20 {
            let (s, f) = play_randomly(seed, 1000);
            swaps += s;
            filled += f;
        }
        println!("per 1000 moves: {} swaps, {} cells filled on average", swaps / 20, filled / 20);
        assert!(swaps / 20 < 150);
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
        assert!(clears >= 55);
        let (clears, filled, combo) = rhythm(false);
        println!("random: {clears}% of moves clear, {filled} cells, best combo {combo}");
    }
}
