use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use tauri::AppHandle;
use tokio::process::Command;

use crate::binaries::{first_version_line, resolve_ffmpeg, resolve_ffprobe};
use crate::errors::AppError;
use crate::models::ComponentStatus;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

async fn run_version(path: &PathBuf, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new(path);
    cmd.args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = tokio::time::timeout(Duration::from_secs(8), cmd.output())
        .await
        .ok()?
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    first_version_line(&stdout).or_else(|| first_version_line(&stderr))
}

pub async fn ffmpeg_status(app: &AppHandle) -> ComponentStatus {
    match resolve_ffmpeg(app) {
        Ok(path) => ComponentStatus {
            version: run_version(&path, &["-version"]).await,
            path: Some(path.to_string_lossy().into_owned()),
            installed: true,
        },
        Err(_) => ComponentStatus {
            installed: false,
            version: None,
            path: None,
        },
    }
}

pub async fn ffprobe_status(app: &AppHandle) -> ComponentStatus {
    match resolve_ffprobe(app) {
        Ok(path) => ComponentStatus {
            version: run_version(&path, &["-version"]).await,
            path: Some(path.to_string_lossy().into_owned()),
            installed: true,
        },
        Err(_) => ComponentStatus {
            installed: false,
            version: None,
            path: None,
        },
    }
}

pub async fn ytdlp_status(app: &AppHandle) -> ComponentStatus {
    match crate::binaries::resolve_ytdlp(app) {
        Ok(path) => ComponentStatus {
            version: run_version(&path, &["--version"]).await,
            path: Some(path.to_string_lossy().into_owned()),
            installed: true,
        },
        Err(_) => ComponentStatus {
            installed: false,
            version: None,
            path: None,
        },
    }
}

#[allow(dead_code)]
pub struct MediaTools;

impl MediaTools {
    pub fn ffmpeg(app: &AppHandle) -> Result<PathBuf, AppError> {
        crate::binaries::resolve_ffmpeg(app)
    }

    pub fn ffprobe(app: &AppHandle) -> Result<PathBuf, AppError> {
        crate::binaries::resolve_ffprobe(app)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoProbe {
    pub width: u32,
    pub height: u32,
    pub codec: Option<String>,
}

/// Read width/height of the first video stream via ffprobe (bundled with the app).
pub async fn probe_video(path: &std::path::Path, ffprobe: &std::path::Path) -> Option<VideoProbe> {
    let mut cmd = Command::new(ffprobe);
    cmd.args([
        "-v",
        "error",
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=width,height,codec_name",
        "-of",
        "csv=p=0",
        path.to_str()?,
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = tokio::time::timeout(Duration::from_secs(20), cmd.output())
        .await
        .ok()?
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&output.stdout);
    let line = line.lines().next()?.trim();
    // csv: width,height,codec_name  OR sometimes codec first depending on build
    let parts: Vec<&str> = line.split(',').map(str::trim).collect();
    if parts.len() < 2 {
        return None;
    }
    // Prefer numeric width/height regardless of order
    let nums: Vec<u32> = parts.iter().filter_map(|p| p.parse().ok()).collect();
    if nums.len() < 2 {
        return None;
    }
    let width = nums[0];
    let height = nums[1];
    if width == 0 || height == 0 {
        return None;
    }
    let codec = parts
        .iter()
        .find(|p| p.parse::<u32>().is_err() && !p.is_empty())
        .map(|s| (*s).to_string());
    Some(VideoProbe {
        width,
        height,
        codec,
    })
}
