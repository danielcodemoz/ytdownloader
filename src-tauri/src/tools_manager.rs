//! Background runner for FFmpeg tool jobs (progress events + cancel).

use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;

use chrono::Local;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::{Mutex, Notify};
use uuid::Uuid;

use crate::binaries::resolve_ffmpeg;
use crate::errors::AppError;
use crate::media::tools::{
    build_args, get_media_info, parse_progress_line, resolve_paths, FFmpegJob, JobStatus,
    ToolRequest,
};

#[cfg(windows)]
#[allow(unused_imports)]
use std::os::windows::process::CommandExt;

pub const PROGRESS_EVENT: &str = "tools://job";

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn clear_keeps_running_and_queued_jobs_and_cancel_handles() {
        let manager = ToolsManager::new();
        for (id, status) in [
            ("run", JobStatus::Running),
            ("queue", JobStatus::Queued),
            ("done", JobStatus::Completed),
            ("failed", JobStatus::Failed),
            ("cancelled", JobStatus::Cancelled),
        ] {
            manager.jobs.lock().await.insert(
                id.into(),
                FFmpegJob {
                    id: id.into(),
                    tool: "trim".into(),
                    status,
                    progress: 42.0,
                    input_path: "/in.mp4".into(),
                    output_path: Some("/out.mp4".into()),
                    error: None,
                    started_at: "2026-11-06".into(),
                },
            );
        }
        let notify = Arc::new(Notify::new());
        manager
            .cancels
            .lock()
            .await
            .insert("run".into(), notify.clone());
        let jobs = manager.clear_finished_jobs().await;
        assert_eq!(jobs.len(), 2);
        assert!(jobs
            .iter()
            .all(|job| matches!(job.status, JobStatus::Running | JobStatus::Queued)));
        assert_eq!(manager.jobs.lock().await["run"].progress, 42.0);
        assert!(Arc::ptr_eq(&manager.cancels.lock().await["run"], &notify));
        manager.jobs.lock().await.get_mut("run").unwrap().status = JobStatus::Completed;
        assert_eq!(manager.clear_finished_jobs().await.len(), 1);
    }
}

#[derive(Default)]
pub struct ToolsManager {
    jobs: Arc<Mutex<HashMap<String, FFmpegJob>>>,
    cancels: Arc<Mutex<HashMap<String, Arc<Notify>>>>,
}

impl ToolsManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn list_jobs(&self) -> Vec<FFmpegJob> {
        let mut jobs: Vec<FFmpegJob> = self.jobs.lock().await.values().cloned().collect();
        jobs.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        jobs
    }

    pub async fn remove_job(&self, id: &str) {
        let running = matches!(
            self.jobs.lock().await.get(id).map(|j| j.status.clone()),
            Some(JobStatus::Running | JobStatus::Queued)
        );
        if !running {
            self.jobs.lock().await.remove(id);
        }
    }

    /// Clearing the list never cancels jobs or drops their progress subscribers.
    pub async fn clear_finished_jobs(&self) -> Vec<FFmpegJob> {
        let mut jobs = self.jobs.lock().await;
        jobs.retain(|_, job| matches!(job.status, JobStatus::Running | JobStatus::Queued));
        let mut remaining: Vec<_> = jobs.values().cloned().collect();
        remaining.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        remaining
    }

    pub async fn cancel(&self, id: &str) {
        if let Some(notify) = self.cancels.lock().await.get(id) {
            notify.notify_one();
        }
    }

    pub async fn start(&self, app: AppHandle, req: ToolRequest) -> Result<FFmpegJob, AppError> {
        let (input, output) = resolve_paths(&req)?;
        let ffmpeg = resolve_ffmpeg(&app)?;
        let duration = get_media_info(&app, &input.to_string_lossy())
            .await
            .ok()
            .and_then(|info| info.duration);
        let (args, expected) = build_args(&req, &input, &output, duration)?;

        let job = FFmpegJob {
            id: Uuid::new_v4().to_string(),
            tool: req.tool.clone(),
            status: JobStatus::Running,
            progress: 0.0,
            input_path: input.to_string_lossy().into_owned(),
            output_path: Some(output.to_string_lossy().into_owned()),
            error: None,
            started_at: Local::now().to_rfc3339(),
        };
        let cancel = Arc::new(Notify::new());
        self.jobs.lock().await.insert(job.id.clone(), job.clone());
        self.cancels
            .lock()
            .await
            .insert(job.id.clone(), cancel.clone());
        let _ = app.emit(PROGRESS_EVENT, job.clone());

        let jobs = self.jobs.clone();
        let cancels = self.cancels.clone();
        let id = job.id.clone();
        tauri::async_runtime::spawn(async move {
            let result = run_ffmpeg(&app, &jobs, &id, ffmpeg, args, expected, cancel).await;
            let mut guard = jobs.lock().await;
            if let Some(job) = guard.get_mut(&id) {
                match result {
                    Ok(true) => {
                        job.status = JobStatus::Completed;
                        job.progress = 100.0;
                    }
                    Ok(false) => {
                        job.status = JobStatus::Cancelled;
                        if let Some(path) = job.output_path.as_ref() {
                            let _ = std::fs::remove_file(path);
                        }
                    }
                    Err(error) => {
                        job.status = JobStatus::Failed;
                        job.error = Some(error);
                        if let Some(path) = job.output_path.as_ref() {
                            let _ = std::fs::remove_file(path);
                        }
                    }
                }
                let _ = app.emit(PROGRESS_EVENT, job.clone());
            }
            drop(guard);
            cancels.lock().await.remove(&id);
        });
        Ok(job)
    }
}

/// Ok(true) = finished, Ok(false) = cancelled, Err = failed with a message.
async fn run_ffmpeg(
    app: &AppHandle,
    jobs: &Arc<Mutex<HashMap<String, FFmpegJob>>>,
    id: &str,
    ffmpeg: std::path::PathBuf,
    args: Vec<String>,
    expected: Option<f64>,
    cancel: Arc<Notify>,
) -> Result<bool, String> {
    let mut cmd = Command::new(&ffmpeg);
    cmd.args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(crate::media::tools::CREATE_NO_WINDOW);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Could not start FFmpeg: {e}"))?;
    let stdout = child.stdout.take().ok_or("FFmpeg output unavailable")?;
    let stderr = child.stderr.take().ok_or("FFmpeg output unavailable")?;

    let err_task = tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        let mut tail: Vec<String> = Vec::new();
        while let Ok(Some(line)) = lines.next_line().await {
            if tail.len() >= 8 {
                tail.remove(0);
            }
            tail.push(line);
        }
        tail.join("\n")
    });

    let mut lines = BufReader::new(stdout).lines();
    let mut last_emit = std::time::Instant::now();
    loop {
        tokio::select! {
            _ = cancel.notified() => {
                let _ = child.kill().await;
                return Ok(false);
            }
            line = lines.next_line() => {
                match line {
                    Ok(Some(line)) => {
                        if let (Some(done), Some(total)) = (parse_progress_line(&line), expected) {
                            let pct = ((done / total) * 100.0).clamp(0.0, 99.5) as f32;
                            if last_emit.elapsed().as_millis() >= 200 {
                                last_emit = std::time::Instant::now();
                                if let Some(job) = jobs.lock().await.get_mut(id) {
                                    job.progress = pct;
                                    let _ = app.emit(PROGRESS_EVENT, job.clone());
                                }
                            }
                        }
                    }
                    _ => break,
                }
            }
        }
    }
    let status = tokio::select! {
        _ = cancel.notified() => {
            let _ = child.kill().await;
            return Ok(false);
        }
        status = child.wait() => status.map_err(|e| format!("FFmpeg failed: {e}"))?,
    };
    let tail = err_task.await.unwrap_or_default();
    if status.success() {
        Ok(true)
    } else {
        let detail = tail.lines().last().unwrap_or("").trim().to_string();
        Err(if detail.is_empty() {
            "FFmpeg could not process this file.".into()
        } else {
            format!("FFmpeg could not process this file: {detail}")
        })
    }
}
