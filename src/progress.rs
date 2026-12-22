//! What the game remembers between runs besides the top scores: the achievements, the
//! best score of the day's challenge and whether the sound is off.

use std::io;
use std::path::Path;

use gtk::glib;

use crate::achievements::Achievement;
use crate::storage;

const FILE: &str = "progress";
const ACHIEVEMENTS: &str = "Achievements";
const DAILY: &str = "Daily Challenge";
const SOUND: &str = "Sound";

/// A key that is missing reads as nothing done yet.
#[derive(Default)]
pub struct Progress(glib::KeyFile);

impl Progress {
    pub fn load() -> io::Result<Self> {
        Self::load_from(&storage::path(FILE))
    }

    pub fn save(&self) -> io::Result<()> {
        storage::save(&storage::path(FILE), &self.0.to_data())
    }

    pub fn has(&self, achievement: Achievement) -> bool {
        self.0
            .boolean(ACHIEVEMENTS, achievement.key())
            .unwrap_or(false)
    }

    pub fn add(&self, achievement: Achievement) {
        self.0.set_boolean(ACHIEVEMENTS, achievement.key(), true);
    }

    pub fn is_muted(&self) -> bool {
        self.0.boolean(SOUND, "muted").unwrap_or(false)
    }

    pub fn set_muted(&self, muted: bool) {
        self.0.set_boolean(SOUND, "muted", muted);
    }

    /// The best score of `day`, 0 before its first game.
    pub fn daily_best(&self, day: u32) -> u32 {
        let saved = |key| self.0.uint64(DAILY, key).ok();
        if saved("day") != Some(day.into()) {
            return 0;
        }
        saved("best")
            .and_then(|best| best.try_into().ok())
            .unwrap_or(0)
    }

    pub fn set_daily_best(&self, day: u32, score: u32) {
        self.0.set_uint64(DAILY, "day", day.into());
        self.0.set_uint64(DAILY, "best", score.into());
    }

    fn load_from(file: &Path) -> io::Result<Self> {
        let parse = |text: &str| {
            let keys = glib::KeyFile::new();
            keys.load_from_data(text, glib::KeyFileFlags::NONE)
                .map_err(storage::damaged)?;
            Ok(Self(keys))
        };
        Ok(storage::load(file, parse)?.unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::storage::Scratch;

    #[test]
    fn saved_progress_reads_back() {
        let scratch = Scratch::new("progress");
        let file = scratch.0.join("progress");
        let progress = Progress::load_from(&file).unwrap();
        assert!(!progress.is_muted() && !progress.has(Achievement::KillNine));
        progress.set_muted(true);
        progress.add(Achievement::KillNine);
        progress.set_daily_best(20_261_222, 8400);
        storage::save(&file, &progress.0.to_data()).unwrap();

        let progress = Progress::load_from(&file).unwrap();
        assert!(progress.is_muted() && progress.has(Achievement::KillNine));
        assert!(!progress.has(Achievement::Uptime));
        assert_eq!(progress.daily_best(20_261_222), 8400);
        assert_eq!(progress.daily_best(20_261_223), 0);
    }

    #[test]
    fn damaged_progress_is_set_aside() {
        let scratch = Scratch::new("damaged-progress");
        let file = scratch.0.join("progress");
        fs::write(&file, "not a key file").unwrap();
        assert!(Progress::load_from(&file).is_err());
        assert!(!file.exists() && scratch.0.join("progress.damaged").exists());
    }
}
