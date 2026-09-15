use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Local};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use crate::downloader::queue::DownloadManager;
use crate::errors::AppError;
use crate::models::{CreateScheduleRequest, ScheduleStatus, ScheduledDownload, StartDownloadsRequest};

fn schedules_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|err| AppError::Message(err.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("schedules.json"))
}

pub fn load_schedules(app: &AppHandle) -> Vec<ScheduledDownload> {
    let Ok(path) = schedules_path(app) else {
        return Vec::new();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_schedules(app: &AppHandle, items: &[ScheduledDownload]) -> Result<(), AppError> {
    let path = schedules_path(app)?;
    std::fs::write(path, serde_json::to_string_pretty(items)?)?;
    Ok(())
}

pub fn create_schedule(
    app: &AppHandle,
    request: CreateScheduleRequest,
) -> Result<ScheduledDownload, AppError> {
    let when = DateTime::parse_from_rfc3339(request.starts_at.trim())
        .map_err(|_| AppError::Message("Choose a valid date and time.".into()))?;
    if when.with_timezone(&Local) <= Local::now() {
        return Err(AppError::Message(
            "The scheduled time must be in the future.".into(),
        ));
    }
    if request.videos.is_empty() {
        return Err(AppError::Message("Select at least one video.".into()));
    }
    let entry = ScheduledDownload {
        id: Uuid::new_v4().to_string(),
        starts_at: when.to_rfc3339(),
        format: request.format,
        quality: request.quality,
        videos: request.videos,
        status: ScheduleStatus::Pending,
        created_at: Local::now().to_rfc3339(),
    };
    let mut items = load_schedules(app);
    items.insert(0, entry.clone());
    save_schedules(app, &items)?;
    Ok(entry)
}

pub fn cancel_schedule(app: &AppHandle, id: &str) -> Result<(), AppError> {
    let mut items = load_schedules(app);
    if let Some(item) = items.iter_mut().find(|item| item.id == id) {
        if item.status == ScheduleStatus::Pending {
            item.status = ScheduleStatus::Cancelled;
        }
    }
    save_schedules(app, &items)
}

pub fn remove_schedule(app: &AppHandle, id: &str) -> Result<(), AppError> {
    let mut items = load_schedules(app);
    items.retain(|item| item.id != id);
    save_schedules(app, &items)
}

pub fn export_links_text(urls: &[String]) -> String {
    urls.iter()
        .map(|url| url.trim())
        .filter(|url| !url.is_empty())
        .collect::<Vec<_>>()
        .join("\r\n")
}

pub fn export_filename() -> String {
    format!("ytDownloader - {}.txt", Local::now().format("%d-%m-%Y"))
}

pub fn fire_due(app: &AppHandle, manager: &DownloadManager) -> usize {
    let mut items = load_schedules(app);
    let now = Local::now();
    let mut started = 0usize;
    for item in items.iter_mut() {
        if item.status != ScheduleStatus::Pending {
            continue;
        }
        let Ok(when) = DateTime::parse_from_rfc3339(&item.starts_at) else {
            continue;
        };
        if when.with_timezone(&Local) > now {
            continue;
        }
        item.status = ScheduleStatus::Running;
        manager.enqueue(StartDownloadsRequest {
            videos: item.videos.clone(),
            format: item.format.clone(),
            quality: item.quality.clone(),
        });
        item.status = ScheduleStatus::Completed;
        started += 1;
    }
    if started > 0 {
        let _ = save_schedules(app, &items);
    }
    started
}

pub fn spawn_schedule_loop(app: AppHandle, manager: Arc<DownloadManager>) {
    tauri::async_runtime::spawn(async move {
        loop {
            let started = fire_due(&app, &manager);
            if started > 0 {
                let _ = app.emit("schedule://updated", ());
                crate::show_notification(
                    &app,
                    "Scheduled download started",
                    &format!(
                        "{started} scheduled download{}",
                        if started == 1 { "" } else { "s" }
                    ),
                );
            }
            tokio::time::sleep(Duration::from_secs(15)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_filename_uses_app_name_and_date() {
        let name = export_filename();
        assert!(name.starts_with("ytDownloader - "));
        assert!(name.ends_with(".txt"));
    }

    #[test]
    fn export_links_keeps_one_url_per_line() {
        let text = export_links_text(&[
            " https://www.youtube.com/watch?v=aaa ".into(),
            "".into(),
            "https://www.youtube.com/playlist?list=PLtest".into(),
        ]);
        assert_eq!(
            text,
            "https://www.youtube.com/watch?v=aaa\r\nhttps://www.youtube.com/playlist?list=PLtest"
        );
    }
}
