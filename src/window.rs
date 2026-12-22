//! The window: the start page, the game with its side panel, and the dialogs.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use big_gtk_kit::alert::Alert;
use big_gtk_kit::timer::OnceTimer;
use gtk::{gdk, gio, glib};

use crate::block::PieceView;
use crate::board::{Board, Effect, GOLD, LIME, YELLOW};
use crate::card;
use crate::game::{Distro, FULL_POWER, Game, HEIGHT, Landing};
use crate::scores::TopScores;
use crate::translation::{ntr, tr};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Start,
    Playing,
    Paused,
    Over,
}

struct Ui {
    window: adw::ApplicationWindow,
    pages: gtk::Stack,
    banner: adw::Banner,
    pause_button: gtk::Button,
    menu_button: gtk::MenuButton,
    board: Board,
    panel: Panel,
    pause_veil: Veil,
    over_veil: Veil,
    rank: gtk::Label,
    game: Rc<RefCell<Game>>,
    scores: RefCell<TopScores>,
    phase: Cell<Phase>,
    gravity: OnceTimer,
}

pub fn open(app: &adw::Application) {
    let ui = Ui::new(app);
    ui.connect();
    ui.load_scores();
    ui.refresh();
    ui.window.present();
    // The window owns its state: every other closure holds it weakly.
    let owner = RefCell::new(Some(Rc::clone(&ui)));
    ui.pages.connect_destroy(move |_| {
        owner.take();
    });
}

impl Ui {
    fn new(app: &adw::Application) -> Rc<Self> {
        let game = Rc::new(RefCell::new(Game::new()));
        let board = Board::new(Rc::clone(&game));
        let panel = Panel::new();
        let rank = gtk::Label::builder()
            .css_classes(["title-2", "gold"])
            .visible(false)
            .build();
        let pause_veil = Veil::new(
            &tr("Paused"),
            None,
            &[
                tr("Pieces"),
                // Translators: times a clear left the board empty.
                tr("Perfect Clears"),
                // Translators: longest run of pieces in a row that cleared lines.
                tr("Max Combo"),
                // Translators: times the BigLinux power was used.
                tr("Super Uses"),
            ],
            &tr("Continue"),
        );
        let over_veil = Veil::new(
            &tr("Game Over"),
            Some(&rank),
            &[tr("Score"), tr("Level"), tr("Lines"), tr("Max Combo")],
            &tr("Play Again"),
        );
        over_veil.title.add_css_class("game-over");
        let share_button = gtk::Button::builder()
            // Translators: verb: opens the picture of the score to share it.
            .label(tr("Share"))
            .action_name("win.share")
            .focus_on_click(false)
            .css_classes(["pill"])
            .build();
        over_veil.buttons.append(&share_button);

        let table = gtk::Box::builder()
            .spacing(24)
            .halign(gtk::Align::Center)
            .margin_top(12)
            .margin_bottom(18)
            .margin_start(18)
            .margin_end(18)
            .build();
        table.append(&board);
        table.append(&panel.root);
        let play = gtk::Overlay::builder().child(&table).build();
        play.add_overlay(&pause_veil.root);
        play.add_overlay(&over_veil.root);

        let pages = gtk::Stack::builder()
            .transition_type(gtk::StackTransitionType::Crossfade)
            .build();
        pages.add_named(&start_page(), Some("start"));
        pages.add_named(&play, Some("play"));

        let pause_button = big_gtk_kit::tooltip::icon_button(
            "media-playback-pause-symbolic",
            &tr("Pause"),
            &["flat", "image-button"],
        );
        pause_button.set_action_name(Some("win.pause"));
        pause_button.set_focus_on_click(false);
        let menu_button =
            big_gtk_kit::tooltip::icon_menu_button("open-menu-symbolic", &tr("Main Menu"), &[]);
        menu_button.set_primary(true);
        let menu = gio::Menu::new();
        menu.append(Some(&tr("Top Scores")), Some("win.top-scores"));
        menu.append(Some(&tr("About Big Blocks")), Some("win.about"));
        menu_button.set_menu_model(Some(&menu));

        let header = big_gtk_kit::window_handle::header_bar(adw::HeaderBar::builder());
        header.pack_start(&pause_button);
        header.pack_end(&menu_button);
        let banner = adw::Banner::builder().button_label(tr("Dismiss")).build();
        let view = adw::ToolbarView::builder().content(&pages).build();
        view.add_top_bar(&header);
        view.add_top_bar(&banner);

        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Big Blocks")
            .default_width(680)
            .default_height(720)
            .content(&view)
            .build();
        window.add_css_class("bigblocks");

        Rc::new(Self {
            window,
            pages,
            banner,
            pause_button,
            menu_button,
            board,
            panel,
            pause_veil,
            over_veil,
            rank,
            game,
            scores: RefCell::default(),
            phase: Cell::new(Phase::Start),
            gravity: OnceTimer::new(),
        })
    }

    fn connect(self: &Rc<Self>) {
        let action = |name: &str, run: fn(&Rc<Self>)| {
            let action = gio::SimpleAction::new(name, None);
            let ui = Rc::downgrade(self);
            action.connect_activate(move |_, _| {
                if let Some(ui) = ui.upgrade() {
                    run(&ui);
                }
            });
            self.window.add_action(&action);
        };
        action("start", Self::start);
        action("pause", Self::toggle_pause);
        action("top-scores", Self::show_top_scores);
        action("about", Self::show_about);
        action("share", Self::show_share);
        self.pause_veil.button.set_action_name(Some("win.pause"));
        self.over_veil.button.set_action_name(Some("win.start"));

        self.banner
            .connect_button_clicked(|banner| banner.set_revealed(false));

        let ui = Rc::downgrade(self);
        self.window.connect_visible_dialog_notify(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.refresh();
            }
        });
        let ui = Rc::downgrade(self);
        self.menu_button.connect_active_notify(move |menu| {
            if let Some(ui) = ui.upgrade() {
                ui.refresh();
                if !menu.is_active() && ui.phase.get() != Phase::Start {
                    ui.board.grab_focus();
                }
            }
        });

        let keys = gtk::EventControllerKey::new();
        let ui = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, keycode, modifiers| {
            let shortcut = modifiers.intersects(
                gdk::ModifierType::CONTROL_MASK
                    | gdk::ModifierType::ALT_MASK
                    | gdk::ModifierType::SUPER_MASK,
            );
            match ui.upgrade() {
                Some(ui) if !shortcut && !ui.is_suspended() => ui.press(latin(key, keycode)),
                _ => glib::Propagation::Proceed,
            }
        });
        self.window.add_controller(keys);
    }

    fn load_scores(&self) {
        match TopScores::load() {
            Ok(scores) => *self.scores.borrow_mut() = scores,
            Err(error) => self.warn(
                &tr("Could not read the top scores: {error}")
                    .replace("{error}", &error.to_string()),
            ),
        }
    }

    fn warn(&self, message: &str) {
        self.banner.set_title(message);
        self.banner.set_revealed(true);
    }

    /// A dialog or the menu holds the game still.
    fn is_suspended(&self) -> bool {
        self.window.visible_dialog().is_some() || self.menu_button.is_active()
    }

    fn press(self: &Rc<Self>, key: gdk::Key) -> glib::Propagation {
        let phase = self.phase.get();
        match (key.to_lower(), phase) {
            (gdk::Key::Escape, Phase::Over) => self.set_phase(Phase::Start),
            (gdk::Key::Escape, _) => self.confirm_exit(),
            (gdk::Key::t, _) => self.show_top_scores(),
            (gdk::Key::p, Phase::Playing | Phase::Paused) => self.toggle_pause(),
            (gdk::Key::Return | gdk::Key::KP_Enter, Phase::Start | Phase::Over) => self.start(),
            (key, Phase::Playing) => return self.play(key),
            // A move that comes after the game ends does not walk to a button Space would press.
            (gdk::Key::Left | gdk::Key::Right | gdk::Key::Up | gdk::Key::Down, Phase::Over)
                if self.board.has_focus() => {}
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    }

    fn play(self: &Rc<Self>, key: gdk::Key) -> glib::Propagation {
        let landing = {
            let mut game = self.game.borrow_mut();
            match key {
                gdk::Key::Left => {
                    game.shift(-1);
                    None
                }
                gdk::Key::Right => {
                    game.shift(1);
                    None
                }
                gdk::Key::Up | gdk::Key::z => {
                    game.rotate();
                    None
                }
                gdk::Key::Down => game.soft_drop(),
                gdk::Key::c => {
                    game.hold();
                    None
                }
                gdk::Key::space => {
                    if game.use_power() {
                        self.board.play(Effect::Tint);
                        self.say(&tr("BIGLINUX SUPER MODE!"), GOLD, HEIGHT / 2);
                        None
                    } else {
                        Some(game.hard_drop())
                    }
                }
                _ => return glib::Propagation::Proceed,
            }
        };
        self.settle(landing);
        glib::Propagation::Stop
    }

    /// Shows what a move led to: cleared lines, and the end of the game.
    fn settle(self: &Rc<Self>, landing: Option<Landing>) {
        if let Some(landing) = landing {
            self.celebrate(&landing);
        }
        if self.game.borrow().is_over() {
            self.finish();
        } else {
            self.refresh();
        }
    }

    fn celebrate(&self, landing: &Landing) {
        let Some(&first) = landing.cleared.first() else {
            return;
        };
        for &row in &landing.cleared {
            self.board.play(Effect::Flash { row });
        }
        let (combo, level) = {
            let game = self.game.borrow();
            (game.combo, game.level)
        };
        let mut lines = ntr(
            "{count} LINE!",
            "{count} LINES!",
            landing.cleared.len() as u32,
        );
        if combo > 1 {
            // Translators: shown after "2 LINES!"; a run of pieces that cleared lines.
            let run = tr("COMBO x{combo}").replace("{combo}", &combo.to_string());
            lines = format!("{lines} {run}");
        }
        self.say(&lines, YELLOW, first);
        if landing.perfect {
            self.say(&tr("PERFECT CLEAR!"), GOLD, HEIGHT / 2 - 2);
        }
        if landing.level_up {
            self.say(
                &tr("LEVEL {level}!").replace("{level}", &level.to_string()),
                LIME,
                HEIGHT / 2,
            );
        }
    }

    fn say(&self, text: &str, color: gdk::RGBA, row: usize) {
        self.board.play(Effect::Words {
            text: text.to_owned(),
            color,
            row,
        });
        self.board
            .announce(text, gtk::AccessibleAnnouncementPriority::Medium);
    }

    fn start(self: &Rc<Self>) {
        *self.game.borrow_mut() = Game::new();
        self.board.clear_effects();
        self.set_phase(Phase::Playing);
    }

    fn toggle_pause(self: &Rc<Self>) {
        match self.phase.get() {
            Phase::Playing => self.set_phase(Phase::Paused),
            Phase::Paused => self.set_phase(Phase::Playing),
            Phase::Start | Phase::Over => {}
        }
    }

    fn finish(self: &Rc<Self>) {
        let score = self.game.borrow().score;
        let place = self.scores.borrow_mut().insert(score);
        self.rank.set_visible(place.is_some());
        if let Some(place) = place {
            self.rank.set_label(&match place {
                0 => tr("New Best Score!"),
                _ => {
                    // Translators: {place} is 2 to 5, a place among the five best scores.
                    tr("Top {place} Score!").replace("{place}", &(place + 1).to_string())
                }
            });
            if let Err(error) = self.scores.borrow().save() {
                self.warn(
                    &tr("Could not save the top scores: {error}")
                        .replace("{error}", &error.to_string()),
                );
            }
        }
        self.board.announce(
            &tr("Game over. Score {score}").replace("{score}", &score.to_string()),
            gtk::AccessibleAnnouncementPriority::High,
        );
        self.set_phase(Phase::Over);
    }

    /// The focus stays on the board under a veil, so a Space meant for the game
    /// does not press the veil's button.
    fn set_phase(self: &Rc<Self>, phase: Phase) {
        self.phase.set(phase);
        let page = if phase == Phase::Start {
            "start"
        } else {
            "play"
        };
        self.pages.set_visible_child_name(page);
        let (icon, label) = if phase == Phase::Paused {
            ("media-playback-start-symbolic", tr("Continue"))
        } else {
            ("media-playback-pause-symbolic", tr("Pause"))
        };
        self.pause_button.set_icon_name(icon);
        big_gtk_kit::tooltip::name_control(&self.pause_button, &label);
        if phase != Phase::Start {
            self.board.grab_focus();
        }
        self.refresh();
    }

    /// Brings every widget and the clock in line with the game.
    fn refresh(self: &Rc<Self>) {
        let phase = self.phase.get();
        let game = self.game.borrow();
        self.pause_button
            .set_visible(matches!(phase, Phase::Playing | Phase::Paused));
        self.pause_veil.root.set_visible(phase == Phase::Paused);
        self.over_veil.root.set_visible(phase == Phase::Over);
        self.pause_veil.set_values([
            game.pieces,
            game.perfect_clears,
            game.max_combo,
            game.power_uses,
        ]);
        self.over_veil
            .set_values([game.score, game.level, game.lines, game.max_combo]);
        self.panel.show(&game, self.scores.borrow().best());
        self.board.queue_draw();

        if phase != Phase::Playing || self.is_suspended() {
            self.gravity.cancel();
        } else if !self.gravity.is_pending() {
            let ui = Rc::downgrade(self);
            self.gravity.arm(game.drop_interval(), move || {
                if let Some(ui) = ui.upgrade() {
                    let landing = ui.game.borrow_mut().fall();
                    ui.settle(landing);
                }
            });
        }
    }

    /// The answer destroys the window: closing it is refused while a dialog is open.
    fn confirm_exit(self: &Rc<Self>) {
        let alert = Alert::new(
            Some(&self.window),
            Some(&tr("Exit Game?")),
            Some(&tr("Are you sure you want to quit?")),
        );
        // Translators: the letter after _ answers the question from the keyboard.
        let (no, yes) = (tr("_No"), tr("_Yes"));
        alert.add_responses(&[("no", &no), ("yes", &yes)]);
        let (no, yes) = (mnemonic(&no), mnemonic(&yes));
        alert.set_response_appearance("yes", adw::ResponseAppearance::Destructive);
        alert.set_default_response(Some("no"));
        alert.set_close_response("no");

        let keys = gtk::EventControllerKey::new();
        let window = self.window.downgrade();
        let asked = alert.downgrade();
        keys.connect_key_pressed(move |_, key, _, _| {
            let typed = key.to_lower().to_unicode();
            let is_yes = typed == yes || (typed == Some('y') && no != Some('y'));
            let is_no = typed == no || (typed == Some('n') && yes != Some('n'));
            if typed.is_none() || !(is_yes || is_no) {
                return glib::Propagation::Proceed;
            }
            if is_yes {
                if let Some(window) = window.upgrade() {
                    window.destroy();
                }
            } else if let Some(alert) = asked.upgrade() {
                alert.close();
            }
            glib::Propagation::Stop
        });
        alert.add_controller(keys.clone());

        let window = self.window.downgrade();
        alert.choose(move |response| {
            // `Alert` asks its next question on this same dialog.
            if let Some(dialog) = keys.widget() {
                dialog.remove_controller(&keys);
            }
            if response == "yes"
                && let Some(window) = window.upgrade()
            {
                window.destroy();
            }
        });
    }

    fn show_top_scores(self: &Rc<Self>) {
        if self.window.visible_dialog().is_some() {
            return;
        }
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .margin_top(12)
            .margin_bottom(24)
            .margin_start(18)
            .margin_end(18)
            .valign(gtk::Align::Start)
            .build();
        for (place, score) in self.scores.borrow().iter().enumerate() {
            let value = gtk::Label::builder()
                .label(score.to_string())
                .css_classes(["title-3", "numeric"])
                .build();
            let row = adw::ActionRow::builder()
                .title(format!("#{}", place + 1))
                .focusable(false)
                .build();
            if place == 0 {
                value.add_css_class("gold");
            }
            row.add_suffix(&value);
            list.append(&row);
        }
        let view = adw::ToolbarView::builder().content(&list).build();
        view.add_top_bar(&big_gtk_kit::window_handle::header_bar(
            adw::HeaderBar::builder(),
        ));
        big_gtk_kit::dialog::Dialog::builder(Some(&self.window))
            .title(tr("Top 5 Scores"))
            .content_width(360)
            .child(&view)
            .build()
            .present();
    }

    fn show_share(self: &Rc<Self>) {
        if self.phase.get() != Phase::Over || self.window.visible_dialog().is_some() {
            return;
        }
        let game = self.game.borrow();
        let rank = self.rank.is_visible().then(|| self.rank.label());
        let Some(picture) = card::render(&self.board, &game, rank.as_deref()) else {
            return;
        };
        let preview = gtk::Picture::builder()
            .paintable(&picture)
            .alternative_text(
                tr("Game over. Score {score}").replace("{score}", &game.score.to_string()),
            )
            .build();
        let copy_button = gtk::Button::builder()
            .label(tr("Copy Image"))
            .halign(gtk::Align::Center)
            .css_classes(["pill", "suggested-action"])
            .build();
        copy_button.connect_clicked(move |button| {
            button.clipboard().set_texture(&picture);
            let copied = tr("Image Copied");
            button.set_label(&copied);
            button.announce(&copied, gtk::AccessibleAnnouncementPriority::Medium);
        });
        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(18)
            .margin_top(6)
            .margin_bottom(24)
            .margin_start(18)
            .margin_end(18)
            .build();
        content.append(&preview);
        content.append(&copy_button);
        let view = adw::ToolbarView::builder().content(&content).build();
        view.add_top_bar(&big_gtk_kit::window_handle::header_bar(
            adw::HeaderBar::builder(),
        ));
        big_gtk_kit::dialog::Dialog::builder(Some(&self.window))
            .title(tr("Share Your Score"))
            .content_width(560)
            .child(&view)
            .build()
            .present();
    }

    fn show_about(self: &Rc<Self>) {
        adw::AboutDialog::builder()
            .application_name("Big Blocks")
            .application_icon(crate::APP_ID)
            .version(env!("CARGO_PKG_VERSION"))
            .developer_name("BigCommunity")
            .website("https://communitybig.org/")
            .issue_url("https://github.com/big-comm/bigblocks/issues")
            .license_type(gtk::License::MitX11)
            .build()
            .present(Some(&self.window));
    }
}

/// What each key does, as (action, keys).
fn controls_text() -> [(String, String); 9] {
    [
        (tr("Move"), "← →".to_owned()),
        (
            tr("Rotate"),
            // Translators: Z is a key, not to be translated.
            tr("↑ or Z"),
        ),
        // Translators: makes the falling piece go down faster.
        (tr("Soft Drop"), "↓".to_owned()),
        // Translators: makes the falling piece land at once.
        (tr("Hard Drop"), tr("Space")),
        // Translators: verb: keeps the falling piece aside for later.
        (tr("Hold"), "C".to_owned()),
        (tr("BigLinux Power"), tr("Space, when charged")),
        (tr("Pause"), "P".to_owned()),
        (tr("Top Scores"), "T".to_owned()),
        (
            tr("Exit"),
            // Translators: the Esc key, as keyboards of this language name it.
            tr("Esc"),
        ),
    ]
}

fn start_page() -> gtk::ScrolledWindow {
    let title = gtk::Label::builder()
        .label("BIG BLOCKS")
        .css_classes(["title-1", "gold"])
        .build();
    let subtitle = gtk::Label::builder()
        .label(tr("Powered by BigCommunity"))
        .css_classes(["dimmed"])
        .build();

    let pieces = gtk::Box::builder()
        .spacing(12)
        .halign(gtk::Align::Center)
        .build();
    for distro in Distro::ALL {
        let piece = PieceView::new(14);
        piece.show_piece(
            Some(distro),
            &tr("{name} piece").replace("{name}", distro.name()),
        );
        let name = gtk::Label::builder()
            .label(distro.name())
            .css_classes(["caption", "dimmed"])
            .build();
        let entry = gtk::Box::new(gtk::Orientation::Vertical, 6);
        entry.append(&piece);
        entry.append(&name);
        pieces.append(&entry);
    }

    let controls = gtk::Grid::builder()
        .column_spacing(24)
        .row_spacing(8)
        .halign(gtk::Align::Center)
        .build();
    for (row, (action, keys)) in (0..).zip(controls_text()) {
        let action = gtk::Label::builder()
            .label(&action)
            .xalign(0.0)
            .css_classes(["dimmed"])
            .build();
        let keys = gtk::Label::builder()
            .label(&keys)
            .xalign(0.0)
            .css_classes(["heading"])
            .build();
        controls.attach(&action, 0, row, 1, 1);
        controls.attach(&keys, 1, row, 1, 1);
    }
    controls.set_margin_top(18);
    controls.set_margin_bottom(18);
    let card = gtk::Box::builder().css_classes(["card"]).build();
    controls.set_hexpand(true);
    card.append(&controls);

    let start = gtk::Button::builder()
        .label(tr("Start Game"))
        .action_name("win.start")
        .halign(gtk::Align::Center)
        .css_classes(["pill", "suggested-action"])
        .build();

    let column = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(24)
        .valign(gtk::Align::Center)
        .margin_top(12)
        .margin_bottom(24)
        .margin_start(18)
        .margin_end(18)
        .build();
    let heading = gtk::Box::new(gtk::Orientation::Vertical, 6);
    heading.append(&title);
    heading.append(&subtitle);
    column.append(&heading);
    column.append(&pieces);
    column.append(&card);
    column.append(&start);
    let clamp = adw::Clamp::builder()
        .maximum_size(560)
        .child(&column)
        .build();
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&clamp)
        .build()
}

/// The game's key at the same place on a keyboard that types another alphabet.
fn latin(key: gdk::Key, keycode: u32) -> gdk::Key {
    let last_latin_letter = '\u{24f}';
    if key
        .to_unicode()
        .is_none_or(|typed| typed <= last_latin_letter)
    {
        return key;
    }
    match keycode {
        28 => gdk::Key::t,
        33 => gdk::Key::p,
        52 => gdk::Key::z,
        54 => gdk::Key::c,
        _ => key,
    }
}

/// The letter that stands after the underscore of a button's label.
fn mnemonic(label: &str) -> Option<char> {
    let (_, after) = label.split_once('_')?;
    after.chars().next()?.to_lowercase().next()
}

fn caption(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .css_classes(["caption-heading", "dimmed"])
        .build()
}

/// The numbers and pieces beside the board.
struct Panel {
    root: gtk::Box,
    score: gtk::Label,
    best: gtk::Label,
    level: gtk::Label,
    lines: gtk::Label,
    combo: gtk::Label,
    next: PieceView,
    held: PieceView,
    power: gtk::ProgressBar,
    power_hint: gtk::Label,
}

impl Panel {
    fn new() -> Self {
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(18)
            .width_request(200)
            .valign(gtk::Align::Center)
            .build();
        let number = |name: &str, class: &str| {
            let value = gtk::Label::builder()
                .xalign(0.0)
                .css_classes([class, "numeric"])
                .build();
            let column = gtk::Box::new(gtk::Orientation::Vertical, 3);
            column.append(&caption(name));
            column.append(&value);
            (column, value)
        };
        let pair = |first: &gtk::Box, second: &gtk::Box| {
            let row = gtk::Box::builder().spacing(12).homogeneous(true).build();
            row.append(first);
            row.append(second);
            row
        };
        let piece = |name: &str| {
            let view = PieceView::new(16);
            view.set_margin_top(6);
            view.set_margin_bottom(6);
            view.set_hexpand(true);
            let frame = gtk::Box::builder().css_classes(["card"]).build();
            frame.append(&view);
            let column = gtk::Box::new(gtk::Orientation::Vertical, 6);
            column.append(&caption(name));
            column.append(&frame);
            (column, view)
        };

        let (score_column, score) = number(&tr("Score"), "title-1");
        let (best_column, best) = number(&tr("Best"), "title-3");
        let (combo_column, combo) = number(&tr("Combo"), "title-3");
        let (level_column, level) = number(&tr("Level"), "title-3");
        let (lines_column, lines) = number(&tr("Lines"), "title-3");
        let (next_column, next) = piece(&tr("Next"));
        let (held_column, held) = piece(&tr("Hold (C)"));
        best.add_css_class("gold");

        let power = gtk::ProgressBar::builder()
            .show_text(true)
            .css_classes(["power"])
            .build();
        power.update_property(&[gtk::accessible::Property::Label(&tr("BigLinux Power"))]);
        let power_hint = gtk::Label::builder()
            .xalign(0.0)
            .css_classes(["caption"])
            .build();
        let power_column = gtk::Box::new(gtk::Orientation::Vertical, 6);
        let power_caption = caption(&tr("BigLinux Power"));
        power_caption.remove_css_class("dimmed");
        power_caption.add_css_class("gold");
        power_column.append(&power_caption);
        power_column.append(&power);
        power_column.append(&power_hint);

        root.append(&score_column);
        root.append(&pair(&best_column, &combo_column));
        root.append(&pair(&level_column, &lines_column));
        root.append(&pair(&next_column, &held_column));
        root.append(&power_column);
        Self {
            root,
            score,
            best,
            level,
            lines,
            combo,
            next,
            held,
            power,
            power_hint,
        }
    }

    fn show(&self, game: &Game, best: u32) {
        self.score.set_label(&format!("{:08}", game.score));
        self.best.set_label(&best.to_string());
        self.level.set_label(&game.level.to_string());
        self.lines.set_label(&game.lines.to_string());
        self.combo.set_label(&format!("x{}", game.combo));

        let next = game.next();
        self.next.show_piece(
            Some(next),
            &tr("Next piece: {name}").replace("{name}", next.name()),
        );
        let held = game.held();
        self.held.show_piece(
            held,
            &held.map_or_else(
                || tr("No held piece"),
                |distro| tr("Held piece: {name}").replace("{name}", distro.name()),
            ),
        );
        self.held
            .set_opacity(if game.can_hold() { 1.0 } else { 0.5 });

        let charged = game.power >= FULL_POWER;
        self.power
            .set_fraction(f64::from(game.power) / f64::from(FULL_POWER));
        self.power.set_text(Some(&format!("{}%", game.power)));
        self.power_hint.set_label(&if charged {
            tr("Press Space!")
        } else {
            tr("Clear lines to charge")
        });
        if charged {
            self.power_hint.add_css_class("ready");
        } else {
            self.power_hint.remove_css_class("ready");
        }
    }
}

/// A page laid over the board, with numbers and the ways on.
struct Veil {
    root: gtk::Box,
    title: gtk::Label,
    values: [gtk::Label; 4],
    button: gtk::Button,
    buttons: gtk::Box,
}

impl Veil {
    fn new(title: &str, note: Option<&gtk::Label>, names: &[String; 4], button: &str) -> Self {
        let title = gtk::Label::builder()
            .label(title)
            .css_classes(["title-1"])
            .build();
        let numbers = gtk::Grid::builder()
            .column_spacing(36)
            .row_spacing(12)
            .margin_top(18)
            .margin_bottom(18)
            .margin_start(24)
            .margin_end(24)
            .build();
        let values = std::array::from_fn(|row| {
            let name = gtk::Label::builder()
                .label(&names[row])
                .xalign(0.0)
                .css_classes(["dimmed"])
                .build();
            let value = gtk::Label::builder()
                .xalign(1.0)
                .hexpand(true)
                .css_classes(["heading", "numeric"])
                .build();
            numbers.attach(&name, 0, row as i32, 1, 1);
            numbers.attach(&value, 1, row as i32, 1, 1);
            value
        });
        let card = gtk::Box::builder().css_classes(["card"]).build();
        card.append(&numbers);
        let button = gtk::Button::builder()
            .label(button)
            .css_classes(["pill", "suggested-action"])
            .build();
        let buttons = gtk::Box::builder()
            .spacing(12)
            .halign(gtk::Align::Center)
            .build();
        buttons.append(&button);

        let column = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(24)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .hexpand(true)
            .build();
        column.append(&title);
        if let Some(note) = note {
            column.append(note);
        }
        column.append(&card);
        column.append(&buttons);
        let root = gtk::Box::builder()
            .css_classes(["veil"])
            .visible(false)
            .build();
        root.append(&column);
        Self {
            root,
            title,
            values,
            button,
            buttons,
        }
    }

    fn set_values(&self, values: [u32; 4]) {
        for (label, value) in self.values.iter().zip(values) {
            label.set_label(&value.to_string());
        }
    }
}
