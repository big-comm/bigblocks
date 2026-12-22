//! The picture of a finished game a player shares.

use adw::prelude::*;
use gtk::{gdk, graphene, gsk, pango};

use crate::board::{Board, GOLD, draw_layout};
use crate::game::{Game, HEIGHT, WIDTH};
use crate::translation::tr;

const CARD_WIDTH: f32 = 1200.0;
const CARD_HEIGHT: f32 = 630.0;
const CELL: i32 = 27;
const MARGIN: f32 = 45.0;

const EDGE: gdk::RGBA = gdk::RGBA::new(0.04, 0.055, 0.153, 1.0);
const MIDDLE: gdk::RGBA = gdk::RGBA::new(0.082, 0.098, 0.2, 1.0);
const DIMMED: gdk::RGBA = gdk::RGBA::new(1.0, 1.0, 1.0, 0.6);

/// Paints the board beside the results. `rank` is the place the score earned, in words,
/// and `daily` the date of a Daily Challenge.
pub fn render(
    board: &Board,
    game: &Game,
    rank: Option<&str>,
    daily: Option<&str>,
) -> Option<gdk::Texture> {
    let snapshot = gtk::Snapshot::new();
    let bounds = graphene::Rect::new(0.0, 0.0, CARD_WIDTH, CARD_HEIGHT);
    snapshot.append_linear_gradient(
        &bounds,
        &graphene::Point::new(0.0, 0.0),
        &graphene::Point::new(0.0, CARD_HEIGHT),
        &[
            gsk::ColorStop::new(0.0, EDGE),
            gsk::ColorStop::new(0.5, MIDDLE),
            gsk::ColorStop::new(1.0, EDGE),
        ],
    );

    snapshot.save();
    snapshot.translate(&graphene::Point::new(MARGIN, MARGIN));
    board.draw_game(&snapshot, game, CELL);
    snapshot.restore();

    let left = MARGIN * 2.0 + (WIDTH as i32 * CELL) as f32;
    let width = CARD_WIDTH - MARGIN - left;
    let write = |text: &str, pixels: f64, color: &gdk::RGBA, x: f32, y: f32, width: f32| {
        let layout = board.layout(text, pixels);
        layout.set_width(width as i32 * pango::SCALE);
        layout.set_alignment(pango::Alignment::Center);
        layout.set_ellipsize(pango::EllipsizeMode::End);
        draw_layout(&snapshot, &layout, color, x, y);
    };
    write("BIG BLOCKS", 72.0, &GOLD, left, 48.0, width);
    if let Some(rank) = rank {
        write(rank, 38.0, &GOLD, left, 150.0, width);
    }
    write(&tr("Score"), 28.0, &DIMMED, left, 222.0, width);
    let score = game.score.to_string();
    write(&score, 128.0, &gdk::RGBA::WHITE, left, 246.0, width);
    let results = [
        (tr("Level"), game.level),
        (tr("Lines"), game.lines),
        (tr("Max Combo"), game.max_combo),
    ];
    let column = width / results.len() as f32;
    for (index, (name, value)) in results.iter().enumerate() {
        let x = left + index as f32 * column;
        write(name, 26.0, &DIMMED, x, 430.0, column);
        write(
            &value.to_string(),
            48.0,
            &gdk::RGBA::WHITE,
            x,
            462.0,
            column,
        );
    }
    let bottom = MARGIN + (HEIGHT as i32 * CELL) as f32;
    let origin = daily.map_or_else(
        || "communitybig.org".to_owned(),
        |date| format!("{} {date} · communitybig.org", tr("Daily Challenge")),
    );
    write(&origin, 24.0, &DIMMED, left, bottom - 30.0, width);

    let renderer = board.native()?.renderer()?;
    Some(renderer.render_texture(snapshot.to_node()?, Some(&bounds)))
}
