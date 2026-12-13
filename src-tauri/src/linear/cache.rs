//! `cache.json`: the last progress fetched per Linear project, shown offline with its
//! age. Kept out of `config.json` so refreshes never rewrite the config.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::queries::ProjectProgress;

pub const CACHE_FILE: &str = "cache.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CacheEntry {
    /// When the data was fetched, in milliseconds since the Unix epoch.
    #[ts(type = "number")]
    pub fetched_at: u64,
    pub progress: ProjectProgress,
}

pub struct LinearCache {
    path: PathBuf,
    entries: Mutex<BTreeMap<String, CacheEntry>>,
}

impl LinearCache {
    /// Loads `dir/cache.json`; a missing or unreadable cache simply starts empty.
    pub fn load(dir: &Path) -> Self {
        let path = dir.join(CACHE_FILE);
        let entries = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self {
            path,
            entries: Mutex::new(entries),
        }
    }

    pub fn all(&self) -> BTreeMap<String, CacheEntry> {
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Stores an entry and writes the file atomically (temporary file, then rename).
    pub fn put(&self, project_id: &str, entry: CacheEntry) -> std::io::Result<()> {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.insert(project_id.to_owned(), entry);
        let bytes = serde_json::to_vec_pretty(&*entries)?;
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temp = self.path.with_extension("json.tmp");
        {
            let mut file = fs::File::create(&temp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
        }
        fs::rename(temp, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(at: u64) -> CacheEntry {
        CacheEntry {
            fetched_at: at,
            progress: ProjectProgress {
                milestones: vec![],
                done: 1,
                total: 2,
            },
        }
    }

    #[test]
    fn entries_survive_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        LinearCache::load(dir.path()).put("p1", entry(42)).unwrap();
        let reloaded = LinearCache::load(dir.path());
        assert_eq!(reloaded.all().get("p1"), Some(&entry(42)));
        assert!(!dir.path().join("cache.json.tmp").exists());
    }

    #[test]
    fn an_unreadable_cache_starts_empty() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(CACHE_FILE), "not json").unwrap();
        assert!(LinearCache::load(dir.path()).all().is_empty());
    }
}
