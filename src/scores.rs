//! The five best scores, kept as one number per line in the user's data directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gtk::glib;

const COUNT: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TopScores([u32; COUNT]);

impl TopScores {
    /// Reads the saved scores, or those of the Qt version while there are none.
    /// A file it cannot read is renamed to end in `.damaged`, so the next save spares it.
    pub fn load() -> io::Result<Self> {
        let qt_settings = glib::user_config_dir().join("QtProject/Qml Runtime.conf");
        Self::load_from(&path(), &qt_settings)
    }

    pub fn save(&self) -> io::Result<()> {
        self.save_to(&path())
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
        let saved = read_existing(file)
            .and_then(|text| text.map(|text| Self::parse(text.lines())).transpose());
        match saved {
            Ok(Some(scores)) => return Ok(scores),
            Ok(None) => {}
            Err(error) => {
                fs::rename(file, file.with_added_extension("damaged"))?;
                return Err(error);
            }
        }
        let settings = read_existing(qt_settings)?.unwrap_or_default();
        settings
            .lines()
            .find_map(|line| line.strip_prefix("savedTopScores="))
            .map_or_else(|| Ok(Self::default()), |list| Self::parse(list.split(',')))
    }

    fn parse<'a>(numbers: impl Iterator<Item = &'a str>) -> io::Result<Self> {
        let scores = numbers
            .map(|number| number.trim().parse())
            .collect::<Result<Vec<u32>, _>>()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let mut scores: [u32; COUNT] = scores
            .try_into()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "expected five scores"))?;
        scores.sort_unstable_by(|a, b| b.cmp(a));
        Ok(Self(scores))
    }

    fn save_to(&self, file: &Path) -> io::Result<()> {
        if let Some(directory) = file.parent() {
            fs::create_dir_all(directory)?;
        }
        let temporary = file.with_added_extension("tmp");
        fs::write(
            &temporary,
            self.0.map(|score| format!("{score}\n")).concat(),
        )?;
        fs::rename(temporary, file)
    }
}

fn path() -> PathBuf {
    glib::user_data_dir().join("bigblocks/top-scores")
}

fn read_existing(file: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let directory =
                std::env::temp_dir().join(format!("bigblocks-{name}-{}", std::process::id()));
            fs::create_dir(&directory).unwrap();
            Self(directory)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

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
