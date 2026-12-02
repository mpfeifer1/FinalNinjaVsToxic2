use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

#[derive(Deserialize, Serialize)]
#[serde(default)]
pub struct Progress {
    pub clears: BTreeMap<String, u32>,
    pub wins: [u32; 2],
    pub muted: bool,
    pub show_fps: bool,
    #[serde(default)]
    pub engine_version: u32,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            clears: BTreeMap::new(),
            wins: [0; 2],
            muted: false,
            show_fps: true,
            engine_version: 1,
        }
    }
}

impl Progress {
    pub fn path() -> PathBuf {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("FinalNinjaVsToxic2")
            .join("crossover.json")
    }

    pub fn load() -> Self {
        fs::read(Self::path())
            .ok()
            .and_then(|bytes| Self::decode(&bytes).ok())
            .unwrap_or_default()
    }

    fn decode(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        let mut progress: Self = serde_json::from_slice(bytes)?;
        if progress.engine_version == 0 {
            for (key, ticks) in &mut progress.clears {
                if !key.starts_with("toxic-") {
                    *ticks = (u64::from(*ticks) * u64::from(crate::engine::TICK_RATE) / 25)
                        .min(u64::from(u32::MAX)) as u32;
                }
            }
            progress.engine_version = 1;
        }
        Ok(progress)
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::path();
        fs::create_dir_all(path.parent().ok_or("Missing save directory")?)
            .map_err(|e| e.to_string())?;
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(
            &temporary,
            serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        fs::rename(temporary, path).map_err(|e| e.to_string())
    }

    pub fn record(&mut self, key: String, ticks: u32) {
        self.clears
            .entry(key)
            .and_modify(|best| *best = (*best).min(ticks))
            .or_insert(ticks);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fps_toggle_persists_and_old_saves_default_to_visible() {
        let mut progress: Progress = serde_json::from_str("{\"wins\":[2,1]}").unwrap();
        assert!(progress.show_fps);
        progress.show_fps = false;
        progress.record("fusion-1".into(), 600);
        progress.record("fusion-1".into(), 700);
        let stored = serde_json::to_string(&progress).unwrap();
        let loaded: Progress = serde_json::from_str(&stored).unwrap();
        assert!(!loaded.show_fps);
        assert_eq!(loaded.wins, [2, 1]);
        assert_eq!(loaded.clears["fusion-1"], 600);
    }

    #[test]
    fn old_best_times_keep_their_duration_when_migrating_to_the_shared_clock() {
        let old = br#"{"clears":{"ninja-1":250,"fusion-1":500,"toxic-1-false":300},"wins":[2,1],"show_fps":false}"#;
        let progress = Progress::decode(old).unwrap();
        assert_eq!(progress.clears["ninja-1"], 300);
        assert_eq!(progress.clears["fusion-1"], 600);
        assert_eq!(progress.clears["toxic-1-false"], 300);
        let reloaded = Progress::decode(&serde_json::to_vec(&progress).unwrap()).unwrap();
        assert_eq!(reloaded.clears, progress.clears);
        assert_eq!(reloaded.wins, [2, 1]);
        assert!(!reloaded.show_fps);
    }
}
