use std::path::PathBuf;

use chrono::Local;
use tauri::{AppHandle, Manager};

use crate::errors::AppError;
use crate::models::{DownloadStatus, HistoryItem};
use crate::pdf;

fn history_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|err| AppError::Message(err.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("history.json"))
}

pub fn load_history(app: &AppHandle) -> Vec<HistoryItem> {
    let Ok(path) = history_path(app) else {
        return Vec::new();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_history(app: &AppHandle, items: &[HistoryItem]) -> Result<(), AppError> {
    let path = history_path(app)?;
    std::fs::write(path, serde_json::to_string(items)?)?;
    Ok(())
}

pub fn append_history(
    app: &AppHandle,
    title: &str,
    url: &str,
    status: DownloadStatus,
    file_path: Option<String>,
    thumbnail: Option<String>,
) {
    if matches!(
        status,
        DownloadStatus::Queued
            | DownloadStatus::Preparing
            | DownloadStatus::Downloading
            | DownloadStatus::Merging
            | DownloadStatus::Paused
    ) {
        return;
    }
    let mut items = load_history(app);
    items.insert(
        0,
        HistoryItem {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.into(),
            url: url.into(),
            date: Local::now().to_rfc3339(),
            status,
            file_path,
            thumbnail,
        },
    );
    items.truncate(200);
    let _ = save_history(app, &items);
}

pub fn clear_history(app: &AppHandle) -> Result<(), AppError> {
    save_history(app, &[])
}

pub fn export_history_pdf(app: &AppHandle, dest: &std::path::Path) -> Result<(), AppError> {
    let items = load_history(app);
    let bytes = pdf::render_history_pdf(&items)?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(dest, bytes)?;
    Ok(())
}
