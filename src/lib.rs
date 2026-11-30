// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS reflector — mirror reflector service.
//!
//! Automatically finds and ranks the fastest mirrors based on
//! latency and throughput.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ReflectorError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Command failed: {0}")]
    CommandFailed(String),
}

/// Mirror entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mirror {
    /// Mirror URL.
    pub url: String,
    /// Country code.
    pub country: Option<String>,
    /// Protocol (https, http, rsync).
    pub protocol: String,
    /// Score (lower is better).
    pub score: f64,
    /// Latency in ms.
    pub latency_ms: Option<u64>,
    /// Last tested time.
    pub last_tested: Option<DateTime<Utc>>,
}

/// Reflector configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReflectorConfig {
    /// Protocol to use.
    pub protocol: String,
    /// Country code filter.
    pub country: Option<String>,
    /// Sort method (rate, latency, combined).
    pub sort_by: String,
    /// Number of mirrors to keep.
    pub keep: usize,
    /// Update interval in hours.
    pub update_interval: u32,
}

impl Default for ReflectorConfig {
    fn default() -> Self {
        Self {
            protocol: "https".to_string(),
            country: None,
            sort_by: "rate".to_string(),
            keep: 5,
            update_interval: 24,
        }
    }
}

/// Reflector state.
pub struct ReflectorManager {
    /// Configuration.
    pub config: ReflectorConfig,
    /// Mirrors keyed by URL.
    pub mirrors: HashMap<String, Mirror>,
    /// Last update time.
    pub last_update: Option<DateTime<Utc>>,
    /// Mirrorlist path.
    pub mirrorlist_path: PathBuf,
    /// State file path.
    pub state_path: PathBuf,
}

impl ReflectorManager {
    /// Creates a new manager, loading state if present.
    pub fn new(state_path: PathBuf, mirrorlist_path: PathBuf) -> Result<Self, ReflectorError> {
        let mut config = ReflectorConfig::default();
        let mut mirrors = HashMap::new();
        let mut last_update = None;

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                config: ReflectorConfig,
                mirrors: Vec<Mirror>,
                last_update: Option<DateTime<Utc>>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                config = p.config;
                for m in p.mirrors {
                    mirrors.insert(m.url.clone(), m);
                }
                last_update = p.last_update;
            }
        }

        Ok(Self {
            config,
            mirrors,
            last_update,
            mirrorlist_path,
            state_path,
        })
    }

    /// Persists state to disk.
    pub fn save(&self) -> Result<(), ReflectorError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            config: &'a ReflectorConfig,
            mirrors: Vec<&'a Mirror>,
            last_update: Option<DateTime<Utc>>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            config: &self.config,
            mirrors: self.mirrors.values().collect(),
            last_update: self.last_update,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    /// Adds a mirror.
    pub fn add_mirror(&mut self, mirror: Mirror) {
        self.mirrors.insert(mirror.url.clone(), mirror);
    }

    /// Removes a mirror.
    pub fn remove_mirror(&mut self, url: &str) {
        self.mirrors.remove(url);
    }

    /// Gets a mirror.
    pub fn get_mirror(&self, url: &str) -> Option<&Mirror> {
        self.mirrors.get(url)
    }

    /// Lists all mirrors sorted by score.
    pub fn list_mirrors(&self) -> Vec<&Mirror> {
        let mut list: Vec<_> = self.mirrors.values().collect();
        list.sort_by(|a, b| {
            a.score
                .partial_cmp(&b.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        list
    }

    /// Updates configuration.
    pub fn set_config(&mut self, config: ReflectorConfig) {
        self.config = config;
    }

    /// Returns the top N mirrors.
    pub fn top_mirrors(&self, n: usize) -> Vec<&Mirror> {
        self.list_mirrors().into_iter().take(n).collect()
    }

    /// Marks as updated.
    pub fn mark_updated(&mut self) {
        self.last_update = Some(Utc::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("reflector.json");
        let mirrorlist_path = temp_dir.path().join("mirrorlist");
        let mgr = ReflectorManager::new(state_path, mirrorlist_path).unwrap();
        assert_eq!(mgr.mirrors.len(), 0);
        assert_eq!(mgr.config.protocol, "https");
    }

    #[test]
    fn test_mirror_creation() {
        let mirror = Mirror {
            url: "https://example.com".to_string(),
            country: Some("US".to_string()),
            protocol: "https".to_string(),
            score: 100.0,
            latency_ms: Some(50),
            last_tested: Some(Utc::now()),
        };
        assert_eq!(mirror.url, "https://example.com");
        assert_eq!(mirror.country, Some("US".to_string()));
    }

    #[test]
    fn test_add_and_remove_mirror() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("reflector.json");
        let mirrorlist_path = temp_dir.path().join("mirrorlist");
        let mut mgr = ReflectorManager::new(state_path, mirrorlist_path).unwrap();
        let mirror = Mirror {
            url: "https://example.com".to_string(),
            country: None,
            protocol: "https".to_string(),
            score: 100.0,
            latency_ms: None,
            last_tested: None,
        };
        mgr.add_mirror(mirror);
        assert_eq!(mgr.mirrors.len(), 1);
        mgr.remove_mirror("https://example.com");
        assert_eq!(mgr.mirrors.len(), 0);
    }

    #[test]
    fn test_top_mirrors() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("reflector.json");
        let mirrorlist_path = temp_dir.path().join("mirrorlist");
        let mut mgr = ReflectorManager::new(state_path, mirrorlist_path).unwrap();

        mgr.add_mirror(Mirror {
            url: "https://slow.com".to_string(),
            country: None,
            protocol: "https".to_string(),
            score: 200.0,
            latency_ms: None,
            last_tested: None,
        });
        mgr.add_mirror(Mirror {
            url: "https://fast.com".to_string(),
            country: None,
            protocol: "https".to_string(),
            score: 50.0,
            latency_ms: None,
            last_tested: None,
        });

        let top = mgr.top_mirrors(1);
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].url, "https://fast.com");
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("reflector.json");
        let mirrorlist_path = temp_dir.path().join("mirrorlist");
        let mut mgr = ReflectorManager::new(state_path.clone(), mirrorlist_path.clone()).unwrap();
        mgr.add_mirror(Mirror {
            url: "https://example.com".to_string(),
            country: None,
            protocol: "https".to_string(),
            score: 100.0,
            latency_ms: None,
            last_tested: None,
        });
        mgr.save().unwrap();

        let loaded = ReflectorManager::new(state_path, mirrorlist_path).unwrap();
        assert_eq!(loaded.mirrors.len(), 1);
    }
}
