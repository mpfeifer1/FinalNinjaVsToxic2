use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ResultRecord {
    pub complete: bool,
    pub score: u32,
    pub coins: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(from = "StoredProgress")]
pub struct Progress {
    pub unlocked: usize,
    pub muted: bool,
    pub effects_muted: bool,
    pub results: Vec<ResultRecord>,
}

#[derive(Deserialize)]
#[serde(default)]
struct StoredProgress {
    unlocked: usize,
    muted: bool,
    effects_muted: Option<bool>,
    results: Vec<ResultRecord>,
}

impl Default for StoredProgress {
    fn default() -> Self {
        let progress = Progress::default();
        Self {
            unlocked: progress.unlocked,
            muted: progress.muted,
            effects_muted: None,
            results: progress.results,
        }
    }
}

impl From<StoredProgress> for Progress {
    fn from(stored: StoredProgress) -> Self {
        Self {
            unlocked: stored.unlocked,
            muted: stored.muted,
            effects_muted: stored.effects_muted.unwrap_or(stored.muted),
            results: stored.results,
        }
    }
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            unlocked: 1,
            muted: false,
            effects_muted: false,
            results: vec![ResultRecord::default(); 20],
        }
    }
}

impl Progress {
    pub fn load(path: &Path) -> Self {
        let mut progress: Self = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        progress.unlocked = progress.unlocked.clamp(1, 20);
        progress.results.resize(20, ResultRecord::default());
        progress.results.truncate(20);
        progress
    }
    pub fn record(&mut self, level: usize, score: u32, coins: u32) {
        if !(1..=20).contains(&level) {
            return;
        }
        let record = &mut self.results[level - 1];
        record.complete = true;
        record.score = record.score.max(score);
        record.coins = record.coins.max(coins);
        self.unlocked = self.unlocked.max((level + 1).min(20));
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let parent = path.parent().ok_or("Save path has no parent")?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(
            &temporary,
            serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        fs::rename(&temporary, path).map_err(|e| format!("Cannot replace save: {e}"))
    }
}
