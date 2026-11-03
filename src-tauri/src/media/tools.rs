use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use uuid::Uuid;

use crate::binaries::{resolve_ffmpeg, resolve_ffprobe};
use crate::errors::AppError;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FFmpegJob {
    pub id: String,
    pub operation: String,
    pub status: JobStatus,
    pub progress: f32,
    pub input_path: String,
    pub output_path: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub duration: Option<f64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub codec: Option<String>,
    pub audio_codec: Option<String>,
    pub bitrate: Option<String>,
    pub format: Option<String>,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrimRequest {
    pub input_path: String,
    pub output_path: String,
    pub start_time: f64,
    pub end_time: f64,
    pub fast_copy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompressRequest {
    pub input_path: String,
    pub output_path: String,
    pub target_size_mb: Option<f64>,
    pub quality_preset: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertRequest {
    pub input_path: String,
    pub output_path: String,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GifRequest {
    pub input_path: String,
    pub output_path: String,
    pub fps: u32,
    pub width: u32,
    pub start_time: Option<f64>,
    pub duration: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractAudioRequest {
    pub input_path: String,
    pub output_path: String,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResizeRequest {
    pub input_path: String,
    pub output_path: String,
    pub width: u32,
    pub height: u32,
}

fn sanitize_path(path: &str) -> Result<PathBuf, AppError> {
    let p = PathBuf::from(path);
    if !p.exists() {
        return Err(AppError::Message("Input file does not exist".into()));
    }
    Ok(p)
}

fn ensure_output_dir(path: &str) -> Result<PathBuf, AppError> {
    let p = PathBuf::from(path);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(p)
}

pub async fn get_media_info(
    app: &AppHandle,
    path: &str,
) -> Result<MediaInfo, AppError> {
    let input = sanitize_path(path)?;
    let ffprobe = resolve_ffprobe(app)?;

    let mut cmd = Command::new(&ffprobe);
    cmd.args([
        "-v",
        "error",
        "-show_entries",
        "format=duration,bit_rate,format_name,size:stream=codec_name,width,height",
        "-of",
        "json",
    ])
    .arg(&input)
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = tokio::time::timeout(Duration::from_secs(30), cmd.output())
        .await
        .map_err(|_| AppError::Message("ffprobe timed out".into()))?
        .map_err(|e| AppError::Message(format!("Failed to run ffprobe: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::Message(format!("ffprobe failed: {}", stderr)));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let probe: serde_json::Value = serde_json::from_str(&stdout)
        .map_err(|e| AppError::Message(format!("Failed to parse ffprobe output: {}", e)))?;

    let format = probe.get("format");
    let streams = probe.get("streams").and_then(|s| s.as_array());

    let duration = format
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str())
        .and_then(|d| d.parse::<f64>().ok());

    let bitrate = format
        .and_then(|f| f.get("bit_rate"))
        .and_then(|b| b.as_str())
        .map(|s| s.to_string());

    let format_name = format
        .and_then(|f| f.get("format_name"))
        .and_then(|n| n.as_str())
        .map(|s| s.to_string());

    let size = format
        .and_then(|f| f.get("size"))
        .and_then(|s| s.as_str())
        .and_then(|s| s.parse::<u64>().ok());

    let mut width = None;
    let mut height = None;
    let mut codec = None;
    let mut audio_codec = None;

    if let Some(streams) = streams {
        for stream in streams {
            if let Some("video") = stream.get("codec_type").and_then(|t| t.as_str()) {
                width = stream.get("width").and_then(|w| w.as_u64()).map(|w| w as u32);
                height = stream.get("height").and_then(|h| h.as_u64()).map(|h| h as u32);
                codec = stream
                    .get("codec_name")
                    .and_then(|c| c.as_str())
                    .map(|s| s.to_string());
            }
            if let Some("audio") = stream.get("codec_type").and_then(|t| t.as_str()) {
                if audio_codec.is_none() {
                    audio_codec = stream
                        .get("codec_name")
                        .and_then(|c| c.as_str())
                        .map(|s| s.to_string());
                }
            }
        }
    }

    Ok(MediaInfo {
        duration,
        width,
        height,
        codec,
        audio_codec,
        bitrate,
        format: format_name,
        size,
    })
}

pub async fn trim_video(
    app: &AppHandle,
    req: TrimRequest,
    job_id: String,
    progress_tx: tokio::sync::mpsc::UnboundedSender<(String, f32)>,
) -> Result<String, AppError> {
    let input = sanitize_path(&req.input_path)?;
    let output = ensure_output_dir(&req.output_path)?;
    let ffmpeg = resolve_ffmpeg(app)?;

    let duration = req.end_time - req.start_time;
    if duration <= 0.0 {
        return Err(AppError::Message("Invalid time range".into()));
    }

    let mut cmd = Command::new(&ffmpeg);
    cmd.args(["-i"])
        .arg(&input)
        .args(["-ss", &req.start_time.to_string()])
        .args(["-t", &duration.to_string()]);

    if req.fast_copy {
        cmd.args(["-c", "copy"]);
    } else {
        cmd.args(["-c:v", "libx264", "-crf", "23", "-c:a", "aac"]);
    }

    cmd.args(["-y"])
        .arg(&output)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::Message(format!("Failed to start ffmpeg: {}", e)))?;

    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::Message("Failed to capture stderr".into()))?;

    let reader = BufReader::new(stderr);
    let mut lines = reader.lines();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(progress) = parse_ffmpeg_progress(&line, duration) {
            let _ = progress_tx.send((job_id.clone(), progress));
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| AppError::Message(format!("ffmpeg failed: {}", e)))?;

    if !status.success() {
        return Err(AppError::Message("ffmpeg process failed".into()));
    }

    Ok(output.to_string_lossy().into_owned())
}

pub async fn compress_video(
    app: &AppHandle,
    req: CompressRequest,
    job_id: String,
    progress_tx: tokio::sync::mpsc::UnboundedSender<(String, f32)>,
) -> Result<String, AppError> {
    let input = sanitize_path(&req.input_path)?;
    let output = ensure_output_dir(&req.output_path)?;
    let ffmpeg = resolve_ffmpeg(app)?;

    let info = get_media_info(app, &req.input_path).await?;
    let duration = info.duration.unwrap_or(1.0);

    let mut cmd = Command::new(&ffmpeg);
    cmd.args(["-i"]).arg(&input);

    if let Some(target_mb) = req.target_size_mb {
        let bitrate = ((target_mb * 8192.0) / duration) as u32;
        cmd.args(["-b:v", &format!("{}k", bitrate.saturating_sub(128))]);
        cmd.args(["-maxrate", &format!("{}k", bitrate)]);
        cmd.args(["-bufsize", &format!("{}k", bitrate * 2)]);
        cmd.args(["-b:a", "128k"]);
    } else {
        let preset = req.quality_preset.as_deref().unwrap_or("medium");
        cmd.args(["-crf", "28", "-preset", preset]);
    }

    cmd.args(["-c:v", "libx264", "-c:a", "aac", "-y"])
        .arg(&output)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::Message(format!("Failed to start ffmpeg: {}", e)))?;

    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::Message("Failed to capture stderr".into()))?;

    let reader = BufReader::new(stderr);
    let mut lines = reader.lines();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(progress) = parse_ffmpeg_progress(&line, duration) {
            let _ = progress_tx.send((job_id.clone(), progress));
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| AppError::Message(format!("ffmpeg failed: {}", e)))?;

    if !status.success() {
        return Err(AppError::Message("ffmpeg process failed".into()));
    }

    Ok(output.to_string_lossy().into_owned())
}

pub async fn convert_format(
    app: &AppHandle,
    req: ConvertRequest,
    job_id: String,
    progress_tx: tokio::sync::mpsc::UnboundedSender<(String, f32)>,
) -> Result<String, AppError> {
    let input = sanitize_path(&req.input_path)?;
    let output = ensure_output_dir(&req.output_path)?;
    let ffmpeg = resolve_ffmpeg(app)?;

    let info = get_media_info(app, &req.input_path).await?;
    let duration = info.duration.unwrap_or(1.0);

    let mut cmd = Command::new(&ffmpeg);
    cmd.args(["-i"]).arg(&input);

    match req.format.as_str() {
        "mp4" => {
            cmd.args(["-c:v", "libx264", "-c:a", "aac", "-movflags", "+faststart"]);
        }
        "mkv" => {
            cmd.args(["-c:v", "copy", "-c:a", "copy"]);
        }
        "webm" => {
            cmd.args(["-c:v", "libvpx-vp9", "-c:a", "libopus"]);
        }
        _ => {
            return Err(AppError::Message(format!(
                "Unsupported format: {}",
                req.format
            )));
        }
    }

    cmd.args(["-y"])
        .arg(&output)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::Message(format!("Failed to start ffmpeg: {}", e)))?;

    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::Message("Failed to capture stderr".into()))?;

    let reader = BufReader::new(stderr);
    let mut lines = reader.lines();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(progress) = parse_ffmpeg_progress(&line, duration) {
            let _ = progress_tx.send((job_id.clone(), progress));
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| AppError::Message(format!("ffmpeg failed: {}", e)))?;

    if !status.success() {
        return Err(AppError::Message("ffmpeg process failed".into()));
    }

    Ok(output.to_string_lossy().into_owned())
}

pub async fn create_gif(
    app: &AppHandle,
    req: GifRequest,
    job_id: String,
    progress_tx: tokio::sync::mpsc::UnboundedSender<(String, f32)>,
) -> Result<String, AppError> {
    let input = sanitize_path(&req.input_path)?;
    let output = ensure_output_dir(&req.output_path)?;
    let ffmpeg = resolve_ffmpeg(app)?;

    let duration = req.duration.unwrap_or(5.0);

    let mut cmd = Command::new(&ffmpeg);
    cmd.args(["-i"]).arg(&input);

    if let Some(start) = req.start_time {
        cmd.args(["-ss", &start.to_string()]);
    }

    if let Some(dur) = req.duration {
        cmd.args(["-t", &dur.to_string()]);
    }

    cmd.args([
        "-vf",
        &format!("fps={},scale={}:-1:flags=lanczos", req.fps, req.width),
        "-y",
    ])
    .arg(&output)
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::Message(format!("Failed to start ffmpeg: {}", e)))?;

    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::Message("Failed to capture stderr".into()))?;

    let reader = BufReader::new(stderr);
    let mut lines = reader.lines();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(progress) = parse_ffmpeg_progress(&line, duration) {
            let _ = progress_tx.send((job_id.clone(), progress));
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| AppError::Message(format!("ffmpeg failed: {}", e)))?;

    if !status.success() {
        return Err(AppError::Message("ffmpeg process failed".into()));
    }

    Ok(output.to_string_lossy().into_owned())
}

pub async fn extract_audio(
    app: &AppHandle,
    req: ExtractAudioRequest,
    job_id: String,
    progress_tx: tokio::sync::mpsc::UnboundedSender<(String, f32)>,
) -> Result<String, AppError> {
    let input = sanitize_path(&req.input_path)?;
    let output = ensure_output_dir(&req.output_path)?;
    let ffmpeg = resolve_ffmpeg(app)?;

    let info = get_media_info(app, &req.input_path).await?;
    let duration = info.duration.unwrap_or(1.0);

    let mut cmd = Command::new(&ffmpeg);
    cmd.args(["-i"]).arg(&input).args(["-vn"]);

    match req.format.to_lowercase().as_str() {
        "mp3" => {
            cmd.args(["-c:a", "libmp3lame", "-q:a", "2"]);
        }
        "m4a" | "aac" => {
            cmd.args(["-c:a", "aac", "-b:a", "192k"]);
        }
        "wav" => {
            cmd.args(["-c:a", "pcm_s16le"]);
        }
        "opus" => {
            cmd.args(["-c:a", "libopus", "-b:a", "128k"]);
        }
        _ => {
            return Err(AppError::Message(format!(
                "Unsupported audio format: {}",
                req.format
            )));
        }
    }

    cmd.args(["-y"])
        .arg(&output)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::Message(format!("Failed to start ffmpeg: {}", e)))?;

    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::Message("Failed to capture stderr".into()))?;

    let reader = BufReader::new(stderr);
    let mut lines = reader.lines();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(progress) = parse_ffmpeg_progress(&line, duration) {
            let _ = progress_tx.send((job_id.clone(), progress));
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| AppError::Message(format!("ffmpeg failed: {}", e)))?;

    if !status.success() {
        return Err(AppError::Message("ffmpeg process failed".into()));
    }

    Ok(output.to_string_lossy().into_owned())
}

pub async fn resize_video(
    app: &AppHandle,
    req: ResizeRequest,
    job_id: String,
    progress_tx: tokio::sync::mpsc::UnboundedSender<(String, f32)>,
) -> Result<String, AppError> {
    let input = sanitize_path(&req.input_path)?;
    let output = ensure_output_dir(&req.output_path)?;
    let ffmpeg = resolve_ffmpeg(app)?;

    let info = get_media_info(app, &req.input_path).await?;
    let duration = info.duration.unwrap_or(1.0);

    let mut cmd = Command::new(&ffmpeg);
    cmd.args(["-i"])
        .arg(&input)
        .args([
            "-vf",
            &format!("scale={}:{}:force_original_aspect_ratio=decrease", req.width, req.height),
            "-c:v",
            "libx264",
            "-crf",
            "23",
            "-c:a",
            "copy",
            "-y",
        ])
        .arg(&output)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::Message(format!("Failed to start ffmpeg: {}", e)))?;

    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::Message("Failed to capture stderr".into()))?;

    let reader = BufReader::new(stderr);
    let mut lines = reader.lines();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(progress) = parse_ffmpeg_progress(&line, duration) {
            let _ = progress_tx.send((job_id.clone(), progress));
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| AppError::Message(format!("ffmpeg failed: {}", e)))?;

    if !status.success() {
        return Err(AppError::Message("ffmpeg process failed".into()));
    }

    Ok(output.to_string_lossy().into_owned())
}

pub async fn remove_audio_track(
    app: &AppHandle,
    input_path: &str,
    output_path: &str,
    job_id: String,
    progress_tx: tokio::sync::mpsc::UnboundedSender<(String, f32)>,
) -> Result<String, AppError> {
    let input = sanitize_path(input_path)?;
    let output = ensure_output_dir(output_path)?;
    let ffmpeg = resolve_ffmpeg(app)?;

    let info = get_media_info(app, input_path).await?;
    let duration = info.duration.unwrap_or(1.0);

    let mut cmd = Command::new(&ffmpeg);
    cmd.args(["-i"])
        .arg(&input)
        .args(["-c:v", "copy", "-an", "-y"])
        .arg(&output)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::Message(format!("Failed to start ffmpeg: {}", e)))?;

    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::Message("Failed to capture stderr".into()))?;

    let reader = BufReader::new(stderr);
    let mut lines = reader.lines();

    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(progress) = parse_ffmpeg_progress(&line, duration) {
            let _ = progress_tx.send((job_id.clone(), progress));
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| AppError::Message(format!("ffmpeg failed: {}", e)))?;

    if !status.success() {
        return Err(AppError::Message("ffmpeg process failed".into()));
    }

    Ok(output.to_string_lossy().into_owned())
}

fn parse_ffmpeg_progress(line: &str, total_duration: f64) -> Option<f32> {
    if line.contains("time=") {
        for part in line.split_whitespace() {
            if let Some(time_str) = part.strip_prefix("time=") {
                if let Some(seconds) = parse_time_to_seconds(time_str) {
                    let progress = (seconds / total_duration * 100.0).min(100.0);
                    return Some(progress as f32);
                }
            }
        }
    }
    None
}

fn parse_time_to_seconds(time: &str) -> Option<f64> {
    let parts: Vec<&str> = time.split(':').collect();
    if parts.len() == 3 {
        let hours: f64 = parts[0].parse().ok()?;
        let minutes: f64 = parts[1].parse().ok()?;
        let seconds: f64 = parts[2].parse().ok()?;
        Some(hours * 3600.0 + minutes * 60.0 + seconds)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_time_to_seconds() {
        assert_eq!(parse_time_to_seconds("00:00:10"), Some(10.0));
        assert_eq!(parse_time_to_seconds("00:01:30"), Some(90.0));
        assert_eq!(parse_time_to_seconds("01:00:00"), Some(3600.0));
        assert_eq!(parse_time_to_seconds("invalid"), None);
    }

    #[test]
    fn test_parse_ffmpeg_progress() {
        let line = "frame=  123 fps=30 q=28.0 size=    1234kB time=00:00:05.00 bitrate=1234.5kbits/s";
        let progress = parse_ffmpeg_progress(line, 10.0);
        assert!(progress.is_some());
        assert!((progress.unwrap() - 50.0).abs() < 1.0);
    }
}
