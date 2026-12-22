//! The board: the grid, the falling piece with its ghost, and the short effects over them.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk, pango};

use crate::block;
use crate::game::{Block, Distro, Game, HEIGHT, Piece, WIDTH};
use crate::translation::tr;

const MIN_CELL: i32 = 16;
const NATURAL_CELL: i32 = 30;
const FLASH_MICROS: i64 = 400_000;
const EFFECT_MICROS: i64 = 1_000_000;
const LASTING_MICROS: i64 = 2_500_000;

const BACKGROUND: gdk::RGBA = gdk::RGBA::new(0.0, 0.0, 0.0, 0.7);
const LINE: gdk::RGBA = gdk::RGBA::new(1.0, 1.0, 1.0, 0.1);
const GHOST: gdk::RGBA = gdk::RGBA::new(1.0, 1.0, 1.0, 0.2);
const SYMBOL: gdk::RGBA = gdk::RGBA::new(1.0, 1.0, 1.0, 0.8);
pub const GOLD: gdk::RGBA = gdk::RGBA::new(1.0, 0.84, 0.0, 1.0);
pub const FIRE: gdk::RGBA = gdk::RGBA::new(1.0, 0.55, 0.1, 1.0);
pub const YELLOW: gdk::RGBA = gdk::RGBA::new(1.0, 1.0, 0.0, 1.0);
pub const LIME: gdk::RGBA = gdk::RGBA::new(0.0, 1.0, 0.0, 1.0);

pub enum Effect {
    /// A cleared row lighting up.
    Flash { row: usize },
    /// Words rising from a row while they fade.
    Words {
        text: String,
        color: gdk::RGBA,
        row: usize,
        /// Stays long enough to be read during play.
        lasting: bool,
    },
    /// Cells the BigLinux cross blew up, as (column, row).
    Blast { cells: Vec<(usize, usize)> },
    /// The board under the BigLinux power.
    Tint,
}

impl Effect {
    fn duration(&self) -> i64 {
        match self {
            Self::Flash { .. } => FLASH_MICROS,
            Self::Words { lasting: true, .. } => LASTING_MICROS,
            Self::Words { .. } | Self::Blast { .. } | Self::Tint => EFFECT_MICROS,
        }
    }
}

struct Running {
    effect: Effect,
    started: i64,
}

/// The block letters, laid out for one cell size.
struct Symbols {
    cell: i32,
    distros: [pango::Layout; Distro::ALL.len()],
    panic: pango::Layout,
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Board {
        pub(super) game: RefCell<Option<Rc<RefCell<Game>>>>,
        pub(super) effects: RefCell<Vec<Running>>,
        pub(super) ticking: Cell<bool>,
        symbols: RefCell<Option<Symbols>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Board {
        const NAME: &'static str = "BigBlocksBoard";
        type Type = super::Board;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_accessible_role(gtk::AccessibleRole::Img);
        }
    }

    impl ObjectImpl for Board {}

    impl WidgetImpl for Board {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::WidthForHeight
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            if orientation == gtk::Orientation::Vertical {
                let rows = HEIGHT as i32;
                return (rows * MIN_CELL, rows * NATURAL_CELL, -1, -1);
            }
            let columns = WIDTH as i32;
            let cell = if for_size < 0 {
                NATURAL_CELL
            } else {
                (for_size / HEIGHT as i32).max(MIN_CELL)
            };
            (columns * MIN_CELL, columns * cell, -1, -1)
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let cell = (widget.width() / WIDTH as i32).min(widget.height() / HEIGHT as i32);
            let shared = self.game.borrow();
            let Some(game) = shared.as_ref().filter(|_| cell > 0) else {
                return;
            };
            let left = (widget.width() - cell * WIDTH as i32) / 2;
            let top = (widget.height() - cell * HEIGHT as i32) / 2;
            snapshot.translate(&graphene::Point::new(left as f32, top as f32));
            snapshot.push_clip(&area(0, 0, WIDTH, HEIGHT, cell));
            self.draw_game(snapshot, &game.borrow(), cell);
            self.draw_effects(snapshot, cell);
            snapshot.pop();
        }
    }

    impl Board {
        pub(super) fn draw_game(&self, snapshot: &gtk::Snapshot, game: &Game, cell: i32) {
            snapshot.append_color(&BACKGROUND, &area(0, 0, WIDTH, HEIGHT, cell));
            draw_lines(snapshot, cell);
            for (row, blocks) in game.grid().iter().enumerate() {
                for (column, block) in blocks.iter().enumerate() {
                    if let Some(block) = *block {
                        self.draw_block(snapshot, block, (column as i32, row as i32), cell);
                    }
                }
            }
            if !game.is_over() {
                draw_ghost(snapshot, game.ghost(), cell);
                for position in game.piece().cells() {
                    self.draw_block(snapshot, Block::Of(game.piece().distro), position, cell);
                }
            }
        }

        fn draw_block(
            &self,
            snapshot: &gtk::Snapshot,
            block: Block,
            (column, row): (i32, i32),
            cell: i32,
        ) {
            block::draw(snapshot, block, &area(column, row, 1, 1, cell));
            let mut symbols = self.symbols.borrow_mut();
            let symbols = match &mut *symbols {
                Some(symbols) if symbols.cell == cell => symbols,
                outdated => outdated.insert(Symbols {
                    cell,
                    distros: Distro::ALL
                        .map(|distro| self.layout(distro.symbol(), f64::from(cell) * 0.5)),
                    panic: self.layout("!", f64::from(cell) * 0.5),
                }),
            };
            let layout = match block {
                Block::Of(distro) => &symbols.distros[distro as usize],
                Block::Panic => &symbols.panic,
            };
            let (width, height) = layout.pixel_size();
            let x = column * cell + (cell - width) / 2;
            let y = row * cell + (cell - height) / 2;
            draw_layout(snapshot, layout, &SYMBOL, x as f32, y as f32);
        }

        pub(super) fn layout(&self, text: &str, pixels: f64) -> pango::Layout {
            let layout = self.obj().create_pango_layout(Some(text));
            let mut font = pango::FontDescription::new();
            font.set_weight(pango::Weight::Bold);
            font.set_absolute_size(pixels * f64::from(pango::SCALE));
            layout.set_font_description(Some(&font));
            layout
        }

        fn draw_effects(&self, snapshot: &gtk::Snapshot, cell: i32) {
            let widget = self.obj();
            let now = widget.frame_clock().map_or(0, |clock| clock.frame_time());
            let animated = adw::is_animations_enabled(&*widget);
            for running in self.effects.borrow().iter() {
                let elapsed = (now - running.started) as f32 / running.effect.duration() as f32;
                let left = 1.0 - elapsed.clamp(0.0, 1.0);
                match &running.effect {
                    Effect::Flash { row } if animated => snapshot.append_color(
                        &gdk::RGBA::WHITE.with_alpha(0.8 * left),
                        &area(0, *row as i32, WIDTH, 1, cell),
                    ),
                    Effect::Flash { .. } => {}
                    Effect::Blast { cells } => {
                        // Each spark grows out of its cell while it burns out.
                        let grow = if animated {
                            elapsed * cell as f32 * 0.6
                        } else {
                            0.0
                        };
                        for &(column, row) in cells {
                            let spark = area(column as i32, row as i32, 1, 1, cell);
                            snapshot.append_color(
                                &FIRE.with_alpha(0.6 * left),
                                &spark.inset_r(-grow, -grow),
                            );
                        }
                    }
                    Effect::Tint => {
                        snapshot
                            .append_color(&GOLD.with_alpha(0.15), &area(0, 0, WIDTH, HEIGHT, cell));
                    }
                    Effect::Words {
                        text, color, row, ..
                    } => {
                        let layout = self.layout(text, f64::from(cell) * 0.75);
                        layout.set_width(cell * WIDTH as i32 * pango::SCALE);
                        layout.set_alignment(pango::Alignment::Center);
                        let (rise, opacity) = if animated {
                            (elapsed * cell as f32, left)
                        } else {
                            (0.0, 1.0)
                        };
                        // A long message wraps, and still ends inside the board.
                        let lowest = HEIGHT as i32 * cell - layout.pixel_size().1;
                        let y = (*row as i32 * cell).min(lowest) as f32 - rise;
                        // A dark outline keeps the words readable over blocks of any color.
                        let dark = gdk::RGBA::BLACK.with_alpha(opacity);
                        let edge = cell as f32 * 0.05;
                        let outline = [(-edge, -edge), (edge, -edge), (-edge, edge), (edge, edge)]
                            .map(|(dx, dy)| gsk::Shadow::new(dark, dx, dy, 0.0));
                        snapshot.push_shadow(&outline);
                        draw_layout(snapshot, &layout, &color.with_alpha(opacity), 0.0, y);
                        snapshot.pop();
                    }
                }
            }
        }
    }
}

/// A rectangle of cells, in pixels.
fn area(column: i32, row: i32, columns: usize, rows: usize, cell: i32) -> graphene::Rect {
    graphene::Rect::new(
        (column * cell) as f32,
        (row * cell) as f32,
        (columns as i32 * cell) as f32,
        (rows as i32 * cell) as f32,
    )
}

fn draw_lines(snapshot: &gtk::Snapshot, cell: i32) {
    let (width, height) = (WIDTH as i32 * cell, HEIGHT as i32 * cell);
    for column in 1..WIDTH as i32 {
        let line = graphene::Rect::new((column * cell) as f32, 0.0, 1.0, height as f32);
        snapshot.append_color(&LINE, &line);
    }
    for row in 1..HEIGHT as i32 {
        let line = graphene::Rect::new(0.0, (row * cell) as f32, width as f32, 1.0);
        snapshot.append_color(&LINE, &line);
    }
}

fn draw_ghost(snapshot: &gtk::Snapshot, ghost: Piece, cell: i32) {
    for (column, row) in ghost.cells() {
        let bounds = area(column, row, 1, 1, cell);
        snapshot.append_color(&GHOST, &bounds);
        snapshot.append_border(
            &gsk::RoundedRect::from_rect(bounds, 0.0),
            &[1.0; 4],
            &[GHOST; 4],
        );
    }
}

pub fn draw_layout(
    snapshot: &gtk::Snapshot,
    layout: &pango::Layout,
    color: &gdk::RGBA,
    x: f32,
    y: f32,
) {
    snapshot.save();
    snapshot.translate(&graphene::Point::new(x, y));
    snapshot.append_layout(layout, color);
    snapshot.restore();
}

glib::wrapper! {
    pub struct Board(ObjectSubclass<imp::Board>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Board {
    pub fn new(game: Rc<RefCell<Game>>) -> Self {
        let board: Self = glib::Object::builder()
            .property("focusable", true)
            .property("vexpand", true)
            .build();
        board.update_property(&[gtk::accessible::Property::Label(&tr("Game board"))]);
        board.imp().game.replace(Some(game));
        board
    }

    /// The grid and its pieces without the effects, at the origin of `snapshot`.
    pub fn draw_game(&self, snapshot: &gtk::Snapshot, game: &Game, cell: i32) {
        self.imp().draw_game(snapshot, game, cell);
    }

    /// Bold text `pixels` high, in the board's font.
    pub fn layout(&self, text: &str, pixels: f64) -> pango::Layout {
        self.imp().layout(text, pixels)
    }

    /// Starts an effect. Frames are asked for only while one moves.
    pub fn play(&self, effect: Effect) {
        let imp = self.imp();
        let Some(clock) = self.frame_clock() else {
            return;
        };
        let duration = Duration::from_micros(effect.duration().unsigned_abs());
        imp.effects.borrow_mut().push(Running {
            effect,
            started: clock.frame_time(),
        });
        if !adw::is_animations_enabled(self) {
            self.queue_draw();
            let board = self.downgrade();
            glib::timeout_add_local_once(duration, move || {
                if let Some(board) = board.upgrade() {
                    board.drop_finished(glib::monotonic_time());
                }
            });
            return;
        }
        if imp.ticking.replace(true) {
            return;
        }
        self.add_tick_callback(|board, clock| {
            board.drop_finished(clock.frame_time());
            let imp = board.imp();
            if imp.effects.borrow().is_empty() {
                imp.ticking.set(false);
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    }

    fn drop_finished(&self, now: i64) {
        self.imp()
            .effects
            .borrow_mut()
            .retain(|running| now - running.started < running.effect.duration());
        self.queue_draw();
    }

    pub fn clear_effects(&self) {
        self.imp().effects.borrow_mut().clear();
    }
}
