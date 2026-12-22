//! Big Blocks: a falling-block puzzle with Linux distributions for pieces.
//!
//! - `game`: the rules
//! - `scores`: the five best scores on disk
//! - `translation`: the text people read, in their language
//! - `block`, `board`: what is painted
//! - `window`: the pages, the keyboard and the clock that drives a game

mod block;
mod board;
mod game;
mod scores;
mod translation;
mod window;

use adw::prelude::*;
use gtk::glib;

const APP_ID: &str = "org.communitybig.bigblocks";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_startup(|_| {
        big_gtk_kit::install();
        big_gtk_kit::css::install(
            include_str!("style.css"),
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
    });
    app.connect_activate(|app| match app.active_window() {
        Some(window) => window.present(),
        None => window::open(app),
    });
    app.run()
}
