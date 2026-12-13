use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::game::Difficulty;
use crate::ui::Theme;

const LEADERBOARD_LIMIT: usize = 10;
const DEFAULT_PLAYER: &str = "PLAYER";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BoardSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl BoardSize {
    pub const fn label(self) -> &'static str {
        match self {
            BoardSize::Small => "SMALL",
            BoardSize::Medium => "MEDIUM",
            BoardSize::Large => "LARGE",
        }
    }

    /// Playfield dimensions in cells (width, height).
    pub const fn dims(self) -> (i32, i32) {
        match self {
            BoardSize::Small => (24, 12),
            BoardSize::Medium => (30, 15),
            BoardSize::Large => (32, 16),
        }
    }

    pub const fn next(self) -> Self {
        match self {
            BoardSize::Small => BoardSize::Medium,
            BoardSize::Medium => BoardSize::Large,
            BoardSize::Large => BoardSize::Small,
        }
    }

    pub const fn previous(self) -> Self {
        match self {
            BoardSize::Small => BoardSize::Large,
            BoardSize::Medium => BoardSize::Small,
            BoardSize::Large => BoardSize::Medium,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreEntry {
    pub player: String,
    pub score: u32,
    pub difficulty: Difficulty,
    pub board_size: BoardSize,
    pub date: String,
}

impl Default for ScoreEntry {
    fn default() -> Self {
        Self {
            player: DEFAULT_PLAYER.to_string(),
            score: 0,
            difficulty: Difficulty::Normal,
            board_size: BoardSize::Medium,
            date: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BestScores {
    pub easy: u32,
    pub normal: u32,
    pub hard: u32,
}

impl BestScores {
    pub fn get(&self, difficulty: Difficulty) -> u32 {
        match difficulty {
            Difficulty::Easy => self.easy,
            Difficulty::Normal => self.normal,
            Difficulty::Hard => self.hard,
        }
    }

    pub fn set(&mut self, difficulty: Difficulty, score: u32) {
        match difficulty {
            Difficulty::Easy => self.easy = score,
            Difficulty::Normal => self.normal = score,
            Difficulty::Hard => self.hard = score,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub theme: Theme,
    pub sound: bool,
    pub animation: bool,
    pub difficulty: Difficulty,
    pub board_size: BoardSize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::Nokia,
            sound: true,
            animation: true,
            difficulty: Difficulty::Normal,
            board_size: BoardSize::Medium,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ScoreStore {
    pub best: BestScores,
    pub leaderboard: Vec<ScoreEntry>,
    pub settings: Settings,
}

impl ScoreStore {
    pub fn load() -> Self {
        let path = save_path();
        let Ok(text) = fs::read_to_string(&path) else {
            return Self::default();
        };

        serde_json::from_str(&text).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = save_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self)?;
        fs::write(path, text)
    }

    pub fn best(&self, difficulty: Difficulty) -> u32 {
        self.best.get(difficulty)
    }

    /// Records a finished run. Returns true if this is a new personal best for
    /// the chosen speed.
    pub fn record(
        &mut self,
        player: &str,
        score: u32,
        difficulty: Difficulty,
        board_size: BoardSize,
    ) -> bool {
        if score == 0 {
            return false;
        }

        let previous = self.best.get(difficulty);
        let is_best = score > previous;
        if is_best {
            self.best.set(difficulty, score);
        }

        self.leaderboard.push(ScoreEntry {
            player: player.to_string(),
            score,
            difficulty,
            board_size,
            date: today(),
        });
        self.leaderboard.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| b.date.cmp(&a.date))
                .then_with(|| b.player.cmp(&a.player))
        });
        self.leaderboard.truncate(LEADERBOARD_LIMIT);

        is_best
    }
}

pub fn save_path() -> PathBuf {
    let path = data_dir().join("scores.json");
    // One-time migration: if there is no save file in the current
    // (metopoe) folder yet but one exists in the legacy folder, copy it
    // over so existing scores and settings are preserved.
    if custom_data_dir().is_none() && !path.exists() {
        let legacy = legacy_data_dir().join("scores.json");
        if legacy != path && legacy.exists() {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::copy(&legacy, &path);
        }
    }
    path
}

fn custom_data_dir() -> Option<PathBuf> {
    // METOPOE_DATA_DIR is the current spelling; SNAKE3310_DATA_DIR is still
    // accepted so existing setups keep working.
    env::var_os("METOPOE_DATA_DIR")
        .or_else(|| env::var_os("SNAKE3310_DATA_DIR"))
        .map(PathBuf::from)
}

#[cfg(target_os = "windows")]
fn data_dir() -> PathBuf {
    if let Some(custom) = custom_data_dir() {
        return custom;
    }
    if let Some(appdata) = env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("metopoe");
    }
    home_dir().join(".metopoe")
}

#[cfg(target_os = "macos")]
fn data_dir() -> PathBuf {
    if let Some(custom) = custom_data_dir() {
        return custom;
    }
    home_dir()
        .join("Library")
        .join("Application Support")
        .join("metopoe")
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn data_dir() -> PathBuf {
    if let Some(custom) = custom_data_dir() {
        return custom;
    }
    if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(data_home).join("metopoe");
    }
    home_dir().join(".local").join("share").join("metopoe")
}

/// Folder used before the metopoe rename, kept only so existing save
/// files can be migrated one time (see `save_path`).
#[cfg(target_os = "windows")]
fn legacy_data_dir() -> PathBuf {
    if let Some(appdata) = env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("snake3310");
    }
    home_dir().join(".snake3310")
}

#[cfg(target_os = "macos")]
fn legacy_data_dir() -> PathBuf {
    home_dir()
        .join("Library")
        .join("Application Support")
        .join("snake3310")
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn legacy_data_dir() -> PathBuf {
    if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(data_home).join("snake3310");
    }
    home_dir().join(".local").join("share").join("snake3310")
}

fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn today() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let days = (seconds / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Howard Hinnant's civil-from-days algorithm.
fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_personal_best() {
        let mut store = ScoreStore::default();
        assert!(store.record("PLAYER", 12, Difficulty::Normal, BoardSize::Medium));
        assert!(!store.record("PLAYER", 11, Difficulty::Normal, BoardSize::Medium));
        assert_eq!(store.best(Difficulty::Normal), 12);
    }

    #[test]
    fn leaderboard_is_sorted_and_limited() {
        let mut store = ScoreStore::default();
        for score in 1..=15 {
            store.record("PLAYER", score, Difficulty::Easy, BoardSize::Small);
        }
        assert_eq!(store.leaderboard.len(), LEADERBOARD_LIMIT);
        assert_eq!(store.leaderboard[0].score, 15);
    }

    #[test]
    fn board_size_dimensions() {
        assert_eq!(BoardSize::Small.dims(), (24, 12));
        assert_eq!(BoardSize::Medium.dims(), (30, 15));
        assert_eq!(BoardSize::Large.dims(), (32, 16));
        assert_eq!(BoardSize::Small.next(), BoardSize::Medium);
        assert_eq!(BoardSize::Medium.previous(), BoardSize::Small);
    }

    #[test]
    fn civil_dates_are_sane() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(10_957), (2000, 1, 1));
    }
}
