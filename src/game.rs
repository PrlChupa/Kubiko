//! Pure game rules: no rendering, no platform code.

pub const N: usize = 8;
pub const MAX_RESCUES: u32 = 5;
pub const LINES_PER_RESCUE: u32 = 6;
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
pub fn solvable(m: Mask, shapes: &[usize]) -> bool {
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
                if let Some(s) = shape_mask(shapes[i], x, y) {
                    if s & m == 0 && solvable(clear_full(m | s), &rest[..len]) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Can this shape complete at least one line right now?
fn can_clear(m: Mask, shape: usize) -> bool {
    (0..N).any(|y| {
        (0..N).any(|x| {
            shape_mask(shape, x, y)
                .is_some_and(|s| s & m == 0 && full_lines(m | s) != (0, 0))
        })
    })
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
    pub earned_rescue: bool,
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
    pub rescues: u32,
    pub lines_toward_rescue: u32,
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
            rescues: 3,
            lines_toward_rescue: 0,
            rng: Rng(seed | 1),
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
        let mut earned_rescue = false;
        let perfect = lines > 0 && self.mask() == 0;
        if lines > 0 {
            self.combo += 1;
            self.misses = 0;
            gained += 10 * lines * lines + 10 * (self.combo - 1) * lines;
            if perfect {
                gained += 300;
            }
            self.lines_toward_rescue += lines;
            while self.lines_toward_rescue >= LINES_PER_RESCUE {
                self.lines_toward_rescue -= LINES_PER_RESCUE;
                if self.rescues < MAX_RESCUES {
                    self.rescues += 1;
                    earned_rescue = true;
                }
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
            earned_rescue,
            dealt,
        })
    }

    pub fn has_move(&self) -> bool {
        let m = self.mask();
        self.tray.iter().flatten().any(|p| fits_anywhere(m, p.shape))
    }

    /// Spend a rescue: blow up the most crowded 4x4 area and hand out easy pieces.
    /// Returns the destroyed cells, or `None` when no rescue is left.
    pub fn rescue(&mut self) -> Option<Vec<(usize, usize, u8)>> {
        if self.rescues == 0 {
            return None;
        }
        self.rescues -= 1;
        let mut best = (0, 0, 0);
        for y in 0..=N - 4 {
            for x in 0..=N - 4 {
                let filled = (y..y + 4)
                    .flat_map(|cy| (x..x + 4).map(move |cx| (cx, cy)))
                    .filter(|&(cx, cy)| self.board[cy][cx] != 0)
                    .count();
                if filled > best.0 {
                    best = (filled, x, y);
                }
            }
        }
        let mut gone = Vec::new();
        for cy in best.2..best.2 + 4 {
            for cx in best.1..best.1 + 4 {
                if self.board[cy][cx] != 0 {
                    gone.push((cx, cy, self.board[cy][cx]));
                    self.board[cy][cx] = 0;
                }
            }
        }
        self.tray = [None; 3];
        self.deal();
        Some(gone)
    }

    fn pick(&mut self, crowded: u32) -> usize {
        // crowded: 0..=100, blends the two weight columns.
        let weight = |s: &(Cells, u32, u32)| s.1 * (100 - crowded) + s.2 * crowded;
        let total: u32 = SHAPES.iter().map(weight).sum();
        let mut r = self.rng.below(total);
        for (i, s) in SHAPES.iter().enumerate() {
            let w = weight(s);
            if r < w {
                return i;
            }
            r -= w;
        }
        0
    }

    /// Fill the tray with three pieces that can all be placed.
    pub fn deal(&mut self) {
        let m = self.mask();
        let crowded = (m.count_ones() * 100 / 40).min(100);
        // Three single cells always fit: every row keeps at least one gap.
        let mut shapes = [0usize; 3];
        for attempt in 0..80 {
            let c = (crowded + attempt).min(100);
            let mut trial = [self.pick(c), self.pick(c), self.pick(c)];
            // Usually offer a way to clear a line.
            if attempt < 20 && self.rng.below(100) < 75 {
                let clearing: Vec<usize> = (0..SHAPES.len())
                    .filter(|&s| can_clear(m, s))
                    .collect();
                if !clearing.is_empty() {
                    trial[0] = clearing[self.rng.below(clearing.len() as u32) as usize];
                }
            }
            if solvable(m, &trial) {
                shapes = trial;
                break;
            }
        }
        // Shuffle so the helpful piece is not always first.
        for i in (1..3).rev() {
            let j = self.rng.below(i as u32 + 1) as usize;
            shapes.swap(i, j);
        }
        for (slot, &shape) in self.tray.iter_mut().zip(shapes.iter()) {
            let color = self.rng.below(COLORS as u32) as u8 + 1;
            *slot = Some(Piece { shape, color });
        }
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
            "{board};{};{};{};{};{};{};{}",
            tray.join(","),
            self.score,
            self.combo,
            self.misses,
            self.rescues,
            self.lines_toward_rescue,
            self.rng.0
        )
    }

    pub fn deserialize(s: &str) -> Option<Self> {
        let f: Vec<&str> = s.split(';').collect();
        if f.len() != 8 || f[0].len() != N * N {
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
        Some(Game {
            board,
            tray,
            score: f[2].parse().ok()?,
            combo: f[3].parse().ok()?,
            misses: f[4].parse().ok()?,
            rescues: f[5].parse().ok()?,
            lines_toward_rescue: f[6].parse().ok()?,
            rng: Rng(f[7].parse().ok()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_row_is_cleared_and_scored() {
        let mut g = Game::new(1);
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

    /// Plays `moves` moves; `skill` = true picks the tidiest spot, false picks at random.
    fn play(seed: u64, moves: u32, skill: bool) -> u32 {
        let mut g = Game::new(seed);
        let mut rng = Rng(seed ^ 0xABCD);
        for n in 0..moves {
            if !g.has_move() && g.rescue().is_none() {
                return n;
            }
            let mut options = Vec::new();
            for slot in 0..3 {
                let Some(p) = g.tray[slot] else { continue };
                for y in 0..N {
                    for x in 0..N {
                        if let Some(s) = shape_mask(p.shape, x, y).filter(|s| s & g.mask() == 0) {
                            let after = clear_full(g.mask() | s);
                            // Fewer filled cells and fewer filled/empty borders is tidier.
                            let edges = ((after ^ (after >> 1)) & 0x7F7F_7F7F_7F7F_7F7F)
                                .count_ones()
                                + (after ^ (after >> 8)).count_ones();
                            options.push((after.count_ones() * 3 + edges, slot, x, y));
                        }
                    }
                }
            }
            let choice = if skill {
                *options.iter().min().unwrap()
            } else {
                options[rng.below(options.len() as u32) as usize]
            };
            g.place(choice.1, choice.2, choice.3).unwrap();
        }
        moves
    }

    #[test]
    fn careful_player_practically_never_loses() {
        let survived = (1..=20).filter(|&s| play(s, 500, true) == 500).count();
        println!("careful: {survived}/20 reached 500 moves");
        assert!(survived >= 19);
    }

    #[test]
    fn random_player_still_lasts() {
        let mut runs: Vec<u32> = (1..=40).map(|s| play(s, 2000, false)).collect();
        runs.sort();
        println!("random: min {} median {} max {}", runs[0], runs[20], runs[39]);
        assert!(runs[20] >= 30);
    }
}
