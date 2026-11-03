//! FFmpeg tools: trim, compress, convert, GIF, audio, resize, remove audio and
//! media info. Every job runs in the background with real progress parsed
//! from `-progress pipe:1`, and can be cancelled.
//!
//! Arguments are always passed as a list (never through a shell), paths must
//! be absolute, and output extensions are checked per tool.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tokio::process::Command;

use crate::binaries::resolve_ffprobe;
use crate::errors::AppError;

#[cfg(windows)]
#[allow(unused_imports)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FFmpegJob {
    pub id: String,
    pub tool: String,
    pub status: JobStatus,
    pub progress: f32,
    pub input_path: String,
    pub output_path: Option<String>,
    pub error: Option<String>,
    pub started_at: String,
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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub duration: Option<f64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub codec: Option<String>,
    pub audio_codec: Option<String>,
    pub fps: Option<String>,
    pub sample_rate: Option<String>,
    pub channels: Option<u32>,
    pub bitrate: Option<String>,
    pub format: Option<String>,
    pub size: Option<u64>,
    pub has_video: bool,
    pub has_audio: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ToolOptions {
    pub start: Option<f64>,
    pub end: Option<f64>,
    pub duration: Option<f64>,
    pub fast_copy: bool,
    pub target_size_mb: Option<f64>,
    pub quality: Option<String>,
    pub fps: Option<u32>,
    pub width: Option<i32>,
    pub height: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolRequest {
    /// trim | compress | convertVideo | gif | extractAudio | convertAudio | resize | removeAudio
    pub tool: String,
    pub input_path: String,
    /// Full output file path, or empty to save next to the input.
    #[serde(default)]
    pub output_path: String,
    /// Wanted output extension when `output_path` is empty (mp4, mp3, ...).
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub options: ToolOptions,
}

pub const TOOLS: &[&str] = &[
    "trim",
    "compress",
    "convertVideo",
    "gif",
    "extractAudio",
    "convertAudio",
    "resize",
    "removeAudio",
];

const VIDEO_EXTS: &[&str] = &["mp4", "mkv", "webm", "mov"];
const AUDIO_EXTS: &[&str] = &["mp3", "m4a", "wav", "opus", "flac", "ogg"];

fn msg(text: &str) -> AppError {
    AppError::Message(text.to_string())
}

fn ext_of(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

pub fn allowed_exts(tool: &str, input: &Path) -> &'static [&'static str] {
    match tool {
        "gif" => &["gif"],
        "extractAudio" | "convertAudio" => AUDIO_EXTS,
        "trim" => {
            if AUDIO_EXTS.contains(&ext_of(input).as_str()) {
                AUDIO_EXTS
            } else {
                VIDEO_EXTS
            }
        }
        _ => VIDEO_EXTS,
    }
}

fn default_ext(tool: &str, input: &Path) -> String {
    let current = ext_of(input);
    let allowed = allowed_exts(tool, input);
    if allowed.contains(&current.as_str()) && tool != "convertVideo" && tool != "convertAudio" {
        return current;
    }
    match tool {
        "gif" => "gif".into(),
        "extractAudio" | "convertAudio" => "mp3".into(),
        _ => "mp4".into(),
    }
}

fn suffix_for(tool: &str) -> &'static str {
    match tool {
        "trim" => "trimmed",
        "compress" => "compressed",
        "convertVideo" | "convertAudio" => "converted",
        "gif" => "gif",
        "extractAudio" => "audio",
        "resize" => "resized",
        "removeAudio" => "muted",
        _ => "output",
    }
}

/// Resolve and validate input and output paths for a request.
pub fn resolve_paths(req: &ToolRequest) -> Result<(PathBuf, PathBuf), AppError> {
    if !TOOLS.contains(&req.tool.as_str()) {
        return Err(msg("Unknown tool"));
    }
    let input = PathBuf::from(req.input_path.trim());
    if !input.is_absolute() || !input.is_file() {
        return Err(msg("Choose an existing input file."));
    }
    let output = if req.output_path.trim().is_empty() {
        let ext = {
            let wanted = req.format.trim().trim_start_matches('.').to_ascii_lowercase();
            if !wanted.is_empty() && allowed_exts(&req.tool, &input).contains(&wanted.as_str()) {
                wanted
            } else {
                default_ext(&req.tool, &input)
            }
        };
        unique_path(&input, suffix_for(&req.tool), &ext)
    } else {
        PathBuf::from(req.output_path.trim())
    };
    if !output.is_absolute() {
        return Err(msg("The output path must be a full path."));
    }
    let out_ext = ext_of(&output);
    if !allowed_exts(&req.tool, &input).contains(&out_ext.as_str()) {
        return Err(msg("This output file type is not supported by this tool."));
    }
    if same_file(&input, &output) {
        return Err(msg("The output file must be different from the input file."));
    }
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            std::fs::create_dir_all(parent)?;
        }
    }
    Ok((input, output))
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

fn unique_path(input: &Path, suffix: &str, ext: &str) -> PathBuf {
    let dir = input.parent().map(Path::to_path_buf).unwrap_or_default();
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let mut candidate = dir.join(format!("{stem}-{suffix}.{ext}"));
    let mut n = 2;
    while candidate.exists() {
        candidate = dir.join(format!("{stem}-{suffix}-{n}.{ext}"));
        n += 1;
    }
    candidate
}

fn secs(value: f64) -> String {
    format!("{:.3}", value.max(0.0))
}

fn audio_codec_args(ext: &str) -> Vec<String> {
    let v: &[&str] = match ext {
        "mp3" => &["-c:a", "libmp3lame", "-q:a", "2"],
        "m4a" => &["-c:a", "aac", "-b:a", "192k"],
        "wav" => &["-c:a", "pcm_s16le"],
        "opus" => &["-c:a", "libopus", "-b:a", "128k"],
        "flac" => &["-c:a", "flac"],
        "ogg" => &["-c:a", "libvorbis", "-q:a", "5"],
        _ => &["-c:a", "aac", "-b:a", "192k"],
    };
    v.iter().map(|s| s.to_string()).collect()
}

fn video_codec_args(ext: &str, crf: u32) -> Vec<String> {
    let crf = crf.to_string();
    match ext {
        "webm" => vec![
            "-c:v".into(), "libvpx-vp9".into(), "-crf".into(), (crf.parse::<u32>().unwrap_or(23) + 8).to_string(),
            "-b:v".into(), "0".into(), "-row-mt".into(), "1".into(),
            "-c:a".into(), "libopus".into(), "-b:a".into(), "128k".into(),
        ],
        _ => vec![
            "-c:v".into(), "libx264".into(), "-preset".into(), "veryfast".into(), "-crf".into(), crf,
            "-pix_fmt".into(), "yuv420p".into(),
            "-c:a".into(), "aac".into(), "-b:a".into(), "160k".into(),
        ],
    }
}

/// Build the ffmpeg argument list (without the binary) and the expected
/// output duration used for progress. `input_duration` comes from ffprobe.
pub fn build_args(
    req: &ToolRequest,
    input: &Path,
    output: &Path,
    input_duration: Option<f64>,
) -> Result<(Vec<String>, Option<f64>), AppError> {
    let o = &req.options;
    let out_ext = ext_of(output);
    let total = input_duration.filter(|d| *d > 0.0);
    let mut args: Vec<String> = vec![
        "-hide_banner".into(),
        "-nostdin".into(),
        "-y".into(),
        "-loglevel".into(),
        "error".into(),
        "-progress".into(),
        "pipe:1".into(),
        "-nostats".into(),
    ];
    let input_arg = input.to_string_lossy().into_owned();
    let mut expected = total;
    let mut post: Vec<String> = Vec::new();
    match req.tool.as_str() {
        "trim" => {
            let start = o.start.unwrap_or(0.0).max(0.0);
            let end = o.end.or(total).ok_or_else(|| msg("Set an end time."))?;
            if end <= start {
                return Err(msg("The end time must be after the start time."));
            }
            if let Some(t) = total {
                if start >= t {
                    return Err(msg("The start time is after the end of the file."));
                }
            }
            args.extend(["-ss".into(), secs(start)]);
            args.extend(["-i".into(), input_arg]);
            args.extend(["-t".into(), secs(end - start)]);
            expected = Some(end - start);
            if o.fast_copy {
                post.extend(["-c".into(), "copy".into(), "-avoid_negative_ts".into(), "make_zero".into()]);
            } else if AUDIO_EXTS.contains(&out_ext.as_str()) {
                post.push("-vn".into());
                post.extend(audio_codec_args(&out_ext));
            } else {
                post.extend(video_codec_args(&out_ext, 20));
            }
        }
        "compress" => {
            args.extend(["-i".into(), input_arg]);
            match (o.target_size_mb, total) {
                (Some(size), Some(duration)) if size > 0.0 => {
                    let total_kbps = size * 8192.0 / duration;
                    let video_kbps = (total_kbps - 128.0).max(150.0).round() as u64;
                    post.extend([
                        "-c:v".into(), "libx264".into(), "-preset".into(), "medium".into(),
                        "-b:v".into(), format!("{video_kbps}k"),
                        "-maxrate".into(), format!("{}k", video_kbps * 3 / 2),
                        "-bufsize".into(), format!("{}k", video_kbps * 2),
                        "-pix_fmt".into(), "yuv420p".into(),
                        "-c:a".into(), "aac".into(), "-b:a".into(), "128k".into(),
                    ]);
                }
                (Some(_), None) => return Err(msg("Could not read the video length to hit a target size; pick a quality level instead.")),
                _ => {
                    let crf = match o.quality.as_deref() {
                        Some("high") => 23,
                        Some("low") => 32,
                        _ => 28,
                    };
                    post.extend([
                        "-c:v".into(), "libx264".into(), "-preset".into(), "medium".into(),
                        "-crf".into(), crf.to_string(), "-pix_fmt".into(), "yuv420p".into(),
                        "-c:a".into(), "aac".into(), "-b:a".into(), "128k".into(),
                    ]);
                }
            }
            if out_ext == "mp4" || out_ext == "mov" {
                post.extend(["-movflags".into(), "+faststart".into()]);
            }
        }
        "convertVideo" => {
            args.extend(["-i".into(), input_arg]);
            if out_ext == "mkv" {
                post.extend(["-map".into(), "0".into(), "-c".into(), "copy".into()]);
            } else {
                post.extend(video_codec_args(&out_ext, 20));
                if out_ext == "mp4" || out_ext == "mov" {
                    post.extend(["-movflags".into(), "+faststart".into()]);
                }
            }
        }
        "gif" => {
            let start = o.start.unwrap_or(0.0).max(0.0);
            let duration = o.duration.unwrap_or(5.0).clamp(0.5, 60.0);
            let fps = o.fps.unwrap_or(12).clamp(1, 30);
            let width = o.width.unwrap_or(480).clamp(64, 1920);
            args.extend(["-ss".into(), secs(start), "-t".into(), secs(duration)]);
            args.extend(["-i".into(), input_arg]);
            expected = Some(duration);
            post.extend([
                "-vf".into(),
                format!("fps={fps},scale={width}:-1:flags=lanczos,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4"),
                "-loop".into(),
                "0".into(),
            ]);
        }
        "extractAudio" | "convertAudio" => {
            args.extend(["-i".into(), input_arg]);
            post.extend(["-vn".into(), "-map".into(), "0:a:0?".into()]);
            post.extend(audio_codec_args(&out_ext));
        }
        "resize" => {
            let width = o.width.unwrap_or(-2);
            let height = o.height.unwrap_or(-2);
            let valid = |v: i32| v == -2 || (16..=7680).contains(&v);
            if !valid(width) || !valid(height) || (width == -2 && height == -2) {
                return Err(msg("Set a width or a height between 16 and 7680."));
            }
            args.extend(["-i".into(), input_arg]);
            post.extend(["-vf".into(), format!("scale={width}:{height}:flags=lanczos")]);
            let mut codec = video_codec_args(&out_ext, 20);
            if out_ext != "webm" {
                // Keep the original audio untouched when the container allows it.
                if let Some(pos) = codec.iter().position(|a| a == "-c:a") {
                    codec.truncate(pos);
                    codec.extend(["-c:a".into(), "aac".into(), "-b:a".into(), "192k".into()]);
                }
            }
            post.extend(codec);
        }
        "removeAudio" => {
            args.extend(["-i".into(), input_arg]);
            post.extend(["-map".into(), "0:v".into(), "-c:v".into(), "copy".into(), "-an".into()]);
        }
        _ => return Err(msg("Unknown tool")),
    }
    args.extend(post);
    args.push(output.to_string_lossy().into_owned());
    Ok((args, expected))
}

/// Read one `-progress` line. Returns elapsed output seconds when present.
pub fn parse_progress_line(line: &str) -> Option<f64> {
    let (key, value) = line.trim().split_once('=')?;
    match key {
        // Both are microseconds (out_time_ms is misnamed in ffmpeg).
        "out_time_us" | "out_time_ms" => value.trim().parse::<f64>().ok().map(|us| us / 1_000_000.0),
        "out_time" => parse_time_to_seconds(value.trim()),
        _ => None,
    }
}

pub fn parse_time_to_seconds(time: &str) -> Option<f64> {
    let parts: Vec<&str> = time.split(':').collect();
    if parts.len() == 3 {
        let hours: f64 = parts[0].parse().ok()?;
        let minutes: f64 = parts[1].parse().ok()?;
        let seconds: f64 = parts[2].parse().ok()?;
        Some(hours * 3600.0 + minutes * 60.0 + seconds)
    } else {
        time.parse::<f64>().ok()
    }
}

pub async fn get_media_info(app: &AppHandle, path: &str) -> Result<MediaInfo, AppError> {
    let input = PathBuf::from(path.trim());
    if !input.is_absolute() || !input.is_file() {
        return Err(msg("Choose an existing file."));
    }
    let ffprobe = resolve_ffprobe(app)?;
    let mut cmd = Command::new(&ffprobe);
    cmd.args([
        "-v",
        "error",
        "-show_entries",
        "format=duration,bit_rate,format_name,size:stream=codec_type,codec_name,width,height,avg_frame_rate,sample_rate,channels",
        "-of",
        "json",
    ])
    .arg(&input)
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = tokio::time::timeout(Duration::from_secs(30), cmd.output())
        .await
        .map_err(|_| msg("ffprobe timed out"))?
        .map_err(|e| AppError::Message(format!("Failed to run ffprobe: {e}")))?;
    if !output.status.success() {
        return Err(msg("This file could not be read. Is it a media file?"));
    }
    let probe: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    Ok(media_info_from_probe(&probe))
}

pub fn media_info_from_probe(probe: &serde_json::Value) -> MediaInfo {
    let mut info = MediaInfo::default();
    let format = probe.get("format");
    let s = |v: Option<&serde_json::Value>, k: &str| {
        v.and_then(|f| f.get(k)).and_then(|d| d.as_str()).map(|d| d.to_string())
    };
    info.duration = s(format, "duration").and_then(|d| d.parse().ok());
    info.bitrate = s(format, "bit_rate");
    info.format = s(format, "format_name");
    info.size = s(format, "size").and_then(|d| d.parse().ok());
    if let Some(streams) = probe.get("streams").and_then(|v| v.as_array()) {
        for stream in streams {
            match stream.get("codec_type").and_then(|t| t.as_str()) {
                Some("video") if !info.has_video => {
                    info.has_video = true;
                    info.width = stream.get("width").and_then(|w| w.as_u64()).map(|w| w as u32);
                    info.height = stream.get("height").and_then(|h| h.as_u64()).map(|h| h as u32);
                    info.codec = s(Some(stream), "codec_name");
                    info.fps = s(Some(stream), "avg_frame_rate").and_then(|r| {
                        let (n, d) = r.split_once('/')?;
                        let (n, d): (f64, f64) = (n.parse().ok()?, d.parse().ok()?);
                        (d > 0.0 && n > 0.0).then(|| format!("{:.2}", n / d))
                    });
                }
                Some("audio") if !info.has_audio => {
                    info.has_audio = true;
                    info.audio_codec = s(Some(stream), "codec_name");
                    info.sample_rate = s(Some(stream), "sample_rate");
                    info.channels = stream.get("channels").and_then(|c| c.as_u64()).map(|c| c as u32);
                }
                _ => {}
            }
        }
    }
    info
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(tool: &str, options: ToolOptions) -> ToolRequest {
        ToolRequest {
            tool: tool.into(),
            input_path: String::new(),
            output_path: String::new(),
            format: String::new(),
            options,
        }
    }

    fn io(out: &str) -> (PathBuf, PathBuf) {
        (PathBuf::from("/tmp/in video.mp4"), PathBuf::from(out))
    }

    #[test]
    fn parses_time_strings() {
        assert_eq!(parse_time_to_seconds("00:00:10"), Some(10.0));
        assert_eq!(parse_time_to_seconds("01:00:00"), Some(3600.0));
        assert_eq!(parse_time_to_seconds("90.5"), Some(90.5));
        assert_eq!(parse_time_to_seconds("bad"), None);
    }

    #[test]
    fn parses_progress_lines() {
        assert_eq!(parse_progress_line("out_time_us=5000000"), Some(5.0));
        assert_eq!(parse_progress_line("out_time_ms=2500000"), Some(2.5));
        assert_eq!(parse_progress_line("out_time=00:00:03.000000"), Some(3.0));
        assert_eq!(parse_progress_line("progress=continue"), None);
        assert_eq!(parse_progress_line("frame=12"), None);
    }

    #[test]
    fn trim_puts_seek_before_input_and_sets_length() {
        let (i, o) = io("/tmp/out.mp4");
        let r = req("trim", ToolOptions { start: Some(10.0), end: Some(25.0), fast_copy: true, ..Default::default() });
        let (args, expected) = build_args(&r, &i, &o, Some(60.0)).unwrap();
        let ss = args.iter().position(|a| a == "-ss").unwrap();
        let input = args.iter().position(|a| a == "-i").unwrap();
        assert!(ss < input);
        assert!(args.contains(&"copy".to_string()));
        assert_eq!(expected, Some(15.0));
        assert_eq!(args.last().unwrap(), "/tmp/out.mp4");
        // The path with a space stays one argument.
        assert!(args.contains(&"/tmp/in video.mp4".to_string()));
    }

    #[test]
    fn trim_rejects_bad_ranges() {
        let (i, o) = io("/tmp/out.mp4");
        let r = req("trim", ToolOptions { start: Some(30.0), end: Some(10.0), ..Default::default() });
        assert!(build_args(&r, &i, &o, Some(60.0)).is_err());
        let r = req("trim", ToolOptions { start: Some(70.0), end: Some(80.0), ..Default::default() });
        assert!(build_args(&r, &i, &o, Some(60.0)).is_err());
    }

    #[test]
    fn compress_to_target_size_uses_bitrate() {
        let (i, o) = io("/tmp/out.mp4");
        let r = req("compress", ToolOptions { target_size_mb: Some(10.0), ..Default::default() });
        let (args, _) = build_args(&r, &i, &o, Some(80.0)).unwrap();
        // 10 MB over 80 s = 1024 kbps total, minus 128 kbps audio.
        assert!(args.contains(&"896k".to_string()));
        let r = req("compress", ToolOptions { quality: Some("low".into()), ..Default::default() });
        let (args, _) = build_args(&r, &i, &o, None).unwrap();
        assert!(args.contains(&"32".to_string()));
    }

    #[test]
    fn gif_clamps_values() {
        let (i, o) = io("/tmp/out.gif");
        let r = req("gif", ToolOptions { fps: Some(120), width: Some(5000), duration: Some(500.0), ..Default::default() });
        let (args, expected) = build_args(&r, &i, &o, Some(600.0)).unwrap();
        let vf = args.iter().find(|a| a.starts_with("fps=")).unwrap();
        assert!(vf.starts_with("fps=30,scale=1920:-1"));
        assert_eq!(expected, Some(60.0));
    }

    #[test]
    fn audio_tools_pick_codec_by_extension() {
        let (i, o) = io("/tmp/out.m4a");
        let (args, _) = build_args(&req("extractAudio", ToolOptions::default()), &i, &o, Some(5.0)).unwrap();
        assert!(args.contains(&"-vn".to_string()) && args.contains(&"aac".to_string()));
        let o = PathBuf::from("/tmp/out.mp3");
        let (args, _) = build_args(&req("convertAudio", ToolOptions::default()), &i, &o, Some(5.0)).unwrap();
        assert!(args.contains(&"libmp3lame".to_string()));
    }

    #[test]
    fn resize_and_remove_audio() {
        let (i, o) = io("/tmp/out.mp4");
        let r = req("resize", ToolOptions { width: Some(1280), height: None, ..Default::default() });
        let (args, _) = build_args(&r, &i, &o, Some(5.0)).unwrap();
        assert!(args.contains(&"scale=1280:-2:flags=lanczos".to_string()));
        let r = req("resize", ToolOptions { width: Some(5), ..Default::default() });
        assert!(build_args(&r, &i, &o, Some(5.0)).is_err());
        let (args, _) = build_args(&req("removeAudio", ToolOptions::default()), &i, &o, Some(5.0)).unwrap();
        assert!(args.contains(&"-an".to_string()));
    }

    #[test]
    fn allowed_extensions_per_tool() {
        let video = Path::new("/tmp/a.mp4");
        assert!(allowed_exts("gif", video).contains(&"gif"));
        assert!(!allowed_exts("extractAudio", video).contains(&"mp4"));
        assert!(allowed_exts("trim", Path::new("/tmp/a.mp3")).contains(&"mp3"));
        assert_eq!(default_ext("convertVideo", video), "mp4");
        assert_eq!(default_ext("extractAudio", video), "mp3");
    }

    #[test]
    fn resolve_paths_validates() {
        let dir = std::env::temp_dir().join(format!("ytd-tools-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("clip.mp4");
        std::fs::write(&input, b"x").unwrap();
        let mut r = req("trim", ToolOptions::default());
        r.input_path = input.to_string_lossy().into_owned();
        let (_, out) = resolve_paths(&r).unwrap();
        assert!(out.ends_with("clip-trimmed.mp4"));
        r.output_path = input.to_string_lossy().into_owned();
        assert!(resolve_paths(&r).is_err(), "output must differ from input");
        r.output_path = dir.join("x.exe").to_string_lossy().into_owned();
        assert!(resolve_paths(&r).is_err(), "bad extension");
        r.output_path = "relative.mp4".into();
        assert!(resolve_paths(&r).is_err(), "relative path");
        r.tool = "rm".into();
        assert!(resolve_paths(&r).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn media_info_reads_streams() {
        let probe = serde_json::json!({
            "format": {"duration": "12.5", "bit_rate": "800000", "format_name": "mov,mp4", "size": "1250000"},
            "streams": [
                {"codec_type": "video", "codec_name": "h264", "width": 1920, "height": 1080, "avg_frame_rate": "30000/1001"},
                {"codec_type": "audio", "codec_name": "aac", "sample_rate": "48000", "channels": 2}
            ]
        });
        let info = media_info_from_probe(&probe);
        assert_eq!(info.width, Some(1920));
        assert_eq!(info.codec.as_deref(), Some("h264"));
        assert_eq!(info.audio_codec.as_deref(), Some("aac"));
        assert_eq!(info.fps.as_deref(), Some("29.97"));
        assert!(info.has_audio && info.has_video);
    }
}
