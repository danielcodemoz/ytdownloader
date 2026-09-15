use std::path::PathBuf;
use std::time::Duration;

use chrono::Local;
use tauri::{AppHandle, Emitter, Manager};

use crate::downloader::metadata::MetadataService;
use crate::downloader::queue::DownloadManager;
use crate::errors::AppError;
use crate::models::{
    StartDownloadsRequest, VideoItem, WatchNotice, WatchPlaylistRequest, WatchedPlaylist,
};

fn watch_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|err| AppError::Message(err.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("watched.json"))
}

pub fn load_watched(app: &AppHandle) -> Vec<WatchedPlaylist> {
    let Ok(path) = watch_path(app) else {
        return Vec::new();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_watched(app: &AppHandle, items: &[WatchedPlaylist]) -> Result<(), AppError> {
    let path = watch_path(app)?;
    std::fs::write(path, serde_json::to_string_pretty(items)?)?;
    Ok(())
}

pub fn upsert_watch(app: &AppHandle, request: WatchPlaylistRequest) -> Result<WatchedPlaylist, AppError> {
    let mut items = load_watched(app);
    let entry = WatchedPlaylist {
        id: request.id.clone(),
        title: request.title,
        url: request.url,
        seen_ids: request.video_ids,
        auto_download: request.auto_download,
        format: request.format,
        quality: request.quality,
        last_checked: Some(Local::now().to_rfc3339()),
    };
    if let Some(existing) = items.iter_mut().find(|item| item.id == request.id) {
        existing.title = entry.title.clone();
        existing.url = entry.url.clone();
        existing.seen_ids = entry.seen_ids.clone();
        existing.auto_download = entry.auto_download;
        existing.format = entry.format.clone();
        existing.quality = entry.quality.clone();
        existing.last_checked = entry.last_checked.clone();
    } else {
        items.push(entry.clone());
    }
    save_watched(app, &items)?;
    Ok(entry)
}

pub fn remove_watch(app: &AppHandle, id: &str) -> Result<(), AppError> {
    let mut items = load_watched(app);
    items.retain(|item| item.id != id);
    save_watched(app, &items)
}

pub fn set_auto_download(app: &AppHandle, id: &str, enabled: bool) -> Result<(), AppError> {
    let mut items = load_watched(app);
    if let Some(item) = items.iter_mut().find(|item| item.id == id) {
        item.auto_download = enabled;
    }
    save_watched(app, &items)
}

pub async fn check_watched(
    app: &AppHandle,
    manager: &DownloadManager,
) -> Result<Vec<WatchNotice>, AppError> {
    let items = load_watched(app);
    let mut notices = Vec::new();
    let mut updated = items.clone();
    for playlist in updated.iter_mut() {
        match MetadataService::analyze(app, vec![playlist.url.clone()], Vec::new()).await {
            Ok(result) => {
                let new_videos: Vec<VideoItem> = result
                    .videos
                    .into_iter()
                    .filter(|video| video.available && !playlist.seen_ids.iter().any(|id| id == &video.id))
                    .collect();
                playlist.last_checked = Some(Local::now().to_rfc3339());
                if let Some(summary) = result.playlists.first() {
                    playlist.title = summary.title.clone();
                }
                if new_videos.is_empty() {
                    continue;
                }
                for video in &new_videos {
                    playlist.seen_ids.push(video.id.clone());
                }
                let mut auto_queued = false;
                if playlist.auto_download {
                    manager.enqueue(StartDownloadsRequest {
                        videos: new_videos.clone(),
                        format: playlist.format.clone(),
                        quality: playlist.quality.clone(),
                    });
                    auto_queued = true;
                }
                let notice = WatchNotice {
                    playlist: playlist.clone(),
                    videos: new_videos,
                    auto_queued,
                };
                crate::show_notification(
                    app,
                    "New videos",
                    &format!(
                        "{} new video(s) in {}",
                        notice.videos.len(),
                        notice.playlist.title
                    ),
                );
                let _ = app.emit("watch://new", notice.clone());
                notices.push(notice);
            }
            Err(_) => {
                playlist.last_checked = Some(Local::now().to_rfc3339());
            }
        }
    }
    let _ = save_watched(app, &updated);
    Ok(notices)
}

pub fn spawn_watch_loop(app: AppHandle, manager: std::sync::Arc<DownloadManager>) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(15)).await;
        loop {
            let _ = check_watched(&app, &manager).await;
            tokio::time::sleep(Duration::from_secs(20 * 60)).await;
        }
    });
}
