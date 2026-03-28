use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub key: String,
    pub value: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub created: String,
    pub updated: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Store {
    entries: HashMap<String, Entry>,
    #[serde(skip)]
    path: PathBuf,
}

impl Store {
    pub fn load() -> Self {
        let path = data_path();
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(mut store) = serde_json::from_str::<Store>(&data) {
                store.path = path;
                return store;
            }
        }
        Store {
            entries: HashMap::new(),
            path,
        }
    }

    pub fn store(&mut self, key: String, value: String, tags: Vec<String>) {
        let now = Utc::now().to_rfc3339();
        let entry = self.entries.entry(key.clone()).or_insert_with(|| Entry {
            key: key.clone(),
            value: String::new(),
            tags: Vec::new(),
            created: now.clone(),
            updated: now.clone(),
        });
        entry.value = value;
        entry.tags = tags;
        entry.updated = now;
        self.save();
    }

    pub fn recall(&self, key: &str) -> Option<&Entry> {
        self.entries.get(key)
    }

    pub fn search(&self, query: &str) -> Vec<&Entry> {
        let q = query.to_lowercase();
        self.entries
            .values()
            .filter(|e| {
                e.key.to_lowercase().contains(&q)
                    || e.value.to_lowercase().contains(&q)
                    || e.tags.iter().any(|t| t.to_lowercase().contains(&q))
            })
            .collect()
    }

    pub fn list(&self, tag: Option<&str>) -> Vec<&Entry> {
        match tag {
            Some(t) => {
                let t = t.to_lowercase();
                self.entries
                    .values()
                    .filter(|e| e.tags.iter().any(|et| et.to_lowercase() == t))
                    .collect()
            }
            None => self.entries.values().collect(),
        }
    }

    pub fn forget(&mut self, key: &str) -> bool {
        let removed = self.entries.remove(key).is_some();
        if removed {
            self.save();
        }
        removed
    }

    fn save(&self) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(data) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&self.path, data);
        }
    }
}

fn data_path() -> PathBuf {
    dirs_or_default().join("memory.json")
}

fn dirs_or_default() -> PathBuf {
    if let Some(home) = home_dir() {
        home.join(".mcp-kit")
    } else {
        PathBuf::from(".mcp-kit")
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}
