use std::path::{Path, PathBuf};

use std::sync::OnceLock;

use tauri::{AppHandle, Manager};

use crate::errors::AppError;

static JS_RUNTIME: OnceLock<Option<(String, PathBuf)>> = OnceLock::new();

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct BinaryPaths {
    pub ytdlp: PathBuf,
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}

pub fn platform_dir() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "windows-x64",
        ("macos", "aarch64") => "macos-aarch64",
        ("macos", "x86_64") => "macos-x64",
        ("linux", "x86_64") => "linux-x64",
        ("linux", "aarch64") => "linux-aarch64",
        _ => "windows-x64",
    }
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn bundled(app: &AppHandle, tool: &str, file: &str) -> Option<PathBuf> {
    let resource = app.path().resource_dir().ok()?;
    let candidates = [
        resource
            .join("resources")
            .join("binaries")
            .join(tool)
            .join(platform_dir())
            .join(file),
        resource
            .join("binaries")
            .join(tool)
            .join(platform_dir())
            .join(file),
        resource.join(tool).join(platform_dir()).join(file),
    ];
    candidates.into_iter().find(|path| path.exists())
}

fn from_env(var: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|path| path.exists())
}

fn from_which(name: &str) -> Option<PathBuf> {
    which::which(name).ok()
}

pub fn detect_js_runtime() -> Option<(String, PathBuf)> {
    JS_RUNTIME.get_or_init(detect_js_runtime_inner).clone()
}

fn is_usable_bin(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let text = path.to_string_lossy();
    if text.contains("WindowsApps") {
        return false;
    }
    match path.metadata() {
        Ok(meta) => meta.len() >= 8_192,
        Err(_) => false,
    }
}

fn detect_js_runtime_inner() -> Option<(String, PathBuf)> {
    if let Some(path) = from_which("deno").filter(|path| is_usable_bin(path)) {
        return Some(("deno".into(), path));
    }
    for candidate in [
        PathBuf::from(r"C:\Program Files\nodejs\node.exe"),
        PathBuf::from(r"C:\Program Files (x86)\nodejs\node.exe"),
    ] {
        if is_usable_bin(&candidate) {
            return Some(("node".into(), candidate));
        }
    }
    if let Some(path) = from_which("node").filter(|path| is_usable_bin(path)) {
        return Some(("node".into(), path));
    }
    if let Some(path) = from_which("bun").filter(|path| is_usable_bin(path)) {
        return Some(("bun".into(), path));
    }
    None
}

pub fn to_forward_slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn beside_exe(file: &str) -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let candidates = [
        dir.join(file),
        dir.join("binaries").join(file),
        dir.join("resources").join("binaries").join("yt-dlp").join(platform_dir()).join(file),
        dir.join("resources").join("binaries").join("ffmpeg").join(platform_dir()).join(file),
    ];
    candidates.into_iter().find(|path| path.exists())
}

pub fn resolve_ytdlp(app: &AppHandle) -> Result<PathBuf, AppError> {
    from_env("YT_DLP_PATH")
        .or_else(|| beside_exe(&exe("yt-dlp")))
        .or_else(|| managed_ytdlp(app).filter(|path| path.exists()))
        .or_else(|| bundled(app, "yt-dlp", &exe("yt-dlp")))
        .or_else(|| from_which("yt-dlp"))
        .ok_or_else(|| AppError::MissingBinary("yt-dlp".into()))
}

pub fn resolve_ffmpeg(app: &AppHandle) -> Result<PathBuf, AppError> {
    from_env("FFMPEG_PATH")
        .or_else(|| beside_exe(&exe("ffmpeg")))
        .or_else(|| bundled(app, "ffmpeg", &exe("ffmpeg")))
        .or_else(|| from_which("ffmpeg"))
        .or_else(|| from_winget(&exe("ffmpeg")))
        .ok_or_else(|| AppError::MissingBinary("FFmpeg".into()))
}

/// WinGet installs land outside PATH for non-interactive processes, so look
/// through its package folders before giving up on a system FFmpeg.
fn from_winget(file: &str) -> Option<PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)?
        .join("Microsoft")
        .join("WinGet")
        .join("Packages");
    let packages = std::fs::read_dir(root).ok()?;
    for package in packages.flatten() {
        if !package.file_name().to_string_lossy().to_lowercase().contains("ffmpeg") {
            continue;
        }
        if let Some(found) = find_file_shallow(&package.path(), file, 4) {
            return Some(found);
        }
    }
    None
}

fn find_file_shallow(dir: &Path, file: &str, depth: usize) -> Option<PathBuf> {
    let candidate = dir.join(file);
    if candidate.is_file() {
        return Some(candidate);
    }
    if depth == 0 {
        return None;
    }
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        if entry.path().is_dir() {
            if let Some(found) = find_file_shallow(&entry.path(), file, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

pub fn resolve_ffprobe(app: &AppHandle) -> Result<PathBuf, AppError> {
    from_env("FFPROBE_PATH")
        .or_else(|| beside_exe(&exe("ffprobe")))
        .or_else(|| bundled(app, "ffmpeg", &exe("ffprobe")))
        .or_else(|| from_which("ffprobe"))
        .or_else(|| from_winget(&exe("ffprobe")))
        .ok_or_else(|| AppError::MissingBinary("FFprobe".into()))
}

#[allow(dead_code)]
pub fn resolve_all(app: &AppHandle) -> Result<BinaryPaths, AppError> {
    Ok(BinaryPaths {
        ytdlp: resolve_ytdlp(app)?,
        ffmpeg: resolve_ffmpeg(app)?,
        ffprobe: resolve_ffprobe(app)?,
    })
}

pub fn ytdlp_managed_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    managed_ytdlp(app).ok_or_else(|| AppError::Message("Could not resolve application data folder.".into()))
}

fn managed_ytdlp(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_local_data_dir().ok()?.join("binaries");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join(exe("yt-dlp")))
}

#[allow(dead_code)]
pub fn ffmpeg_dir(ffmpeg: &Path) -> PathBuf {
    ffmpeg
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn first_version_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| line.to_string())
}
