use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::Local;
use tokio::sync::Notify;
use uuid::Uuid;

use crate::downloader::download::{emit_status, DownloadService};
use crate::history;
use crate::models::{DownloadStatus, DownloadTask, StartDownloadsRequest, VideoItem};
use crate::url_safety::canonical_youtube_url;
use tauri::AppHandle;

struct Inner {
    tasks: Vec<DownloadTask>,
    cancel: HashMap<String, Arc<AtomicBool>>,
    pause: HashSet<String>,
    active: usize,
}

pub struct DownloadManager {
    app: AppHandle,
    inner: Mutex<Inner>,
    notify: Notify,
    parallel: AtomicU32,
}

impl DownloadManager {
    pub fn new(app: AppHandle, parallel: u32) -> Arc<Self> {
        let manager = Arc::new(Self {
            app,
            inner: Mutex::new(Inner {
                tasks: Vec::new(),
                cancel: HashMap::new(),
                pause: HashSet::new(),
                active: 0,
            }),
            notify: Notify::new(),
            parallel: AtomicU32::new(parallel.clamp(1, 2)),
        });
        spawn_scheduler(manager.clone());
        manager
    }

    pub fn set_parallel(&self, value: u32) {
        self.parallel.store(value.clamp(1, 2), Ordering::Relaxed);
        self.notify.notify_one();
    }

    pub fn list(&self) -> Vec<DownloadTask> {
        self.inner.lock().unwrap().tasks.clone()
    }

    pub fn enqueue(&self, request: StartDownloadsRequest) -> Vec<DownloadTask> {
        // Resolve watch destinations before locking the queue. The watch store
        // retains the first directory even if settings or playlist titles change.
        let watched = crate::watch::load_watched(&self.app);
        let settings = crate::settings::load_settings(&self.app);
        let mut created = Vec::new();
        {
            let mut inner = self.inner.lock().unwrap();
            for video in request.videos {
                if !video.available {
                    continue;
                }
                if is_blocking_duplicate(
                    &inner.tasks,
                    &video.id,
                    &request.format,
                    video.playlist_id.as_deref(),
                ) {
                    continue;
                }
                let mut task = task_from_video(&video, &request.format, &request.quality);
                let watched_dir = watched
                    .iter()
                    .find(|item| Some(item.id.as_str()) == video.playlist_id.as_deref())
                    .and_then(|item| item.output_dir.as_deref());
                task.output_dir = Some(
                    crate::downloader::output::task_output_directory(
                        &settings,
                        &task,
                        watched_dir,
                        request.output_directory.as_deref(),
                    )
                    .to_string_lossy()
                    .into_owned(),
                );
                inner
                    .cancel
                    .insert(task.id.clone(), Arc::new(AtomicBool::new(false)));
                inner.tasks.push(task.clone());
                created.push(task);
            }
        }
        self.notify.notify_one();
        created
    }

    pub fn cancel(&self, task_id: &str) {
        let queued = {
            let inner = self.inner.lock().unwrap();
            if let Some(flag) = inner.cancel.get(task_id) {
                flag.store(true, Ordering::Relaxed);
            }
            inner
                .tasks
                .iter()
                .any(|task| task.id == task_id && task.status == DownloadStatus::Queued)
        };
        if queued {
            self.mark(
                task_id,
                DownloadStatus::Cancelled,
                Some("Download was cancelled".into()),
                None,
            );
        }
        self.notify.notify_one();
    }

    pub fn cancel_all(&self) {
        let ids: Vec<String> = self.list().into_iter().map(|task| task.id).collect();
        for id in ids {
            self.cancel(&id);
        }
    }

    pub fn pause(&self, task_id: &str) {
        let queued = {
            let mut inner = self.inner.lock().unwrap();
            inner.pause.insert(task_id.to_string());
            if let Some(flag) = inner.cancel.get(task_id) {
                flag.store(true, Ordering::Relaxed);
            }
            inner
                .tasks
                .iter()
                .any(|task| task.id == task_id && task.status == DownloadStatus::Queued)
        };
        if queued {
            self.mark(task_id, DownloadStatus::Paused, None, None);
        }
        self.notify.notify_one();
    }

    pub fn resume(&self, task_id: &str) {
        self.retry(task_id);
    }

    pub fn reorder(&self, ids: Vec<String>) {
        if let Ok(mut inner) = self.inner.lock() {
            let mut map: HashMap<String, DownloadTask> = inner
                .tasks
                .drain(..)
                .map(|task| (task.id.clone(), task))
                .collect();
            let mut next = Vec::new();
            for id in ids {
                if let Some(task) = map.remove(&id) {
                    next.push(task);
                }
            }
            next.extend(map.into_values());
            inner.tasks = next;
        }
        self.notify.notify_one();
    }

    pub fn retry(&self, task_id: &str) {
        let updated = {
            let mut inner = self.inner.lock().unwrap();
            inner.pause.remove(task_id);
            let can_retry = inner.tasks.iter().any(|task| {
                task.id == task_id
                    && matches!(
                        task.status,
                        DownloadStatus::Failed
                            | DownloadStatus::Cancelled
                            | DownloadStatus::Paused
                    )
            });
            if !can_retry {
                None
            } else {
                inner
                    .cancel
                    .insert(task_id.to_string(), Arc::new(AtomicBool::new(false)));
                let task = inner
                    .tasks
                    .iter_mut()
                    .find(|task| task.id == task_id)
                    .unwrap();
                task.status = DownloadStatus::Queued;
                task.error = None;
                task.technical_details = None;
                task.progress = 0.0;
                Some(task.clone())
            }
        };
        if let Some(task) = updated {
            emit_status(&self.app, &task);
        }
        self.notify.notify_one();
    }

    pub fn retry_failed(&self) {
        let ids: Vec<String> = self
            .list()
            .into_iter()
            .filter(|task| task.status == DownloadStatus::Failed)
            .map(|task| task.id)
            .collect();
        for id in ids {
            self.retry(&id);
        }
    }

    pub fn remove(&self, task_id: &str) {
        self.cancel(task_id);
        if let Ok(mut inner) = self.inner.lock() {
            inner.tasks.retain(|task| task.id != task_id);
            inner.cancel.remove(task_id);
        }
    }

    pub fn clear_completed(&self) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.tasks.retain(|task| {
                !matches!(
                    task.status,
                    DownloadStatus::Completed | DownloadStatus::Skipped
                )
            });
        }
    }

    fn mark(
        &self,
        task_id: &str,
        status: DownloadStatus,
        error: Option<String>,
        output: Option<String>,
    ) {
        if let Ok(mut inner) = self.inner.lock() {
            if let Some(task) = inner.tasks.iter_mut().find(|task| task.id == task_id) {
                task.status = status;
                task.error = error;
                if output.is_some() {
                    task.output_path = output;
                }
                emit_status(&self.app, task);
            }
        }
    }

    fn take_next(&self) -> Option<(DownloadTask, Arc<AtomicBool>, bool)> {
        let limit = self.parallel.load(Ordering::Relaxed).clamp(1, 2) as usize;
        let claimed = {
            let mut inner = self.inner.lock().unwrap();
            if inner.active >= limit {
                return None;
            }
            let cancel = inner.cancel.clone();
            let found = claim_next_queued(&mut inner.tasks, &cancel)?;
            inner.active += 1;
            let stagger = inner.active > 1;
            let task = inner.tasks[found].clone();
            let cancel = inner
                .cancel
                .get(&task.id)
                .cloned()
                .unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
            Some((task, cancel, stagger))
        }?;
        emit_status(&self.app, &claimed.0);
        Some(claimed)
    }

    fn finish(&self, task_id: &str, mut result: DownloadTask) {
        let emit = {
            let mut inner = self.inner.lock().unwrap();
            if result.status == DownloadStatus::Cancelled && inner.pause.contains(task_id) {
                result.status = DownloadStatus::Paused;
                result.error = None;
                inner
                    .cancel
                    .insert(task_id.to_string(), Arc::new(AtomicBool::new(false)));
            }
            let snapshot = if let Some(slot) = inner.tasks.iter_mut().find(|item| item.id == task_id)
            {
                *slot = result.clone();
                Some(slot.clone())
            } else {
                None
            };
            inner.active = inner.active.saturating_sub(1);
            snapshot
        };
        if let Some(task) = emit {
            emit_status(&self.app, &task);
        }
        self.notify.notify_one();
    }
}

fn spawn_scheduler(manager: Arc<DownloadManager>) {
    tauri::async_runtime::spawn(async move {
        loop {
            while let Some((task, cancel, stagger)) = manager.take_next() {
                if stagger {
                    tokio::time::sleep(Duration::from_millis(400)).await;
                }
                let id = task.id.clone();
                let app = manager.app.clone();
                let worker = Arc::clone(&manager);
                tauri::async_runtime::spawn(async move {
                    let result = DownloadService::download_task(&app, &task, cancel, |_| {}).await;
                    history::append_history(
                        &app,
                        &result.title,
                        &result.url,
                        result.status.clone(),
                        result.output_path.clone(),
                        result.thumbnail.clone(),
                    );
                    match result.status {
                        DownloadStatus::Completed | DownloadStatus::Skipped => {
                            crate::show_notification(&app, "Download completed", &result.title);
                        }
                        DownloadStatus::Failed => {
                            crate::show_notification(
                                &app,
                                "Download failed",
                                result.error.as_deref().unwrap_or(&result.title),
                            );
                        }
                        _ => {}
                    }
                    worker.finish(&id, result);
                });
            }
            manager.notify.notified().await;
        }
    });
}

fn claim_next_queued(
    tasks: &mut [DownloadTask],
    cancel: &HashMap<String, Arc<AtomicBool>>,
) -> Option<usize> {
    let found = tasks.iter().position(|task| {
        task.status == DownloadStatus::Queued
            && cancel
                .get(&task.id)
                .map(|flag| !flag.load(Ordering::Relaxed))
                .unwrap_or(true)
    })?;
    tasks[found].status = DownloadStatus::Preparing;
    Some(found)
}

fn task_from_video(video: &VideoItem, format: &str, quality: &str) -> DownloadTask {
    DownloadTask {
        id: Uuid::new_v4().to_string(),
        video_id: video.id.clone(),
        url: canonical_youtube_url(&video.url),
        title: video.title.clone(),
        thumbnail: video.thumbnail.clone(),
        duration: video.duration,
        uploader: video.uploader.clone(),
        quality: quality.into(),
        format: format.into(),
        status: DownloadStatus::Queued,
        progress: 0.0,
        speed: None,
        eta: None,
        downloaded_bytes: 0,
        total_bytes: None,
        output_path: None,
        output_dir: None,
        error: None,
        technical_details: None,
        started_at: Some(Local::now().to_rfc3339()),
        completed_at: None,
        audio_language: video.selected_audio.clone(),
        playlist_id: video.playlist_id.clone(),
        playlist_title: video.playlist_title.clone(),
        playlist_index: video.playlist_index,
    }
}

fn is_blocking_duplicate(
    tasks: &[DownloadTask],
    video_id: &str,
    format: &str,
    playlist_id: Option<&str>,
) -> bool {
    tasks.iter().any(|task| {
        task.video_id == video_id
            && task.format == format
            && task.playlist_id.as_deref() == playlist_id
            && matches!(
                task.status,
                DownloadStatus::Queued
                    | DownloadStatus::Preparing
                    | DownloadStatus::Downloading
                    | DownloadStatus::Merging
            )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_task(video_id: &str, status: DownloadStatus) -> DownloadTask {
        DownloadTask {
            id: "t1".into(),
            video_id: video_id.into(),
            url: "https://www.youtube.com/watch?v=vid".into(),
            title: "Video".into(),
            thumbnail: None,
            duration: None,
            uploader: None,
            quality: "1080".into(),
            format: "mp4".into(),
            status,
            progress: 0.0,
            speed: None,
            eta: None,
            downloaded_bytes: 0,
            total_bytes: None,
            output_path: None,
            output_dir: None,
            error: None,
            technical_details: None,
            started_at: None,
            completed_at: None,
            audio_language: None,
            playlist_id: None,
            playlist_title: None,
            playlist_index: None,
        }
    }

    #[test]
    fn skips_active_duplicates_but_allows_completed_redownload() {
        let active = vec![sample_task("vid", DownloadStatus::Downloading)];
        assert!(is_blocking_duplicate(&active, "vid", "mp4", None));
        let done = vec![sample_task("vid", DownloadStatus::Completed)];
        assert!(!is_blocking_duplicate(&done, "vid", "mp4", None));
        assert!(!is_blocking_duplicate(&active, "other", "mp4", None));
        assert!(!is_blocking_duplicate(&active, "vid", "mp3", None));
        assert!(!is_blocking_duplicate(&active, "vid", "mp4", Some("PLother")));
    }

    #[test]
    fn claims_distinct_queued_tasks() {
        let mut tasks = vec![
            sample_task("a", DownloadStatus::Queued),
            sample_task("b", DownloadStatus::Queued),
        ];
        tasks[1].id = "t2".into();
        let cancel = HashMap::new();
        let first = claim_next_queued(&mut tasks, &cancel).unwrap();
        let second = claim_next_queued(&mut tasks, &cancel).unwrap();
        assert_eq!(first, 0);
        assert_eq!(second, 1);
        assert_eq!(tasks[0].status, DownloadStatus::Preparing);
        assert_eq!(tasks[1].status, DownloadStatus::Preparing);
        assert!(claim_next_queued(&mut tasks, &cancel).is_none());
    }
}
