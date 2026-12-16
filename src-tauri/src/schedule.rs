use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Local};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use crate::downloader::queue::DownloadManager;
use crate::errors::AppError;
use crate::models::{
    CreateScheduleRequest, ScheduleStatus, ScheduledDownload, StartDownloadsRequest, VideoItem,
};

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

pub fn parse_schedule_urls(text: &str) -> Result<Vec<String>, AppError> {
    let urls = crate::sites::extract_supported_urls(text);
    if urls.is_empty() {
        return Err(AppError::Message(
            "Add at least one supported video, playlist or channel link.".into(),
        ));
    }
    Ok(urls)
}

pub fn is_due(starts_at: &str, now: DateTime<Local>, status: &ScheduleStatus) -> bool {
    if *status != ScheduleStatus::Pending {
        return false;
    }
    let Ok(when) = DateTime::parse_from_rfc3339(starts_at.trim()) else {
        return false;
    };
    when.with_timezone(&Local) <= now
}

pub fn create_schedule(
    app: &AppHandle,
    mut request: CreateScheduleRequest,
) -> Result<ScheduledDownload, AppError> {
    let when = DateTime::parse_from_rfc3339(request.starts_at.trim())
        .map_err(|_| AppError::Message("Choose a valid date and time.".into()))?;
    if when.with_timezone(&Local) <= Local::now() {
        return Err(AppError::Message(
            "The scheduled time must be in the future.".into(),
        ));
    }
    if request.videos.is_empty() {
        request.urls = parse_schedule_urls(&request.urls.join("\n"))?;
    } else if !request.urls.is_empty() {
        request.urls = parse_schedule_urls(&request.urls.join("\n")).unwrap_or_default();
    }
    let output_directory = request
        .output_directory
        .as_deref()
        .map(str::trim)
        .filter(|dir| !dir.is_empty())
        .map(ToString::to_string);
    let entry = ScheduledDownload {
        id: Uuid::new_v4().to_string(),
        starts_at: when.to_rfc3339(),
        format: request.format,
        quality: request.quality,
        videos: request.videos,
        urls: request.urls,
        output_directory,
        status: ScheduleStatus::Pending,
        created_at: Local::now().to_rfc3339(),
        error: None,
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

fn selectable(mut video: VideoItem) -> VideoItem {
    video.selected = true;
    video
}

async fn resolve_videos(app: &AppHandle, item: &ScheduledDownload) -> Result<Vec<VideoItem>, String> {
    if !item.videos.is_empty() {
        let ready: Vec<VideoItem> = item
            .videos
            .iter()
            .filter(|video| video.available)
            .cloned()
            .map(selectable)
            .collect();
        if ready.is_empty() {
            return Err("None of the scheduled videos can be downloaded.".into());
        }
        return Ok(ready);
    }
    let result = crate::downloader::metadata::MetadataService::analyze(
        app,
        item.urls.clone(),
        Vec::new(),
    )
    .await
    .map_err(|error| error.user_message())?;
    let ready: Vec<VideoItem> = result
        .videos
        .into_iter()
        .filter(|video| video.available)
        .map(selectable)
        .collect();
    if ready.is_empty() {
        let reason = result
            .warnings
            .into_iter()
            .next()
            .unwrap_or_else(|| "No videos were found for the scheduled links.".into());
        return Err(reason);
    }
    Ok(ready)
}

pub async fn fire_due(app: &AppHandle, manager: &DownloadManager) -> usize {
    let mut items = load_schedules(app);
    let now = Local::now();
    let due: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| is_due(&item.starts_at, now, &item.status))
        .map(|(index, _)| index)
        .collect();
    if due.is_empty() {
        return 0;
    }
    let mut started = 0usize;
    for index in due {
        let snapshot = items[index].clone();
        items[index].status = ScheduleStatus::Running;
        items[index].error = None;
        match resolve_videos(app, &snapshot).await {
            Ok(videos) => {
                let queued = manager.enqueue(StartDownloadsRequest {
                    videos,
                    format: snapshot.format.clone(),
                    quality: snapshot.quality.clone(),
                    output_directory: snapshot.output_directory.clone(),
                });
                if queued.is_empty() {
                    items[index].status = ScheduleStatus::Failed;
                    items[index].error = Some(
                        "Those videos are already in the download queue.".into(),
                    );
                } else {
                    items[index].status = ScheduleStatus::Completed;
                    items[index].error = None;
                    started += 1;
                }
            }
            Err(error) => {
                items[index].status = ScheduleStatus::Failed;
                items[index].error = Some(error.clone());
                crate::show_notification(&app, "Scheduled download failed", &error);
            }
        }
    }
    let _ = save_schedules(app, &items);
    started
}

pub fn spawn_schedule_loop(app: AppHandle, manager: Arc<DownloadManager>) {
    tauri::async_runtime::spawn(async move {
        loop {
            let started = fire_due(&app, &manager).await;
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
    fn due_check_accepts_only_pending_times_that_have_arrived() {
        let past = "2000-01-01T00:00:00+00:00";
        let future = "2999-01-01T00:00:00+00:00";
        let now = Local::now();
        assert!(is_due(past, now, &ScheduleStatus::Pending));
        assert!(!is_due(future, now, &ScheduleStatus::Pending));
        assert!(!is_due(past, now, &ScheduleStatus::Completed));
        assert!(!is_due(past, now, &ScheduleStatus::Cancelled));
        assert!(!is_due("not-a-date", now, &ScheduleStatus::Pending));
    }

    #[test]
    fn schedule_urls_keep_channels_playlists_and_singles() {
        let urls = parse_schedule_urls(
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ\nhttps://www.youtube.com/@SomeChannel/videos\nhttps://youtu.be/dQw4w9WgXcQ\nhttps://vimeo.com/123456789\nnot a link",
        )
        .unwrap();
        assert!(urls.iter().any(|url| url.contains("watch?v=dQw4w9WgXcQ")));
        assert!(urls.iter().any(|url| url.contains("@SomeChannel")));
        assert!(urls.iter().any(|url| url.contains("vimeo.com")));
        assert_eq!(urls.iter().filter(|url| url.contains("dQw4w9WgXcQ")).count(), 1);
        assert!(parse_schedule_urls("hello").is_err());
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
