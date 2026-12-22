//! The rules of the game: pieces, the grid, scoring, levels and the powers.

use std::time::Duration;

use gtk::glib;

pub const WIDTH: usize = 10;
pub const HEIGHT: usize = 20;
pub const FULL_POWER: u32 = 100;

const POWER_PER_LINE: u32 = 15;
const POWER_ROWS: usize = 3;
/// Blocks of one distribution in a complete row that set its power off.
const POWER_BLOCKS: usize = 4;
const STABILITY: Duration = Duration::from_secs(10);
const PANIC_LEVEL: u32 = 2;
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
    fn draw(dice: &mut Dice) -> Self {
        Self::ALL[dice.roll(19) as usize / 3]
    }
}

/// What fills a cell of the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Of(Distro),
    Panic,
}

/// SplitMix64: one seed gives everyone the same rolls, whatever the version of GLib.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % u64::from(sides)) as u32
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
    /// The blocks the BigLinux cross blew up, as (column, row) before the rows fell.
    pub blasted: Vec<(usize, usize)>,
    /// The distributions whose power went off.
    pub powers: Vec<Distro>,
    pub solved_panics: u32,
    /// A Kernel Panic row pushed the board up.
    pub panic: bool,
    pub perfect: bool,
    pub level_up: bool,
}

pub struct Game {
    grid: [[Option<Block>; WIDTH]; HEIGHT],
    /// Apart from `chance`, so a power that rolls does not shift the pieces dealt after it.
    pieces_dice: Dice,
    chance: Dice,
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
    /// By a perfect clear or by the BigLinux Power.
    pub emptied_board: bool,
    pub max_combo: u32,
    pub power_uses: u32,
    pub blasts: u32,
    pub solved_panics: u32,
    /// Four lines went at once with the Arch piece.
    pub arch_four: bool,
    powers_seen: [bool; Distro::ALL.len()],
    /// Steps of gravity left at half speed.
    slow_falls: u32,
    doubles_next: bool,
    keeps_combo: bool,
    pieces_to_panic: u32,
    over: bool,
}

impl Game {
    pub fn new() -> Self {
        Self::with_seed(glib::random_int())
    }

    /// The same seed deals the same pieces.
    pub fn with_seed(seed: u32) -> Self {
        let mut pieces_dice = Dice(seed.into());
        let mut chance = Dice(!u64::from(seed));
        Self {
            grid: [[None; WIDTH]; HEIGHT],
            piece: Piece::new(Distro::draw(&mut pieces_dice)),
            next: Distro::draw(&mut pieces_dice),
            pieces_to_panic: pieces_to_panic(&mut chance),
            pieces_dice,
            chance,
            held: None,
            hold_used: false,
            score: 0,
            level: 1,
            lines: 0,
            combo: 0,
            power: 0,
            pieces: 1,
            perfect_clears: 0,
            emptied_board: false,
            max_combo: 0,
            power_uses: 0,
            blasts: 0,
            solved_panics: 0,
            arch_four: false,
            powers_seen: [false; Distro::ALL.len()],
            slow_falls: 0,
            doubles_next: false,
            keeps_combo: false,
            over: false,
        }
    }

    pub fn grid(&self) -> &[[Option<Block>; WIDTH]; HEIGHT] {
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
        let interval = Duration::from_millis(1000_u64.saturating_sub(faster).max(100));
        if self.slow_falls > 0 {
            interval * 2
        } else {
            interval
        }
    }

    /// The distributions whose power still lasts.
    pub fn lasting_powers(&self) -> impl Iterator<Item = Distro> {
        [
            (Distro::Debian, self.slow_falls > 0),
            (Distro::Fedora, self.doubles_next),
            (Distro::Ubuntu, self.keeps_combo),
        ]
        .into_iter()
        .filter_map(|(distro, lasts)| lasts.then_some(distro))
    }

    pub fn has_seen_every_power(&self) -> bool {
        Distro::ALL
            .iter()
            .all(|&distro| distro == Distro::BigLinux || self.powers_seen[distro as usize])
    }

    /// Moves the piece sideways when there is room.
    pub fn shift(&mut self, dx: i32) {
        let moved = self.piece.moved(dx, 0);
        if self.fits(moved) {
            self.piece = moved;
        }
    }

    /// Turns the piece clockwise, nudging it off a wall or a block when needed.
    pub fn rotate(&mut self) -> bool {
        let turned = Piece {
            quarter_turns: (self.piece.quarter_turns + 1) % 4,
            ..self.piece
        };
        let fitting = KICKS
            .iter()
            .map(|&(dx, dy)| turned.moved(dx, dy))
            .find(|&piece| self.fits(piece));
        if let Some(fitting) = fitting {
            self.piece = fitting;
        }
        fitting.is_some()
    }

    /// One step of gravity.
    pub fn fall(&mut self) -> Option<Landing> {
        self.slow_falls = self.slow_falls.saturating_sub(1);
        self.descend()
    }

    fn descend(&mut self) -> Option<Landing> {
        let lower = self.piece.moved(0, 1);
        if self.fits(lower) {
            self.piece = lower;
            None
        } else {
            Some(self.land())
        }
    }

    pub fn soft_drop(&mut self) -> Option<Landing> {
        let landing = self.descend();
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
        self.emptied_board |= self.is_empty();
        self.score += 500 * self.level;
        true
    }

    fn is_empty(&self) -> bool {
        self.grid.iter().flatten().all(Option::is_none)
    }

    fn fits(&self, piece: Piece) -> bool {
        piece.cells().all(|(x, y)| {
            let inside = (0..WIDTH as i32).contains(&x) && y < HEIGHT as i32;
            inside && (y < 0 || self.grid[y as usize][x as usize].is_none())
        })
    }

    fn spawn_next(&mut self) {
        let distro = std::mem::replace(&mut self.next, Distro::draw(&mut self.pieces_dice));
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
                self.grid[y as usize][x as usize] = Some(Block::Of(self.piece.distro));
            }
        }
        let mut landing = self.clear_lines();
        if self.level >= PANIC_LEVEL {
            self.pieces_to_panic -= 1;
            if self.pieces_to_panic == 0 {
                self.pieces_to_panic = pieces_to_panic(&mut self.chance);
                landing.panic = self.raise_panic();
            }
        }
        self.hold_used = false;
        if landing.powers.contains(&Distro::Arch) {
            let swapped = self.next;
            while self.next == swapped {
                self.next = Distro::draw(&mut self.chance);
            }
        }
        self.spawn_next();
        if landing.powers.contains(&Distro::OpenSuse) {
            self.next = Distro::BigLinux;
        }
        landing
    }

    /// Pushes the board up with a row that has one gap. False when there is no room.
    fn raise_panic(&mut self) -> bool {
        if self.grid[0].iter().any(Option::is_some) {
            return false;
        }
        self.grid.copy_within(1.., 0);
        self.grid[HEIGHT - 1] = [Some(Block::Panic); WIDTH];
        self.grid[HEIGHT - 1][self.chance.roll(WIDTH as u32) as usize] = None;
        true
    }

    /// Empties the cells around the cross that just landed, outside the complete rows.
    fn blast(&mut self, cleared: &[usize]) -> Vec<(usize, usize)> {
        let (x, y) = (self.piece.x, self.piece.y);
        let mut blasted = Vec::new();
        for (row, blocks) in self.grid.iter_mut().enumerate() {
            for (column, block) in blocks.iter_mut().enumerate() {
                let near = (x - 1..=x + 3).contains(&(column as i32))
                    && (y - 1..=y + 3).contains(&(row as i32));
                if near && !cleared.contains(&row) && block.take().is_some() {
                    blasted.push((column, row));
                }
            }
        }
        blasted
    }

    fn clear_lines(&mut self) -> Landing {
        let cleared: Vec<usize> = (0..HEIGHT)
            .filter(|&row| self.grid[row].iter().all(Option::is_some))
            .collect();
        if cleared.is_empty() {
            if !std::mem::take(&mut self.keeps_combo) {
                self.combo = 0;
            }
            return Landing::default();
        }
        let count_of = |row: usize, block| {
            let cells = self.grid[row].iter();
            cells.filter(|&&cell| cell == Some(block)).count()
        };
        let powers: Vec<Distro> = Distro::ALL
            .into_iter()
            .filter(|&distro| distro != Distro::BigLinux)
            .filter(|&distro| {
                cleared
                    .iter()
                    .any(|&row| count_of(row, Block::Of(distro)) >= POWER_BLOCKS)
            })
            .collect();
        let solved_panics = cleared
            .iter()
            .filter(|&&row| count_of(row, Block::Panic) > 0)
            .count() as u32;
        let blasted = if self.piece.distro == Distro::BigLinux {
            self.blast(&cleared)
        } else {
            Vec::new()
        };
        // From the top, each removal leaves the rows still to visit in place.
        for &row in &cleared {
            self.grid.copy_within(0..row, 1);
            self.grid[0] = [None; WIDTH];
        }
        if powers.contains(&Distro::Mint) {
            self.grid.copy_within(0..HEIGHT - 1, 1);
            self.grid[0] = [None; WIDTH];
        }

        let count = cleared.len() as u32;
        let base = [100, 300, 500, 800][cleared.len() - 1];
        // Half as much again for each clear before this one; `base` is even.
        let times = if std::mem::take(&mut self.doubles_next) {
            2
        } else {
            1
        };
        self.score += base * self.level * (2 + self.combo) / 2 * times;
        self.score += (500 * solved_panics + 10 * blasted.len() as u32) * self.level;
        self.solved_panics += solved_panics;
        self.blasts += u32::from(!blasted.is_empty());
        self.arch_four |= count == 4 && self.piece.distro == Distro::Arch;
        self.lines += count;
        self.combo += 1;
        self.max_combo = self.max_combo.max(self.combo);
        self.power = (self.power + count * POWER_PER_LINE).min(FULL_POWER);

        let perfect = self.is_empty();
        self.emptied_board |= perfect;
        if perfect {
            self.score += 1000 * self.level;
            self.perfect_clears += 1;
        }
        let level_up = self.lines >= self.level * 10;
        if level_up {
            self.level += 1;
        }

        for &distro in &powers {
            self.powers_seen[distro as usize] = true;
            match distro {
                Distro::Debian => {
                    self.slow_falls = 1;
                    self.slow_falls = STABILITY.div_duration_f32(self.drop_interval()) as u32;
                }
                Distro::Fedora => self.doubles_next = true,
                Distro::Ubuntu => self.keeps_combo = true,
                _ => {}
            }
        }
        Landing {
            cleared,
            blasted,
            powers,
            solved_panics,
            panic: false,
            perfect,
            level_up,
        }
    }
}

fn pieces_to_panic(chance: &mut Dice) -> u32 {
    18 + chance.roll(13)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a `#` stands for by column: never four of one distribution in a row.
    const OTHERS: [Distro; 5] = [
        Distro::Mint,
        Distro::Debian,
        Distro::Fedora,
        Distro::Ubuntu,
        Distro::BigLinux,
    ];

    /// A game with `distro` falling and these bottom rows: `#` is any block, `!` a
    /// Kernel Panic one, a letter its distribution.
    fn game(distro: Distro, rows: &[&str]) -> Game {
        let mut game = Game::new();
        game.piece = Piece::new(distro);
        for (row, text) in (HEIGHT - rows.len()..).zip(rows) {
            for (column, mark) in text.chars().enumerate() {
                game.grid[row][column] = match mark {
                    '.' => None,
                    '!' => Some(Block::Panic),
                    'D' => Some(Block::Of(Distro::Debian)),
                    'F' => Some(Block::Of(Distro::Fedora)),
                    'U' => Some(Block::Of(Distro::Ubuntu)),
                    'M' => Some(Block::Of(Distro::Mint)),
                    'S' => Some(Block::Of(Distro::OpenSuse)),
                    _ => Some(Block::Of(OTHERS[column % OTHERS.len()])),
                };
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
    fn cross_blows_up_neighbors() {
        let mut game = game(
            Distro::BigLinux,
            &["#.#...#...", "###...####", "#.##.##..#"],
        );
        let landing = game.hard_drop();
        assert_eq!(landing.cleared, [18]);
        // Columns 2 to 6 of the rows around the complete one, the cross itself included.
        let expected = [2, 4, 6].map(|column| (column, 17)).into_iter();
        let expected = expected.chain([2, 3, 4, 5, 6].map(|column| (column, 19)));
        assert_eq!(landing.blasted, expected.collect::<Vec<_>>());
        assert_eq!(rows(&game, 3), ["..........", "#.........", "#........#"]);
        // 17 rows dropped at 2 points each, 100 for the line and 10 for each block.
        assert_eq!(game.score, 34 + 100 + 80);
    }

    #[test]
    fn four_blocks_set_power_off() {
        let dropped = |row: &str| {
            let mut game = game(Distro::Arch, &["#.........", row]);
            game.next = Distro::Ubuntu;
            for _ in 0..WIDTH {
                game.shift(1);
            }
            let landing = game.hard_drop();
            (game, landing.powers)
        };
        let (game, powers) = dropped("DDDD##....");
        assert_eq!(powers, [Distro::Debian, Distro::Arch]);
        assert_ne!(game.piece.distro, Distro::Ubuntu);
        assert_eq!(game.drop_interval(), Duration::from_secs(2));
        assert_eq!(game.slow_falls, 5);

        let (mut game, _) = dropped("UUUU##....");
        assert_eq!(game.combo, 1);
        game.hard_drop();
        assert_eq!(game.combo, 1);
        game.hard_drop();
        assert_eq!(game.combo, 0);

        assert!(dropped("FFFF##....").0.doubles_next);
        assert_eq!(dropped("SSSS##....").0.next, Distro::BigLinux);
        assert_eq!(rows(&dropped("MMMM##....").0, 1), [".........."]);
        assert_eq!(rows(&dropped("######....").0, 1), ["#........."]);
    }

    #[test]
    fn panic_row_rises_and_pays() {
        let mut game = game(Distro::OpenSuse, &["#........."]);
        (game.level, game.pieces_to_panic) = (PANIC_LEVEL, 1);
        assert!(game.hard_drop().panic);
        assert_eq!(rows(&game, 2)[0], "#...##....");
        let gaps = game.grid[HEIGHT - 1].iter().filter(|cell| cell.is_none());
        assert_eq!(gaps.count(), 1);

        let mut game = self::game(Distro::OpenSuse, &["!!!!..!!!!"]);
        let landing = game.hard_drop();
        assert_eq!(landing.solved_panics, 1);
        // 18 rows dropped at 2 points each, 100 for the line, 500 for the panic.
        assert_eq!(game.score, 36 + 100 + 500);
    }

    #[test]
    fn same_seed_deals_same_pieces() {
        let deal = |holds: bool| {
            let mut game = Game::with_seed(20_261_222);
            let mut dealt = vec![game.piece.distro, game.next];
            for _ in 0..6 {
                if holds {
                    game.chance.roll(6);
                }
                game.hard_drop();
                dealt.push(game.next);
            }
            dealt
        };
        assert_eq!(deal(false), deal(true));
    }

    #[test]
    fn blocked_spawn_ends_game() {
        let mut game = game(Distro::OpenSuse, &["....##...."; HEIGHT - 2]);
        assert!(!game.is_over());
        game.hard_drop();
        assert!(game.is_over());
    }
}
