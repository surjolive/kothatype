//! Recent dictation history, JSON-compatible with the Python app
//! (%APPDATA%\KothaType\history.json, newest first, last 20, local only).
//!
//! Developer: surjolive (https://github.com/surjolive)

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::settings::app_data_dir;

pub const MAX_ITEMS: usize = 20;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryItem {
    pub text: String,
    #[serde(default)]
    pub time: i64,
}

pub struct HistoryStore {
    pub path: PathBuf,
    pub max_items: usize,
}

impl HistoryStore {
    pub fn new(path: Option<PathBuf>) -> HistoryStore {
        HistoryStore {
            path: path.unwrap_or_else(|| app_data_dir().join("history.json")),
            max_items: MAX_ITEMS,
        }
    }

    pub fn load(&self) -> Vec<HistoryItem> {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(t) => t,
            Err(_) => return Vec::new(),
        };
        serde_json::from_str::<Vec<HistoryItem>>(&text).unwrap_or_default()
    }

    pub fn add(&self, text: &str) -> Vec<HistoryItem> {
        let text = text.trim();
        let mut items = self.load();
        if text.is_empty() {
            return items;
        }
        if items.first().map(|i| i.text.as_str()) == Some(text) {
            return items; // no consecutive duplicates
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        items.insert(0, HistoryItem { text: text.to_string(), time: now });
        items.truncate(self.max_items);
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(data) = serde_json::to_string_pretty(&items) {
            let _ = std::fs::write(&self.path, data);
        }
        items
    }

    pub fn last(&self) -> String {
        self.load().first().map(|i| i.text.clone()).unwrap_or_default()
    }

    pub fn clear(&self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_last_clear_and_dedupe() {
        let dir = std::env::temp_dir().join(format!("kothatype-hist-{}", std::process::id()));
        let store = HistoryStore::new(Some(dir.join("history.json")));
        store.add("আমি ভালো");
        store.add("আমি ভালো"); // duplicate ignored
        store.add("hello");
        assert_eq!(store.load().len(), 2);
        assert_eq!(store.last(), "hello");
        store.clear();
        assert_eq!(store.last(), "");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
