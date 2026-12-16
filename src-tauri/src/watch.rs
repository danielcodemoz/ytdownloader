use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use chrono::Local;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::downloader::metadata::MetadataService;
use crate::downloader::output::{expected_output_dir, usable_playlist_title};
use crate::downloader::queue::DownloadManager;
use crate::errors::AppError;
use crate::models::{
    DownloadTask, StartDownloadsRequest, WatchNotice, WatchPlaylistRequest, WatchedPlaylist,
};

// File mutations are short and synchronous. Never hold this guard over a probe.
static STORE_LOCK: Mutex<()> = Mutex::new(());
static CHECK_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WatchStore {
    #[serde(default)]
    paused: bool,
    #[serde(default)]
    items: Vec<WatchedPlaylist>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedWatches {
    Legacy(Vec<WatchedPlaylist>),
    Current(WatchStore),
}

fn decode_store(raw: &str) -> Result<WatchStore, AppError> {
    Ok(match serde_json::from_str::<SavedWatches>(raw)? {
        SavedWatches::Legacy(items) => WatchStore {
            items,
            paused: false,
        },
        SavedWatches::Current(store) => store,
    })
}

fn watch_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|err| AppError::Message(err.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("watched.json"))
}

fn read_store(app: &AppHandle) -> Result<WatchStore, AppError> {
    match std::fs::read_to_string(watch_path(app)?) {
        Ok(raw) => decode_store(&raw),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(WatchStore::default()),
        Err(error) => Err(error.into()),
    }
}

fn mutate_store<T>(
    app: &AppHandle,
    update: impl FnOnce(&mut WatchStore) -> T,
) -> Result<T, AppError> {
    let _guard = STORE_LOCK.lock().unwrap();
    let mut store = read_store(app)?;
    let result = update(&mut store);
    let path = watch_path(app)?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, serde_json::to_string_pretty(&store)?)?;
    std::fs::rename(temp, path)?;
    Ok(result)
}

fn destination(base: &str, title: &str, id: &str) -> String {
    let folder = usable_playlist_title(Some(title))
        .unwrap_or_else(|| crate::downloader::output::safe_media_basename(id, "playlist", id));
    PathBuf::from(base)
        .join(folder)
        .to_string_lossy()
        .into_owned()
}

/// Migrate before title refresh, so a renamed playlist cannot change its folder.
fn pin_missing_directories(app: &AppHandle, store: &mut WatchStore) {
    let settings = crate::settings::load_settings(app);
    for item in &mut store.items {
        if item
            .output_dir
            .as_deref()
            .map_or(true, |dir| dir.trim().is_empty())
        {
            item.output_dir = Some(destination(
                &settings.download_directory,
                &item.title,
                &item.id,
            ));
        }
    }
}

pub fn load_watched(app: &AppHandle) -> Vec<WatchedPlaylist> {
    // Persist legacy destinations on their first use, including manual queues.
    mutate_store(app, |store| {
        pin_missing_directories(app, store);
        store.items.clone()
    })
    .unwrap_or_default()
}

pub fn is_paused(app: &AppHandle) -> Result<bool, AppError> {
    let _guard = STORE_LOCK.lock().unwrap();
    Ok(read_store(app)?.paused)
}

pub fn set_global_paused(app: &AppHandle, paused: bool) -> Result<(), AppError> {
    mutate_store(app, |store| store.paused = paused)
}

pub fn set_paused(app: &AppHandle, id: &str, paused: bool) -> Result<(), AppError> {
    mutate_store(app, |store| {
        if let Some(item) = store.items.iter_mut().find(|item| item.id == id) {
            item.paused = paused;
        }
    })
}

pub fn upsert_watch(
    app: &AppHandle,
    request: WatchPlaylistRequest,
    tasks: &[DownloadTask],
) -> Result<WatchedPlaylist, AppError> {
    let settings = crate::settings::load_settings(app);
    let previous_dir = tasks
        .iter()
        .find(|task| task.playlist_id.as_deref() == Some(request.id.as_str()))
        .map(|task| {
            expected_output_dir(&settings, task)
                .to_string_lossy()
                .into_owned()
        })
        .or_else(|| {
            crate::history::load_history(app).iter().find_map(|item| {
                if !request.video_ids.iter().any(|id| {
                    crate::url_safety::extract_video_id_str(&item.url).as_deref()
                        == Some(id.as_str())
                }) {
                    return None;
                }
                PathBuf::from(item.file_path.as_ref()?)
                    .parent()
                    .map(|dir| dir.to_string_lossy().into_owned())
            })
        });
    let chosen = request
        .output_dir
        .as_deref()
        .map(str::trim)
        .filter(|dir| !dir.is_empty())
        .map(ToString::to_string);
    mutate_store(app, |store| {
        pin_missing_directories(app, store);
        if let Some(existing) = store.items.iter_mut().find(|item| item.id == request.id) {
            // Re-adding never forgets videos or resets pause.
            // An explicit folder replaces the pinned one; a title change does not.
            for id in request.video_ids {
                if !existing.seen_ids.contains(&id) {
                    existing.seen_ids.push(id);
                }
            }
            existing.title = request.title;
            existing.url = request.url;
            existing.auto_download = request.auto_download;
            existing.format = request.format;
            existing.quality = request.quality;
            if let Some(dir) = chosen.clone() {
                existing.output_dir = Some(dir);
            }
            return existing.clone();
        }
        let entry = WatchedPlaylist {
            output_dir: Some(chosen.clone().unwrap_or_else(|| {
                previous_dir.unwrap_or_else(|| {
                    destination(&settings.download_directory, &request.title, &request.id)
                })
            })),
            id: request.id,
            title: request.title,
            url: request.url,
            seen_ids: request.video_ids,
            auto_download: request.auto_download,
            format: request.format,
            quality: request.quality,
            last_checked: Some(Local::now().to_rfc3339()),
            paused: false,
        };
        store.items.push(entry.clone());
        entry
    })
}

pub fn remove_watch(app: &AppHandle, id: &str) -> Result<(), AppError> {
    mutate_store(app, |store| store.items.retain(|item| item.id != id))
}

pub fn set_auto_download(app: &AppHandle, id: &str, enabled: bool) -> Result<(), AppError> {
    mutate_store(app, |store| {
        if let Some(item) = store.items.iter_mut().find(|item| item.id == id) {
            item.auto_download = enabled;
        }
    })
}

// Merge into the latest record after awaiting metadata: a concurrent pause,
// global pause or stop must take effect, and new watches must not be overwritten.
fn fetched_video_ids(app: &AppHandle) -> HashSet<String> {
    crate::history::load_history(app)
        .into_iter()
        .filter(|item| {
            matches!(
                item.status,
                crate::models::DownloadStatus::Completed | crate::models::DownloadStatus::Skipped
            )
        })
        .filter_map(|item| crate::url_safety::extract_video_id_str(&item.url))
        .collect()
}

fn apply_result(
    store: &mut WatchStore,
    id: &str,
    result: Option<crate::models::AnalyzeResult>,
    already_fetched: &HashSet<String>,
) -> Option<WatchNotice> {
    if store.paused {
        return None;
    }
    let playlist = store
        .items
        .iter_mut()
        .find(|item| item.id == id && !item.paused)?;
    playlist.last_checked = Some(Local::now().to_rfc3339());
    let result = result?;
    if let Some(summary) = result.playlists.iter().find(|summary| summary.id == id) {
        playlist.title = summary.title.clone();
    }
    let mut videos = Vec::new();
    for mut video in result.videos {
        if !video.available || playlist.seen_ids.contains(&video.id) {
            continue;
        }
        if already_fetched.contains(&video.id) {
            playlist.seen_ids.push(video.id.clone());
            continue;
        }
        playlist.seen_ids.push(video.id.clone());
        // Flat metadata may omit playlist context. Always restore its identity.
        video.playlist_id = Some(playlist.id.clone());
        video.playlist_title = Some(playlist.title.clone());
        videos.push(video);
    }
    if videos.is_empty() {
        return None;
    }
    Some(WatchNotice {
        playlist: playlist.clone(),
        videos,
        auto_queued: false,
    })
}

pub async fn check_watched(
    app: &AppHandle,
    manager: &DownloadManager,
) -> Result<Vec<WatchNotice>, AppError> {
    let _check_guard = CHECK_LOCK.lock().await;
    let items = mutate_store(app, |store| {
        pin_missing_directories(app, store);
        if store.paused {
            Vec::new()
        } else {
            store.items.clone()
        }
    })?;
    let mut notices = Vec::new();
    for snapshot in items.into_iter().filter(|item| !item.paused) {
        if is_paused(app)? {
            break;
        }
        if !load_watched(app)
            .iter()
            .any(|item| item.id == snapshot.id && !item.paused)
        {
            continue;
        }
        let result = MetadataService::analyze(app, vec![snapshot.url], Vec::new())
            .await
            .ok();
        let fetched = fetched_video_ids(app);
        let notice = mutate_store(app, |store| {
            apply_result(store, &snapshot.id, result, &fetched)
        })?;
        let Some(mut notice) = notice else {
            continue;
        };
        if notice.playlist.auto_download {
            let queued = manager.enqueue(StartDownloadsRequest {
                videos: notice.videos.clone(),
                format: notice.playlist.format.clone(),
                quality: notice.playlist.quality.clone(),
                output_directory: None,
            });
            notice.auto_queued = !queued.is_empty();
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{AnalyzeResult, PlaylistSummary, VideoItem};

    fn sample_store() -> WatchStore {
        decode_store(r#"[{"id":"PL1","title":"First title","url":"https://www.youtube.com/playlist?list=PL1","seenIds":["old"],"autoDownload":true,"format":"mp4","quality":"1080","lastChecked":null}]"#).unwrap()
    }

    fn result() -> AnalyzeResult {
        let video: VideoItem = serde_json::from_value(serde_json::json!({
            "id":"new", "url":"https://www.youtube.com/watch?v=new", "title":"New video",
            "webpageUrl":"https://www.youtube.com/watch?v=new", "availableQualities":[],
            "available":true, "selected":true
        }))
        .unwrap();
        AnalyzeResult {
            videos: vec![video.clone(), video],
            playlists: vec![PlaylistSummary {
                id: "PL1".into(),
                title: "Renamed playlist".into(),
                video_count: 2,
            }],
            invalid_urls: vec![],
            warnings: vec![],
        }
    }

    #[test]
    fn migrates_legacy_and_round_trips_pause_and_directory() {
        let mut store = sample_store();
        assert!(!store.paused);
        assert!(!store.items[0].paused);
        assert!(store.items[0].output_dir.is_none());
        store.paused = true;
        store.items[0].paused = true;
        store.items[0].output_dir = Some("/downloads/First title".into());
        let saved = decode_store(&serde_json::to_string(&store).unwrap()).unwrap();
        assert!(saved.paused && saved.items[0].paused);
        assert_eq!(saved.items[0].output_dir, store.items[0].output_dir);
    }

    #[test]
    fn paused_or_removed_during_probe_does_not_consume_new_videos() {
        let mut store = sample_store();
        store.items[0].paused = true;
        let none = HashSet::new();
        assert!(apply_result(&mut store, "PL1", Some(result()), &none).is_none());
        assert_eq!(store.items[0].seen_ids, ["old"]);
        assert!(store.items[0].last_checked.is_none());
        store.items[0].paused = false;
        store.paused = true;
        assert!(apply_result(&mut store, "PL1", Some(result()), &none).is_none());
        assert_eq!(store.items[0].seen_ids, ["old"]);
        store.paused = false;
        store.items.clear();
        assert!(apply_result(&mut store, "PL1", Some(result()), &none).is_none());
        assert!(store.items.is_empty());
    }

    #[test]
    fn resumed_check_keeps_folder_deduplicates_and_restores_playlist_context() {
        let mut store = sample_store();
        store.items[0].output_dir = Some("/downloads/First title".into());
        let mut second = store.items[0].clone();
        second.id = "PL2".into();
        second.paused = true;
        store.items.push(second.clone());
        let notice = apply_result(&mut store, "PL1", Some(result()), &HashSet::new()).unwrap();
        assert_eq!(notice.playlist.title, "Renamed playlist");
        assert_eq!(
            notice.playlist.output_dir.as_deref(),
            Some("/downloads/First title")
        );
        assert_eq!(notice.videos.len(), 1);
        assert_eq!(notice.videos[0].playlist_id.as_deref(), Some("PL1"));
        assert_eq!(store.items[0].seen_ids, ["old", "new"]);
        assert_eq!(store.items[1].id, second.id);
        assert!(store.items[1].paused);
        assert!(apply_result(&mut store, "PL1", Some(result()), &HashSet::new()).is_none());
        let mut again = sample_store();
        let mut known = HashSet::new();
        known.insert("new".into());
        assert!(apply_result(&mut again, "PL1", Some(result()), &known).is_none());
        assert_eq!(again.items[0].seen_ids, ["old", "new"]);
    }

    #[test]
    fn destination_sanitizes_title_and_falls_back_to_id() {
        assert_eq!(
            destination("/downloads", "First/title", "PL1"),
            "/downloads/First_title"
        );
        assert_eq!(destination("/downloads", "NA", "PL1"), "/downloads/PL1");
    }
}
