//! Text people read, through the gettext catalogs the package installs.
//!
//! `locale/update.sh` extracts the literals handed to [`tr`] and [`ntr`].

use gtk::glib;

const DOMAIN: Option<&str> = Some("bigblocks");

pub fn tr(msgid: &str) -> String {
    glib::dgettext(DOMAIN, msgid).into()
}

/// The form of a message that goes with `count`, which replaces its `{count}`.
pub fn ntr(singular: &str, plural: &str, count: u32) -> String {
    glib::dngettext(DOMAIN, singular, plural, count.into()).replace("{count}", &count.to_string())
}
