//! The rules of the game: pieces, the grid, scoring, levels and the BigLinux power.

use std::time::Duration;

use gtk::glib;

pub const WIDTH: usize = 10;
pub const HEIGHT: usize = 20;
pub const FULL_POWER: u32 = 100;

const POWER_PER_LINE: u32 = 15;
const POWER_ROWS: usize = 3;
/// Offsets tried, in order, when a rotated piece does not fit where it is.
const KICKS: [(i32, i32); 6] = [(0, 0), (-1, 0), (1, 0), (0, -1), (-1, -1), (1, -1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Distro {
    Ubuntu,
    Debian,
    Fedora,
    Arch,
    Mint,
    OpenSuse,
    BigLinux,
}

impl Distro {
    pub const ALL: [Self; 7] = [
        Self::Ubuntu,
        Self::Debian,
        Self::Fedora,
        Self::Arch,
        Self::Mint,
        Self::OpenSuse,
        Self::BigLinux,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Ubuntu => "Ubuntu",
            Self::Debian => "Debian",
            Self::Fedora => "Fedora",
            Self::Arch => "Arch",
            Self::Mint => "Mint",
            Self::OpenSuse => "openSUSE",
            Self::BigLinux => "BigLinux",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Ubuntu => "U",
            Self::Debian => "D",
            Self::Fedora => "F",
            Self::Arch => "A",
            Self::Mint => "M",
            Self::OpenSuse => "S",
            Self::BigLinux => "B",
        }
    }

    /// The side of the square the piece rotates in.
    pub fn size(self) -> i32 {
        match self {
            Self::Arch => 4,
            Self::OpenSuse => 2,
            _ => 3,
        }
    }

    /// The occupied cells, as (column, row) in that square, before any rotation.
    pub fn cells(self) -> &'static [(i32, i32)] {
        match self {
            Self::Ubuntu => &[(0, 0), (0, 1), (1, 1), (2, 1)],
            Self::Debian => &[(0, 0), (1, 0), (1, 1), (2, 1)],
            Self::Fedora => &[(1, 0), (0, 1), (1, 1), (2, 1)],
            Self::Arch => &[(0, 1), (1, 1), (2, 1), (3, 1)],
            Self::Mint => &[(1, 0), (2, 0), (0, 1), (1, 1)],
            Self::OpenSuse => &[(0, 0), (1, 0), (0, 1), (1, 1)],
            Self::BigLinux => &[(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)],
        }
    }

    /// BigLinux comes up three times less often than each of the others.
    fn random() -> Self {
        let draw = glib::random_int_range(0, 19) as usize;
        Self::ALL[draw / 3]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub distro: Distro,
    x: i32,
    y: i32,
    quarter_turns: u8,
}

impl Piece {
    fn new(distro: Distro) -> Self {
        Self {
            distro,
            x: (WIDTH as i32 - distro.size()) / 2,
            y: 0,
            quarter_turns: 0,
        }
    }

    /// The occupied cells, as (column, row) on the grid. A kick can put a row above it.
    pub fn cells(self) -> impl Iterator<Item = (i32, i32)> {
        let last = self.distro.size() - 1;
        self.distro.cells().iter().map(move |&cell| {
            let (x, y) = (0..self.quarter_turns).fold(cell, |(x, y), _| (last - y, x));
            (self.x + x, self.y + y)
        })
    }

    fn moved(self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            ..self
        }
    }
}

/// What happened when a piece came to rest.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Landing {
    /// The rows that were complete, from the top.
    pub cleared: Vec<usize>,
    pub perfect: bool,
    pub level_up: bool,
}

pub struct Game {
    grid: [[Option<Distro>; WIDTH]; HEIGHT],
    piece: Piece,
    next: Distro,
    held: Option<Distro>,
    hold_used: bool,
    pub score: u32,
    pub level: u32,
    pub lines: u32,
    pub combo: u32,
    pub power: u32,
    pub pieces: u32,
    pub perfect_clears: u32,
    pub max_combo: u32,
    pub power_uses: u32,
    over: bool,
}

impl Game {
    pub fn new() -> Self {
        Self {
            grid: [[None; WIDTH]; HEIGHT],
            piece: Piece::new(Distro::random()),
            next: Distro::random(),
            held: None,
            hold_used: false,
            score: 0,
            level: 1,
            lines: 0,
            combo: 0,
            power: 0,
            pieces: 1,
            perfect_clears: 0,
            max_combo: 0,
            power_uses: 0,
            over: false,
        }
    }

    pub fn grid(&self) -> &[[Option<Distro>; WIDTH]; HEIGHT] {
        &self.grid
    }

    pub fn piece(&self) -> Piece {
        self.piece
    }

    /// The falling piece where a hard drop would leave it.
    pub fn ghost(&self) -> Piece {
        let mut ghost = self.piece;
        while self.fits(ghost.moved(0, 1)) {
            ghost = ghost.moved(0, 1);
        }
        ghost
    }

    pub fn next(&self) -> Distro {
        self.next
    }

    pub fn held(&self) -> Option<Distro> {
        self.held
    }

    pub fn can_hold(&self) -> bool {
        !self.hold_used
    }

    pub fn is_over(&self) -> bool {
        self.over
    }

    pub fn drop_interval(&self) -> Duration {
        let faster = u64::from(self.level - 1) * 100;
        Duration::from_millis(1000_u64.saturating_sub(faster).max(100))
    }

    /// Moves the piece sideways when there is room.
    pub fn shift(&mut self, dx: i32) {
        let moved = self.piece.moved(dx, 0);
        if self.fits(moved) {
            self.piece = moved;
        }
    }

    /// Turns the piece clockwise, nudging it off a wall or a block when needed.
    pub fn rotate(&mut self) {
        let turned = Piece {
            quarter_turns: (self.piece.quarter_turns + 1) % 4,
            ..self.piece
        };
        if let Some(fitting) = KICKS
            .iter()
            .map(|&(dx, dy)| turned.moved(dx, dy))
            .find(|&piece| self.fits(piece))
        {
            self.piece = fitting;
        }
    }

    /// One step of gravity.
    pub fn fall(&mut self) -> Option<Landing> {
        let lower = self.piece.moved(0, 1);
        if self.fits(lower) {
            self.piece = lower;
            None
        } else {
            Some(self.land())
        }
    }

    pub fn soft_drop(&mut self) -> Option<Landing> {
        let landing = self.fall();
        if landing.is_none() {
            self.score += 1;
        }
        landing
    }

    pub fn hard_drop(&mut self) -> Landing {
        let ghost = self.ghost();
        self.score += ghost.y.abs_diff(self.piece.y) * 2;
        self.piece = ghost;
        self.land()
    }

    /// Swaps the falling piece with the held one, once per piece.
    pub fn hold(&mut self) {
        if self.hold_used {
            return;
        }
        self.hold_used = true;
        match self.held.replace(self.piece.distro) {
            Some(distro) => self.spawn(distro),
            None => self.spawn_next(),
        }
    }

    /// Spends a full charge on emptying the bottom rows. False without one.
    pub fn use_power(&mut self) -> bool {
        if self.power < FULL_POWER {
            return false;
        }
        self.power = 0;
        self.power_uses += 1;
        self.grid[HEIGHT - POWER_ROWS..].fill([None; WIDTH]);
        self.score += 500 * self.level;
        true
    }

    fn fits(&self, piece: Piece) -> bool {
        piece.cells().all(|(x, y)| {
            let inside = (0..WIDTH as i32).contains(&x) && y < HEIGHT as i32;
            inside && (y < 0 || self.grid[y as usize][x as usize].is_none())
        })
    }

    fn spawn_next(&mut self) {
        let distro = std::mem::replace(&mut self.next, Distro::random());
        self.pieces += 1;
        self.spawn(distro);
    }

    fn spawn(&mut self, distro: Distro) {
        self.piece = Piece::new(distro);
        self.over = !self.fits(self.piece);
    }

    fn land(&mut self) -> Landing {
        for (x, y) in self.piece.cells() {
            if y >= 0 {
                self.grid[y as usize][x as usize] = Some(self.piece.distro);
            }
        }
        let landing = self.clear_lines();
        self.hold_used = false;
        self.spawn_next();
        landing
    }

    fn clear_lines(&mut self) -> Landing {
        let cleared: Vec<usize> = (0..HEIGHT)
            .filter(|&row| self.grid[row].iter().all(Option::is_some))
            .collect();
        if cleared.is_empty() {
            self.combo = 0;
            return Landing::default();
        }
        // From the top, each removal leaves the rows still to visit in place.
        for &row in &cleared {
            self.grid.copy_within(0..row, 1);
            self.grid[0] = [None; WIDTH];
        }

        let count = cleared.len() as u32;
        let base = [100, 300, 500, 800][cleared.len().min(4) - 1];
        // Half as much again for each clear before this one; `base` is even.
        self.score += base * self.level * (2 + self.combo) / 2;
        self.lines += count;
        self.combo += 1;
        self.max_combo = self.max_combo.max(self.combo);
        self.power = (self.power + count * POWER_PER_LINE).min(FULL_POWER);

        let perfect = self.grid.iter().flatten().all(Option::is_none);
        if perfect {
            self.score += 1000 * self.level;
            self.perfect_clears += 1;
        }
        let level_up = self.lines >= self.level * 10;
        if level_up {
            self.level += 1;
        }
        Landing {
            cleared,
            perfect,
            level_up,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game with `distro` falling and these bottom rows, `#` occupied.
    fn game(distro: Distro, rows: &[&str]) -> Game {
        let mut game = Game::new();
        game.piece = Piece::new(distro);
        for (row, text) in (HEIGHT - rows.len()..).zip(rows) {
            for (column, mark) in text.chars().enumerate() {
                game.grid[row][column] = (mark == '#').then_some(Distro::Mint);
            }
        }
        game
    }

    fn rows(game: &Game, count: usize) -> Vec<String> {
        game.grid[HEIGHT - count..]
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| if cell.is_some() { '#' } else { '.' })
                    .collect()
            })
            .collect()
    }

    fn sorted_cells(piece: Piece) -> Vec<(i32, i32)> {
        let mut cells: Vec<_> = piece.cells().collect();
        cells.sort_unstable();
        cells
    }

    #[test]
    fn rotation_is_clockwise() {
        let mut game = game(Distro::Ubuntu, &[]);
        game.rotate();
        // .##
        // .#.
        // .#.  in the square whose corner is column 3.
        assert_eq!(sorted_cells(game.piece), [(4, 0), (4, 1), (4, 2), (5, 0)]);
    }

    #[test]
    fn rotation_kicks_off_wall() {
        let mut game = game(Distro::Arch, &[]);
        game.rotate();
        for _ in 0..WIDTH {
            game.shift(1);
        }
        assert!(game.piece.cells().all(|(x, _)| x == 9));
        game.rotate();
        assert_eq!(sorted_cells(game.piece), [(6, 2), (7, 2), (8, 2), (9, 2)]);
    }

    #[test]
    fn adjacent_lines_clear_together() {
        let mut game = game(
            Distro::OpenSuse,
            &["#.#.......", "####..####", "####..####"],
        );
        let landing = game.hard_drop();
        assert_eq!(landing.cleared, [18, 19]);
        assert_eq!(rows(&game, 3), ["..........", "..........", "#.#......."]);
        // 18 rows dropped at 2 points each, and 300 for two lines at level 1.
        assert_eq!(game.score, 336);
        assert_eq!(game.power, 30);
    }

    #[test]
    fn combo_perfect_clear_and_level_up_score() {
        let mut game = game(Distro::OpenSuse, &["####..####", "####..####"]);
        (game.level, game.lines, game.combo) = (2, 18, 1);
        let landing = game.hard_drop();
        assert!(landing.perfect && landing.level_up);
        // 36 for the drop, 300 * 2 * 1.5 for the lines, 1000 * 2 for the perfect clear.
        assert_eq!(game.score, 2936);
        assert_eq!((game.level, game.lines, game.combo), (3, 20, 2));
        assert_eq!(game.drop_interval(), Duration::from_millis(800));
    }

    #[test]
    fn hold_swaps_once_per_piece() {
        let mut game = game(Distro::Ubuntu, &[]);
        game.next = Distro::Arch;
        game.hold();
        assert_eq!(game.held, Some(Distro::Ubuntu));
        assert_eq!(game.piece.distro, Distro::Arch);
        game.hold();
        assert_eq!(game.piece.distro, Distro::Arch);

        game.next = Distro::Debian;
        game.hard_drop();
        game.hold();
        assert_eq!(game.held, Some(Distro::Debian));
        assert_eq!(game.piece.distro, Distro::Ubuntu);
    }

    #[test]
    fn power_needs_full_charge() {
        let mut game = game(
            Distro::Arch,
            &["#.........", "##........", "##........", "##........"],
        );
        game.power = FULL_POWER - 1;
        assert!(!game.use_power());
        game.power = FULL_POWER;
        assert!(game.use_power());
        assert_eq!(rows(&game, 4)[0], "#.........");
        assert_eq!(rows(&game, 3), [".........."; 3]);
        assert_eq!((game.power, game.score), (0, 500));
    }

    #[test]
    fn blocked_spawn_ends_game() {
        let mut game = game(Distro::OpenSuse, &["....##...."; HEIGHT - 2]);
        assert!(!game.is_over());
        game.hard_drop();
        assert!(game.is_over());
    }
}
