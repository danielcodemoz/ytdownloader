use std::sync::Mutex;

use chrono::Local;
use tauri::{AppHandle, Emitter, Manager};

use crate::models::LogEntry;

pub struct LogStore {
    entries: Mutex<Vec<LogEntry>>,
}

impl LogStore {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(Vec::new()),
        }
    }

    pub fn push(&self, level: &str, message: &str) {
        if let Ok(mut entries) = self.entries.lock() {
            entries.push(LogEntry {
                timestamp: Local::now().to_rfc3339(),
                level: level.into(),
                message: message.into(),
            });
            if entries.len() > 500 {
                let extra = entries.len() - 500;
                entries.drain(0..extra);
            }
        }
    }

    pub fn list(&self) -> Vec<LogEntry> {
        self.entries.lock().map(|e| e.clone()).unwrap_or_default()
    }
}

pub fn log(app: &AppHandle, level: &str, message: &str) {
    if let Some(store) = app.try_state::<LogStore>() {
        store.push(level, message);
    }
    let _ = app.emit(
        "log://message",
        LogEntry {
            timestamp: Local::now().to_rfc3339(),
            level: level.into(),
            message: message.into(),
        },
    );
}
