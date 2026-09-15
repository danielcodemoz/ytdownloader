use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use tauri::AppHandle;
use tokio::process::Command;

use crate::binaries::{first_version_line, resolve_ffmpeg, resolve_ffprobe};
use crate::errors::AppError;
use crate::models::ComponentStatus;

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
