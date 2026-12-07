use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

const MAX_METRIC_ENTRIES: usize = 1_000;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MetricEntry {
    pub timestamp: u64,
    pub name: String,
    pub value: f64,
    pub metadata: HashMap<String, String>,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct MetricsState {
    pub entries: Vec<MetricEntry>,
}

impl MetricsState {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn record(&mut self, name: &str, value: f64, metadata: HashMap<String, String>) {
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        self.entries.push(MetricEntry {
            timestamp,
            name: name.to_string(),
            value,
            metadata,
        });
        if self.entries.len() > MAX_METRIC_ENTRIES {
            let excess = self.entries.len() - MAX_METRIC_ENTRIES;
            self.entries.drain(..excess);
        }
    }

    pub fn get_summary(&self) -> HashMap<String, f64> {
        let mut summary = HashMap::new();
        for entry in &self.entries {
            *summary.entry(entry.name.clone()).or_insert(0.0) += entry.value;
        }
        summary
    }
}

pub static METRICS: OnceLock<Mutex<MetricsState>> = OnceLock::new();

pub fn init_metrics() {
    METRICS.get_or_init(|| Mutex::new(MetricsState::new()));
}

pub fn record(name: &str, value: f64, metadata: HashMap<String, String>) {
    if let Some(m) = METRICS.get() {
        let mut state = m.lock().unwrap();
        state.record(name, value, metadata);
    }
}

pub fn save_metrics(path: &str) -> Result<(), String> {
    if let Some(m) = METRICS.get() {
        let state = m.lock().unwrap();
        let data = serde_json::to_string_pretty(&*state).map_err(|e| e.to_string())?;
        fs::write(path, data).map_err(|e| e.to_string())?;
        Ok(())
    } else {
        Err("Metrics not initialized".to_string())
    }
}
