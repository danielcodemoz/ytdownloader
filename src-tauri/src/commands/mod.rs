use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::oneshot;

use crate::binaries::{resolve_ytdlp, ytdlp_managed_path};
use crate::downloader::metadata::MetadataService;
use crate::downloader::queue::DownloadManager;
use crate::downloader::runner::YtDlpRunner;
use crate::errors::AppError;
use crate::history;
use crate::logging::LogStore;
use crate::media::ffmpeg::{ffmpeg_status, ffprobe_status, ytdlp_status};
use crate::media::tools::{FFmpegJob, MediaInfo, ToolRequest};
use crate::models::{
    AnalyzeResult, AppSettings, AudioProbeResult, BinaryVersions, CreateScheduleRequest,
    DiagnosticsInfo, DownloadTask, HistoryItem, LogEntry, ScheduledDownload, StartDownloadsRequest,
    WatchNotice, WatchPlaylistRequest, WatchedPlaylist, YtdlpUpdateInfo,
};
use crate::schedule;
use crate::settings;
use crate::tools_manager::ToolsManager;
use crate::watch;

pub struct AppState {
    pub manager: Arc<DownloadManager>,
    pub tools: Arc<ToolsManager>,
}

fn err(error: AppError) -> String {
    error.user_message()
}

#[tauri::command]
pub async fn analyze_urls(
    app: AppHandle,
    urls: Vec<String>,
    queries: Option<Vec<String>>,
) -> Result<AnalyzeResult, String> {
    MetadataService::analyze(&app, urls, queries.unwrap_or_default())
        .await
        .map_err(err)
}

#[tauri::command]
pub async fn probe_audio_languages(
    app: AppHandle,
    urls: Vec<String>,
) -> Result<Vec<AudioProbeResult>, String> {
    MetadataService::probe_audio_languages(&app, urls)
        .await
        .map_err(err)
}

#[tauri::command]
pub fn start_downloads(
    state: State<'_, AppState>,
    payload: StartDownloadsRequest,
) -> Result<Vec<DownloadTask>, String> {
    Ok(state.manager.enqueue(payload))
}

#[tauri::command]
pub fn cancel_download(state: State<'_, AppState>, task_id: String) -> Result<(), String> {
    state.manager.cancel(&task_id);
    Ok(())
}

#[tauri::command]
pub fn cancel_all(state: State<'_, AppState>) -> Result<(), String> {
    state.manager.cancel_all();
    Ok(())
}

#[tauri::command]
pub fn retry_download(state: State<'_, AppState>, task_id: String) -> Result<(), String> {
    state.manager.retry(&task_id);
    Ok(())
}

#[tauri::command]
pub fn retry_failed(state: State<'_, AppState>) -> Result<(), String> {
    state.manager.retry_failed();
    Ok(())
}

#[tauri::command]
pub fn pause_download(state: State<'_, AppState>, task_id: String) -> Result<(), String> {
    state.manager.pause(&task_id);
    Ok(())
}

#[tauri::command]
pub fn resume_download(state: State<'_, AppState>, task_id: String) -> Result<(), String> {
    state.manager.resume(&task_id);
    Ok(())
}

#[tauri::command]
pub fn reorder_queue(state: State<'_, AppState>, ids: Vec<String>) -> Result<(), String> {
    state.manager.reorder(ids);
    Ok(())
}

#[tauri::command]
pub fn remove_download(state: State<'_, AppState>, task_id: String) -> Result<(), String> {
    state.manager.remove(&task_id);
    Ok(())
}

#[tauri::command]
pub fn clear_completed(state: State<'_, AppState>) -> Result<(), String> {
    state.manager.clear_completed();
    Ok(())
}

#[tauri::command]
pub fn get_queue(state: State<'_, AppState>) -> Result<Vec<DownloadTask>, String> {
    Ok(state.manager.list())
}

/// Page links waiting in the paste box. Peek does not start a download.
#[tauri::command]
pub fn peek_deep_link_results(app: AppHandle) -> Vec<crate::deep_link::DeepLinkResult> {
    app.try_state::<crate::deep_link::DeepLinkInbox>()
        .map(|inbox| inbox.peek())
        .unwrap_or_default()
}

#[tauri::command]
pub fn ack_deep_link_results(app: AppHandle, ids: Vec<u64>) {
    if let Some(inbox) = app.try_state::<crate::deep_link::DeepLinkInbox>() {
        inbox.ack(&ids);
    }
}

#[tauri::command]
pub async fn choose_download_directory(app: AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = oneshot::channel();
    app.dialog()
        .file()
        .set_title("Download location")
        .pick_folder(move |folder| {
            let _ = tx.send(folder);
        });
    let folder = rx.await.unwrap_or(None);
    Ok(folder.and_then(|path| match path {
        FilePath::Path(path) => Some(path.to_string_lossy().into_owned()),
        FilePath::Url(url) => Some(url.to_string()),
    }))
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Result<AppSettings, String> {
    Ok(settings::load_settings(&app))
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let mut settings = settings;
    settings::normalize_new_fields(&mut settings);
    settings::save_settings(&app, &settings).map_err(err)?;
    state.manager.set_parallel(settings.parallel_downloads);
    crate::hotkeys::apply(&app, &settings)?;
    Ok(settings)
}

#[tauri::command]
pub async fn get_binary_versions(app: AppHandle) -> Result<BinaryVersions, String> {
    Ok(BinaryVersions {
        app_version: env!("CARGO_PKG_VERSION").into(),
        ytdlp: ytdlp_status(&app).await,
        ffmpeg: ffmpeg_status(&app).await,
        ffprobe: ffprobe_status(&app).await,
    })
}

#[tauri::command]
pub async fn get_diagnostics(app: AppHandle) -> Result<DiagnosticsInfo, String> {
    let settings = settings::load_settings(&app);
    let internet = tokio::time::timeout(
        Duration::from_secs(5),
        reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .map_err(|e| e.to_string())?
            .head("https://www.youtube.com")
            .send(),
    )
    .await
    .ok()
    .and_then(|r| r.ok())
    .map(|r| r.status().is_success() || r.status().as_u16() == 301 || r.status().as_u16() == 302)
    .unwrap_or(false);

    Ok(DiagnosticsInfo {
        app_version: env!("CARGO_PKG_VERSION").into(),
        ytdlp: ytdlp_status(&app).await,
        ffmpeg: ffmpeg_status(&app).await,
        ffprobe: ffprobe_status(&app).await,
        internet,
        download_directory: settings.download_directory.clone(),
        download_directory_valid: Path::new(&settings.download_directory).exists(),
    })
}

#[tauri::command]
pub async fn check_ytdlp_update(app: AppHandle) -> Result<YtdlpUpdateInfo, String> {
    let current = ytdlp_status(&app).await.version;
    let client = reqwest::Client::builder()
        .user_agent("ytDownloader/1.0")
        .build()
        .map_err(|e| e.to_string())?;
    let release: serde_json::Value = client
        .get("https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let latest = release
        .get("tag_name")
        .and_then(|v| v.as_str())
        .map(|v| v.trim_start_matches('v').to_string());
    let update_available = match (&current, &latest) {
        (Some(cur), Some(lat)) => normalize_ver(cur) != normalize_ver(lat),
        (None, Some(_)) => true,
        _ => false,
    };
    Ok(YtdlpUpdateInfo {
        current,
        latest,
        update_available,
        release_url: release
            .get("html_url")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
    })
}

#[tauri::command]
pub async fn update_ytdlp(app: AppHandle) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .user_agent("ytDownloader/1.0")
        .build()
        .map_err(|e| e.to_string())?;
    let bytes = client
        .get("https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    if bytes.len() < 1_000_000 {
        return Err("The yt-dlp download did not complete successfully.".into());
    }
    let dest = ytdlp_managed_path(&app).or_else(|_| resolve_ytdlp(&app)).map_err(err)?;
    atomic_replace(&dest, &bytes).map_err(err)?;
    let mut version = "updated".to_string();
    if let Ok(ffmpeg) = crate::binaries::resolve_ffmpeg(&app) {
        let runner = YtDlpRunner::new(dest.clone(), ffmpeg);
        if let Ok((stdout, stderr, _)) = runner.run_collect(vec!["--version".into()]).await {
            version = crate::binaries::first_version_line(&stdout)
                .or_else(|| crate::binaries::first_version_line(&stderr))
                .unwrap_or(version);
        }
    }
    Ok(version)
}

#[tauri::command]
pub async fn clear_ytdlp_cache(app: AppHandle) -> Result<(), String> {
    let runner = YtDlpRunner::new(
        resolve_ytdlp(&app).map_err(err)?,
        crate::binaries::resolve_ffmpeg(&app).map_err(err)?,
    );
    runner
        .run_collect(vec!["--rm-cache-dir".into()])
        .await
        .map_err(err)?;
    Ok(())
}

#[tauri::command]
pub fn get_history(app: AppHandle) -> Result<Vec<HistoryItem>, String> {
    Ok(history::load_history(&app))
}

#[tauri::command]
pub fn clear_history(app: AppHandle) -> Result<(), String> {
    history::clear_history(&app).map_err(err)
}

#[tauri::command]
pub async fn export_history_pdf(app: AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = oneshot::channel();
    app.dialog()
        .file()
        .set_title("Export history")
        .add_filter("PDF", &["pdf"])
        .set_file_name(&format!(
            "ytDownloader Videos Report - {}.pdf",
            chrono::Local::now().format("%d-%m-%Y")
        ))
        .save_file(move |file| {
            let _ = tx.send(file);
        });
    let dest = match rx.await.unwrap_or(None) {
        Some(FilePath::Path(path)) => path,
        Some(FilePath::Url(url)) => PathBuf::from(url.to_string()),
        None => return Ok(None),
    };
    history::export_history_pdf(&app, &dest).map_err(err)?;
    Ok(Some(dest.to_string_lossy().into_owned()))
}

#[tauri::command]
pub fn list_watched_playlists(app: AppHandle) -> Result<Vec<WatchedPlaylist>, String> {
    Ok(watch::load_watched(&app))
}

#[tauri::command]
pub fn watch_playlist(
    app: AppHandle,
    state: State<'_, AppState>,
    payload: WatchPlaylistRequest,
) -> Result<WatchedPlaylist, String> {
    watch::upsert_watch(&app, payload, &state.manager.list()).map_err(err)
}

#[tauri::command]
pub fn unwatch_playlist(app: AppHandle, playlist_id: String) -> Result<(), String> {
    watch::remove_watch(&app, &playlist_id).map_err(err)
}

#[tauri::command]
pub fn set_watch_auto_download(
    app: AppHandle,
    playlist_id: String,
    enabled: bool,
) -> Result<(), String> {
    watch::set_auto_download(&app, &playlist_id, enabled).map_err(err)
}

#[tauri::command]
pub fn get_watch_paused(app: AppHandle) -> Result<bool, String> {
    watch::is_paused(&app).map_err(err)
}

#[tauri::command]
pub fn set_watch_paused(app: AppHandle, playlist_id: String, paused: bool) -> Result<(), String> {
    watch::set_paused(&app, &playlist_id, paused).map_err(err)
}

#[tauri::command]
pub fn set_watch_global_paused(app: AppHandle, paused: bool) -> Result<(), String> {
    watch::set_global_paused(&app, paused).map_err(err)
}

#[tauri::command]
pub async fn check_watched_playlists(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<WatchNotice>, String> {
    watch::check_watched(&app, &state.manager).await.map_err(err)
}

#[tauri::command]
pub fn list_schedules(app: AppHandle) -> Result<Vec<ScheduledDownload>, String> {
    Ok(schedule::load_schedules(&app))
}

#[tauri::command]
pub fn create_schedule(
    app: AppHandle,
    payload: CreateScheduleRequest,
) -> Result<ScheduledDownload, String> {
    schedule::create_schedule(&app, payload).map_err(err)
}

#[tauri::command]
pub fn cancel_schedule(app: AppHandle, schedule_id: String) -> Result<(), String> {
    schedule::cancel_schedule(&app, &schedule_id).map_err(err)
}

#[tauri::command]
pub fn remove_schedule(app: AppHandle, schedule_id: String) -> Result<(), String> {
    schedule::remove_schedule(&app, &schedule_id).map_err(err)
}

#[tauri::command]
pub async fn export_link_list(app: AppHandle, urls: Vec<String>) -> Result<Option<String>, String> {
    let (tx, rx) = oneshot::channel();
    app.dialog()
        .file()
        .set_title("Export links")
        .add_filter("Text", &["txt"])
        .set_file_name(&schedule::export_filename())
        .save_file(move |file| {
            let _ = tx.send(file);
        });
    let dest = match rx.await.unwrap_or(None) {
        Some(FilePath::Path(path)) => path,
        Some(FilePath::Url(url)) => PathBuf::from(url.to_string()),
        None => return Ok(None),
    };
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&dest, schedule::export_links_text(&urls)).map_err(|e| e.to_string())?;
    Ok(Some(dest.to_string_lossy().into_owned()))
}

#[tauri::command]
pub fn open_file(app: AppHandle, path: String) -> Result<(), String> {
    let file = PathBuf::from(&path);
    if !file.is_file() {
        // Saved name differs from what we recorded: open the folder instead.
        let mut dir = file.parent().map(Path::to_path_buf).unwrap_or_default();
        while !dir.as_os_str().is_empty() && !dir.is_dir() {
            dir = dir.parent().map(Path::to_path_buf).unwrap_or_default();
        }
        if dir.as_os_str().is_empty() {
            return Err(format!("File not found: {path}"));
        }
        return app
            .opener()
            .open_path(dir.to_string_lossy().to_string(), None::<&str>)
            .map_err(|e| e.to_string());
    }
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_folder(app: AppHandle, path: String) -> Result<(), String> {
    let file = PathBuf::from(&path);
    let target = if file.is_file() {
        file.parent()
            .map(Path::to_path_buf)
            .unwrap_or(file)
    } else {
        file
    };
    app.opener()
        .open_path(target.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_app_data_folder(app: AppHandle) -> Result<(), String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_logs(app: AppHandle) -> Result<Vec<LogEntry>, String> {
    Ok(app
        .try_state::<LogStore>()
        .map(|store| store.list())
        .unwrap_or_default())
}

fn normalize_ver(value: &str) -> String {
    value.trim().trim_start_matches('v').to_string()
}

fn atomic_replace(dest: &Path, bytes: &[u8]) -> Result<(), AppError> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = dest.with_extension("exe.new");
    let bak = dest.with_extension("exe.bak");
    std::fs::write(&tmp, bytes)?;
    let meta = std::fs::metadata(&tmp)?;
    if meta.len() < 1_000_000 {
        let _ = std::fs::remove_file(&tmp);
        return Err(AppError::Message(
            "The yt-dlp download did not complete successfully.".into(),
        ));
    }
    if dest.exists() {
        std::fs::rename(dest, &bak)?;
    }
    match std::fs::rename(&tmp, dest) {
        Ok(()) => {
            let _ = std::fs::remove_file(&bak);
            Ok(())
        }
        Err(error) => {
            if bak.exists() {
                let _ = std::fs::rename(&bak, dest);
            }
            let _ = std::fs::remove_file(&tmp);
            Err(error.into())
        }
    }
}

#[tauri::command]
pub async fn ffmpeg_get_media_info(app: AppHandle, path: String) -> Result<MediaInfo, String> {
    crate::media::tools::get_media_info(&app, &path)
        .await
        .map_err(err)
}

#[tauri::command]
pub async fn tools_start_job(
    app: AppHandle,
    state: State<'_, AppState>,
    request: ToolRequest,
) -> Result<FFmpegJob, String> {
    state.tools.start(app, request).await.map_err(err)
}

#[tauri::command]
pub async fn tools_cancel_job(state: State<'_, AppState>, job_id: String) -> Result<(), String> {
    state.tools.cancel(&job_id).await;
    Ok(())
}

#[tauri::command]
pub async fn ffmpeg_list_jobs(state: State<'_, AppState>) -> Result<Vec<FFmpegJob>, String> {
    Ok(state.tools.list_jobs().await)
}

#[tauri::command]
pub async fn ffmpeg_clear_jobs(state: State<'_, AppState>) -> Result<Vec<FFmpegJob>, String> {
    Ok(state.tools.clear_finished_jobs().await)
}

#[tauri::command]
pub async fn ffmpeg_remove_job(state: State<'_, AppState>, job_id: String) -> Result<(), String> {
    state.tools.remove_job(&job_id).await;
    Ok(())
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct DialogFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

fn file_path_string(path: FilePath) -> String {
    match path {
        FilePath::Path(path) => path.to_string_lossy().into_owned(),
        FilePath::Url(url) => url.to_string(),
    }
}

#[tauri::command]
pub async fn choose_file(
    app: AppHandle,
    title: String,
    filters: Option<Vec<DialogFilter>>,
) -> Result<Option<String>, String> {
    let (tx, rx) = oneshot::channel();
    let mut dialog = app.dialog().file().set_title(title);
    for filter in filters.unwrap_or_default() {
        let exts: Vec<&str> = filter.extensions.iter().map(String::as_str).collect();
        dialog = dialog.add_filter(filter.name, &exts);
    }
    dialog.pick_file(move |file| {
        let _ = tx.send(file);
    });
    let picked = rx.await.unwrap_or(None).map(file_path_string);
    if let Some(path) = picked.as_ref() {
        allow_preview(&app, path);
    }
    Ok(picked)
}

/// Let the webview preview exactly this user-picked file (asset protocol);
/// the static scope in tauri.conf.json is empty.
fn allow_preview(app: &AppHandle, path: &str) {
    let file = PathBuf::from(path);
    if file.is_file() {
        let _ = app.asset_protocol_scope().allow_file(&file);
    }
}

#[tauri::command]
pub async fn choose_files(
    app: AppHandle,
    title: String,
    filters: Option<Vec<DialogFilter>>,
) -> Result<Vec<String>, String> {
    let (tx, rx) = oneshot::channel();
    let mut dialog = app.dialog().file().set_title(title);
    for filter in filters.unwrap_or_default() {
        let exts: Vec<&str> = filter.extensions.iter().map(String::as_str).collect();
        dialog = dialog.add_filter(filter.name, &exts);
    }
    dialog.pick_files(move |files| {
        let _ = tx.send(files);
    });
    let picked: Vec<String> = rx
        .await
        .unwrap_or(None)
        .unwrap_or_default()
        .into_iter()
        .map(file_path_string)
        .collect();
    for path in &picked {
        allow_preview(&app, path);
    }
    Ok(picked)
}

#[tauri::command]
pub async fn save_file(
    app: AppHandle,
    title: String,
    default_path: Option<String>,
    filters: Option<Vec<DialogFilter>>,
    text_contents: Option<String>,
) -> Result<Option<String>, String> {
    let (tx, rx) = oneshot::channel();
    let mut dialog = app.dialog().file().set_title(title);
    if let Some(default_path) = default_path.filter(|p| !p.trim().is_empty()) {
        let path = PathBuf::from(default_path);
        if let Some(dir) = path.parent().filter(|d| d.is_dir()) {
            dialog = dialog.set_directory(dir);
        }
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            dialog = dialog.set_file_name(name);
        }
    }
    for filter in filters.unwrap_or_default() {
        let exts: Vec<&str> = filter.extensions.iter().map(String::as_str).collect();
        dialog = dialog.add_filter(filter.name, &exts);
    }
    dialog.save_file(move |file| {
        let _ = tx.send(file);
    });
    let picked = rx.await.unwrap_or(None).map(file_path_string);
    if let (Some(path), Some(text)) = (&picked, text_contents) {
        std::fs::write(path, text).map_err(|error| error.to_string())?;
    }
    Ok(picked)
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateInfo {
    pub available: bool,
    pub current: String,
    pub version: Option<String>,
    pub notes: Option<String>,
    pub date: Option<String>,
}

fn updater_configured(app: &AppHandle) -> bool {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|cfg| cfg.get("pubkey"))
        .and_then(|key| key.as_str())
        .map(|key| !key.trim().is_empty() && !key.contains("PLACEHOLDER"))
        .unwrap_or(false)
}

const UPDATE_UNREACHABLE: &str =
    "Could not check for updates right now. Check your connection and try again later.";

#[tauri::command]
pub async fn app_check_update(app: AppHandle) -> Result<AppUpdateInfo, String> {
    use tauri_plugin_updater::UpdaterExt;
    let current = app.package_info().version.to_string();
    if !updater_configured(&app) {
        return Err("Automatic updates are not set up in this build yet.".into());
    }
    let updater = app.updater().map_err(|_| UPDATE_UNREACHABLE.to_string())?;
    match updater.check().await {
        Ok(Some(update)) => Ok(AppUpdateInfo {
            available: true,
            current,
            version: Some(update.version.clone()),
            notes: update.body.clone(),
            date: update.date.map(|d| d.to_string()),
        }),
        Ok(None) => Ok(AppUpdateInfo {
            available: false,
            current,
            version: None,
            notes: None,
            date: None,
        }),
        Err(error) => {
            crate::logging::log(&app, "warn", &format!("update check failed: {error}"));
            Err(UPDATE_UNREACHABLE.into())
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateProgress {
    downloaded: u64,
    total: Option<u64>,
}

#[tauri::command]
pub async fn app_install_update(app: AppHandle) -> Result<(), String> {
    use tauri::Emitter;
    use tauri_plugin_updater::UpdaterExt;
    if !updater_configured(&app) {
        return Err("Automatic updates are not set up in this build yet.".into());
    }
    let updater = app.updater().map_err(|_| UPDATE_UNREACHABLE.to_string())?;
    let update = updater
        .check()
        .await
        .map_err(|_| UPDATE_UNREACHABLE.to_string())?
        .ok_or_else(|| "You already have the latest version.".to_string())?;
    let mut downloaded: u64 = 0;
    let handle = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                downloaded += chunk as u64;
                let _ = handle.emit("app-update://progress", UpdateProgress { downloaded, total });
            },
            || {},
        )
        .await
        .map_err(|error| {
            crate::logging::log(&app, "error", &format!("update install failed: {error}"));
            "The update could not be installed. Download it from youtubedownloader.danielpro.dev instead.".to_string()
        })?;
    app.restart();
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadStats {
    pub files: u64,
    pub bytes: u64,
}

/// Completed downloads that are still on disk, and how much space they use.
#[tauri::command]
pub fn get_download_stats(app: AppHandle) -> Result<DownloadStats, String> {
    let mut seen = std::collections::HashSet::new();
    let mut stats = DownloadStats { files: 0, bytes: 0 };
    for item in history::load_history(&app) {
        if item.status != crate::models::DownloadStatus::Completed {
            continue;
        }
        let Some(path) = item.file_path else { continue };
        if !seen.insert(path.clone()) {
            continue;
        }
        if let Ok(meta) = std::fs::metadata(&path) {
            if meta.is_file() {
                stats.files += 1;
                stats.bytes += meta.len();
            }
        }
    }
    Ok(stats)
}
