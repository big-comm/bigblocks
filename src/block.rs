//! How a block looks, and [`PieceView`], a whole piece on its own.

use std::cell::Cell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk};

use crate::game::{Block, Distro};

/// Cells along each side of a [`PieceView`].
const VIEW_CELLS: i32 = 4;

fn color(block: Block) -> gdk::RGBA {
    let [_, red, green, blue] = match block {
        Block::Of(Distro::Ubuntu) => 0xE9_5420_u32,
        Block::Of(Distro::Debian) => 0xD7_0A53,
        Block::Of(Distro::Fedora) => 0x29_4172,
        Block::Of(Distro::Arch) => 0x17_93D1,
        Block::Of(Distro::Mint) => 0x87_CF3E,
        Block::Of(Distro::OpenSuse) => 0x73_BA25,
        Block::Of(Distro::BigLinux) => 0xFF_D700,
        Block::Panic => 0x5A_5F6B,
    }
    .to_be_bytes()
    .map(|channel| f32::from(channel) / 255.0);
    gdk::RGBA::new(red, green, blue, 1.0)
}

/// Paints one block: its color inside a lighter edge.
pub fn draw(snapshot: &gtk::Snapshot, block: Block, bounds: &graphene::Rect) {
    let fill = color(block);
    let lighter = |channel: f32| channel + (1.0 - channel) * 0.4;
    let edge = gdk::RGBA::new(
        lighter(fill.red()),
        lighter(fill.green()),
        lighter(fill.blue()),
        1.0,
    );
    let width = if block == Block::Of(Distro::BigLinux) {
        2.0
    } else {
        1.0
    };
    snapshot.append_color(&fill, bounds);
    snapshot.append_border(
        &gsk::RoundedRect::from_rect(*bounds, 0.0),
        &[width; 4],
        &[edge; 4],
    );
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct PieceView {
        pub piece: Cell<Option<Distro>>,
        pub cell_size: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PieceView {
        const NAME: &'static str = "BigBlocksPieceView";
        type Type = super::PieceView;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_accessible_role(gtk::AccessibleRole::Img);
        }
    }

    impl ObjectImpl for PieceView {}

    impl WidgetImpl for PieceView {
        fn measure(&self, _: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            let side = VIEW_CELLS * self.cell_size.get();
            (side, side, -1, -1)
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let Some(distro) = self.piece.get() else {
                return;
            };
            let widget = self.obj();
            let cell = self.cell_size.get() as f32;
            let columns = distro
                .cells()
                .iter()
                .map(|&(x, _)| x + 1)
                .max()
                .unwrap_or(0);
            let rows = distro
                .cells()
                .iter()
                .map(|&(_, y)| y + 1)
                .max()
                .unwrap_or(0);
            let top = distro.cells().iter().map(|&(_, y)| y).min().unwrap_or(0);
            let left = (widget.width() as f32 - columns as f32 * cell) / 2.0;
            let above = (widget.height() as f32 - (rows + top) as f32 * cell) / 2.0;
            for &(x, y) in distro.cells() {
                let bounds = graphene::Rect::new(
                    (left + x as f32 * cell).round(),
                    (above + y as f32 * cell).round(),
                    cell,
                    cell,
                );
                draw(snapshot, Block::Of(distro), &bounds);
            }
        }
    }
}

glib::wrapper! {
    pub struct PieceView(ObjectSubclass<imp::PieceView>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl PieceView {
    pub fn new(cell_size: i32) -> Self {
        let view: Self = glib::Object::new();
        view.imp().cell_size.set(cell_size);
        view
    }

    /// Shows `piece`, or nothing; `label` is what a screen reader hears.
    pub fn show_piece(&self, piece: Option<Distro>, label: &str) {
        if self.imp().piece.replace(piece) != piece {
            self.queue_draw();
        }
        self.update_property(&[gtk::accessible::Property::Label(label)]);
    }
}
