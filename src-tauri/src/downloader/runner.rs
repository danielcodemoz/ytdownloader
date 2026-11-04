use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::errors::AppError;
use crate::models::AppSettings;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct YtDlpRunner {
    executable: PathBuf,
    ffmpeg: PathBuf,
}

impl YtDlpRunner {
    pub fn new(executable: PathBuf, ffmpeg: PathBuf) -> Self {
        Self {
            executable,
            ffmpeg,
        }
    }

    pub fn common_args(&self, settings: &AppSettings) -> Vec<String> {
        let mut args = vec![
            "--ignore-config".into(),
            "--encoding".into(),
            "utf-8".into(),
            "--no-color".into(),
            "--newline".into(),
            "--progress".into(),
            "--no-mtime".into(),
            "--retries".into(),
            "10".into(),
            "--fragment-retries".into(),
            "10".into(),
            "--extractor-retries".into(),
            "3".into(),
            "--retry-sleep".into(),
            "http:5".into(),
            "--socket-timeout".into(),
            "30".into(),
            "--trim-filenames".into(),
            "180".into(),
            "--ffmpeg-location".into(),
            self.ffmpeg.to_string_lossy().into_owned(),
        ];
        args.extend(crate::downloader::format::youtube_compat_args());
        if cfg!(windows) {
            args.push("--windows-filenames".into());
        }
        if settings.auth_mode == "browser" {
            args.push("--cookies-from-browser".into());
            args.push(settings.browser.clone());
        }
        args
    }

    pub fn analyze_args(&self, settings: &AppSettings, for_playlist: bool) -> Vec<String> {
        let mut args = vec![
            "--ignore-config".into(),
            "--no-color".into(),
            "--no-warnings".into(),
            "--skip-download".into(),
            "--no-check-formats".into(),
            "--no-write-info-json".into(),
            "--ignore-no-formats-error".into(),
            "--socket-timeout".into(),
            if for_playlist { "30".into() } else { "12".into() },
            "--retries".into(),
            if for_playlist { "3".into() } else { "2".into() },
            "--extractor-retries".into(),
            if for_playlist { "3".into() } else { "1".into() },
            "--ffmpeg-location".into(),
            self.ffmpeg.to_string_lossy().into_owned(),
        ];
        args.extend(crate::downloader::format::youtube_compat_args());
        if cfg!(windows) {
            args.push("--windows-filenames".into());
        }
        if settings.auth_mode == "browser" {
            args.push("--cookies-from-browser".into());
            args.push(settings.browser.clone());
        }
        args
    }

    pub async fn run_analyze(
        &self,
        extra: &[String],
        urls: &[String],
        settings: &AppSettings,
        timeout_secs: u64,
    ) -> Result<(String, String, i32), AppError> {
        self.run_analyze_kind(extra, urls, settings, timeout_secs, false)
            .await
    }

    pub async fn run_analyze_kind(
        &self,
        extra: &[String],
        urls: &[String],
        settings: &AppSettings,
        timeout_secs: u64,
        for_playlist: bool,
    ) -> Result<(String, String, i32), AppError> {
        let mut args = self.analyze_args(settings, for_playlist);
        args.extend(extra.iter().cloned());
        args.extend(urls.iter().cloned());
        self.run_collect_timeout(args, timeout_secs).await
    }

    pub async fn run_json(
        &self,
        extra: &[String],
        url: &str,
        settings: &AppSettings,
    ) -> Result<(String, String, i32), AppError> {
        let urls = [url.to_string()];
        self.run_json_many(extra, &urls, settings, 240).await
    }

    pub async fn run_json_many(
        &self,
        extra: &[String],
        urls: &[String],
        settings: &AppSettings,
        timeout_secs: u64,
    ) -> Result<(String, String, i32), AppError> {
        let mut args = self.common_args(settings);
        args.extend(extra.iter().cloned());
        args.extend(urls.iter().cloned());
        self.run_collect_timeout(args, timeout_secs).await
    }

    pub async fn run_collect(&self, args: Vec<String>) -> Result<(String, String, i32), AppError> {
        self.run_collect_timeout(args, 240).await
    }

    pub async fn run_collect_timeout(
        &self,
        args: Vec<String>,
        timeout_secs: u64,
    ) -> Result<(String, String, i32), AppError> {
        let mut cmd = Command::new(&self.executable);
        cmd.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("PYTHONUNBUFFERED", "1")
            .env("PYTHONIOENCODING", "utf-8")
            .env("PYTHONUTF8", "1")
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let output = tokio::time::timeout(Duration::from_secs(timeout_secs), cmd.output())
            .await
            .map_err(|_| AppError::Message("Timed out while contacting YouTube.".into()))?
            .map_err(AppError::Io)?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        let code = output.status.code().unwrap_or(-1);
        Ok((stdout, stderr, code))
    }

    pub async fn run_streaming(
        &self,
        args: Vec<String>,
        cancel: Arc<AtomicBool>,
        mut on_line: impl FnMut(&str),
    ) -> Result<(i32, String), AppError> {
        let mut cmd = Command::new(&self.executable);
        cmd.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("PYTHONUNBUFFERED", "1")
            .env("PYTHONIOENCODING", "utf-8")
            .env("PYTHONUTF8", "1")
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = cmd.spawn().map_err(AppError::Io)?;
        let pid = child.id();
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::Message("Failed to capture yt-dlp output.".into()))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| AppError::Message("Failed to capture yt-dlp errors.".into()))?;

        let cancel_out = cancel.clone();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        let tx_err = tx.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if cancel_out.load(Ordering::Relaxed) {
                    break;
                }
                let _ = tx.send(line);
            }
        });
        let cancel_err = cancel.clone();
        let stderr_handle = tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            let mut collected = String::new();
            while let Ok(Some(line)) = lines.next_line().await {
                if cancel_err.load(Ordering::Relaxed) {
                    break;
                }
                collected.push_str(&line);
                collected.push('\n');
                let _ = tx_err.send(line);
            }
            collected
        });

        loop {
            tokio::select! {
                biased;
                status = child.wait() => {
                    while let Ok(line) = rx.try_recv() {
                        on_line(&line);
                    }
                    let stderr = stderr_handle.await.unwrap_or_default();
                    let code = status.map_err(AppError::Io)?.code().unwrap_or(-1);
                    return Ok((code, stderr));
                }
                line = rx.recv() => {
                    match line {
                        Some(line) => on_line(&line),
                        None => {
                            let status = child.wait().await.map_err(AppError::Io)?;
                            let stderr = stderr_handle.await.unwrap_or_default();
                            return Ok((status.code().unwrap_or(-1), stderr));
                        }
                    }
                }
                _ = tokio::time::sleep(Duration::from_millis(150)) => {
                    if cancel.load(Ordering::Relaxed) {
                        if let Some(pid) = pid {
                            kill_process_tree(pid);
                        }
                        let _ = child.start_kill();
                        let _ = child.wait().await;
                        let stderr = stderr_handle.await.unwrap_or_default();
                        return Ok((130, stderr));
                    }
                }
            }
        }
    }
}

pub fn kill_process_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status();
    }
    let _ = pid;
}

pub fn extract_json_lines(stdout: &str) -> Vec<serde_json::Value> {
    let mut values = Vec::new();
    for line in stdout.lines() {
        let line = line.trim();
        if !line.starts_with('{') {
            continue;
        }
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(line) {
            values.push(value);
        }
    }
    if values.is_empty() {
        if let Ok(value) = extract_json(stdout) {
            values.push(value);
        }
    }
    values
}

pub fn extract_json(stdout: &str) -> Result<serde_json::Value, AppError> {
    let start = stdout
        .find('{')
        .ok_or_else(|| AppError::Message("Could not read video information.".into()))?;
    let end = stdout
        .rfind('}')
        .ok_or_else(|| AppError::Message("Could not read video information.".into()))?;
    Ok(serde_json::from_str(&stdout[start..=end])?)
}

pub fn debug_args_preview(args: &[String]) -> String {
    args.iter()
        .map(|arg| {
            if arg.starts_with("--cookies") {
                "--cookies-from-browser".to_string()
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn temp_clean(dir: &Path) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.ends_with(".json")
                || name.ends_with(".webp")
                || name.ends_with(".jpg")
                || name.ends_with(".vtt")
                || name.ends_with(".srt")
                || name.contains(".f")
            {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}
