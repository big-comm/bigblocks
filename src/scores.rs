//! The five best scores, kept as one number per line in the user's data directory.

use std::io;
use std::path::Path;

use gtk::glib;

use crate::storage;

const COUNT: usize = 5;
const FILE: &str = "top-scores";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TopScores([u32; COUNT]);

impl TopScores {
    /// Reads the saved scores, or those of the Qt version while there are none.
    pub fn load() -> io::Result<Self> {
        let qt_settings = glib::user_config_dir().join("QtProject/Qml Runtime.conf");
        Self::load_from(&storage::path(FILE), &qt_settings)
    }

    pub fn save(&self) -> io::Result<()> {
        self.save_to(&storage::path(FILE))
    }

    pub fn iter(&self) -> impl Iterator<Item = u32> {
        self.0.into_iter()
    }

    pub fn best(&self) -> u32 {
        self.0[0]
    }

    /// Adds a score that earns a place and returns that place, from 0.
    pub fn insert(&mut self, score: u32) -> Option<usize> {
        let place = self.0.iter().position(|&saved| score > saved)?;
        self.0[place..].rotate_right(1);
        self.0[place] = score;
        Some(place)
    }

    fn load_from(file: &Path, qt_settings: &Path) -> io::Result<Self> {
        if let Some(scores) = storage::load(file, |text| Self::parse(text.lines()))? {
            return Ok(scores);
        }
        let settings = storage::read(qt_settings)?.unwrap_or_default();
        settings
            .lines()
            .find_map(|line| line.strip_prefix("savedTopScores="))
            .map_or_else(|| Ok(Self::default()), |list| Self::parse(list.split(',')))
    }

    fn parse<'a>(numbers: impl Iterator<Item = &'a str>) -> io::Result<Self> {
        let scores = numbers
            .map(|number| number.trim().parse())
            .collect::<Result<Vec<u32>, _>>()
            .map_err(storage::damaged)?;
        let mut scores: [u32; COUNT] = scores
            .try_into()
            .map_err(|_| storage::damaged("expected five scores"))?;
        scores.sort_unstable_by(|a, b| b.cmp(a));
        Ok(Self(scores))
    }

    fn save_to(&self, file: &Path) -> io::Result<()> {
        storage::save(file, &self.0.map(|score| format!("{score}\n")).concat())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::storage::Scratch;

    #[test]
    fn insert_keeps_best_five() {
        let mut scores = TopScores([500, 400, 300, 200, 100]);
        assert_eq!(scores.insert(350), Some(2));
        assert_eq!(scores.insert(100), None);
        assert_eq!(scores, TopScores([500, 400, 350, 300, 200]));
        assert_eq!(TopScores::default().insert(0), None);
    }

    #[test]
    fn saved_scores_replace_qt_ones() {
        let scratch = Scratch::new("import");
        let (file, qt) = (scratch.0.join("data/top-scores"), scratch.0.join("qt.conf"));
        assert_eq!(
            TopScores::load_from(&file, &qt).unwrap(),
            TopScores::default()
        );
        fs::write(
            &qt,
            "[General]\nsavedTopScores=8188, 12, 0, 0, 0\n\n[Other]\nbest=78\n",
        )
        .unwrap();
        let mut scores = TopScores::load_from(&file, &qt).unwrap();
        assert_eq!(scores, TopScores([8188, 12, 0, 0, 0]));
        scores.insert(9000);
        scores.save_to(&file).unwrap();
        assert_eq!(TopScores::load_from(&file, &qt).unwrap(), scores);
    }

    #[test]
    fn damaged_file_is_set_aside() {
        let scratch = Scratch::new("damaged");
        let (file, qt) = (scratch.0.join("top-scores"), scratch.0.join("qt.conf"));
        for text in ["", "1\n2\n3\n", "1\n2\nx\n4\n5\n"] {
            fs::write(&file, text).unwrap();
            let error = TopScores::load_from(&file, &qt).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{text:?}");
            TopScores::default().save_to(&file).unwrap();
            let damaged = scratch.0.join("top-scores.damaged");
            assert_eq!(fs::read_to_string(damaged).unwrap(), text);
        }
    }
}
