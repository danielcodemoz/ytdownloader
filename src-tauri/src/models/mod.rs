use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DownloadStatus {
    Queued,
    Preparing,
    Downloading,
    Merging,
    Completed,
    Failed,
    Cancelled,
    Skipped,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioTrack {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioProbeResult {
    pub id: String,
    pub audio_languages: Vec<AudioTrack>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoItem {
    pub id: String,
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub duration: Option<f64>,
    pub uploader: Option<String>,
    pub webpage_url: String,
    pub playlist_id: Option<String>,
    pub playlist_title: Option<String>,
    pub playlist_index: Option<i64>,
    pub available_qualities: Vec<u32>,
    pub available: bool,
    pub unavailable_reason: Option<String>,
    pub selected: bool,
    #[serde(default)]
    pub audio_languages: Vec<AudioTrack>,
    #[serde(default)]
    pub selected_audio: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistSummary {
    pub id: String,
    pub title: String,
    pub video_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeResult {
    pub videos: Vec<VideoItem>,
    pub playlists: Vec<PlaylistSummary>,
    pub invalid_urls: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadTask {
    pub id: String,
    pub video_id: String,
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub duration: Option<f64>,
    pub uploader: Option<String>,
    pub quality: String,
    pub format: String,
    pub status: DownloadStatus,
    pub progress: f64,
    pub speed: Option<f64>,
    pub eta: Option<u64>,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub output_path: Option<String>,
    #[serde(default)]
    pub output_dir: Option<String>,
    pub error: Option<String>,
    pub technical_details: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    #[serde(default)]
    pub audio_language: Option<String>,
    /// Kept on the task so a restarted queue still files playlist videos
    /// into their own folder. The UI may ignore these fields.
    #[serde(default)]
    pub playlist_id: Option<String>,
    #[serde(default)]
    pub playlist_title: Option<String>,
    #[serde(default)]
    pub playlist_index: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String,
    pub language: String,
    pub download_directory: String,
    pub parallel_downloads: u32,
    pub skip_existing: bool,
    pub create_playlist_folder: bool,
    pub default_format: String,
    pub default_quality: String,
    pub embed_metadata: bool,
    pub embed_thumbnail: bool,
    pub subtitles: String,
    pub subtitle_language: String,
    pub embed_subtitles: bool,
    pub auth_mode: String,
    pub browser: String,
    pub enable_technical_logs: bool,
    pub debug_mode: bool,
    #[serde(default)]
    pub audio_only_format: String,
    #[serde(default)]
    pub write_auto_subtitles: bool,
    #[serde(default)]
    pub embed_chapters: bool,
    #[serde(default)]
    pub sponsorblock_remove: Vec<String>,
    #[serde(default)]
    pub sponsorblock_mark: Vec<String>,
    #[serde(default)]
    pub global_shortcuts_enabled: bool,
    #[serde(default)]
    pub shortcut_download_video: String,
    #[serde(default)]
    pub shortcut_download_audio: String,
    #[serde(default)]
    pub rights_notice_accepted: bool,
    #[serde(default = "default_true")]
    pub card_glow: bool,
    #[serde(default = "default_glow_width")]
    pub card_glow_width: String,
    /// Register ytDownloader to launch at Windows sign-in, minimized to the tray.
    #[serde(default)]
    pub launch_at_startup: bool,
}

fn default_true() -> bool {
    true
}

fn default_glow_width() -> String {
    "thick".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentStatus {
    pub installed: bool,
    pub version: Option<String>,
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BinaryVersions {
    pub app_version: String,
    pub ytdlp: ComponentStatus,
    pub ffmpeg: ComponentStatus,
    pub ffprobe: ComponentStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsInfo {
    pub app_version: String,
    pub ytdlp: ComponentStatus,
    pub ffmpeg: ComponentStatus,
    pub ffprobe: ComponentStatus,
    pub internet: bool,
    pub download_directory: String,
    pub download_directory_valid: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub id: String,
    pub title: String,
    pub url: String,
    pub date: String,
    pub status: DownloadStatus,
    pub file_path: Option<String>,
    #[serde(default)]
    pub thumbnail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchedPlaylist {
    pub id: String,
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub seen_ids: Vec<String>,
    pub auto_download: bool,
    pub format: String,
    pub quality: String,
    pub last_checked: Option<String>,
    #[serde(default)]
    pub output_dir: Option<String>,
    #[serde(default)]
    pub paused: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchNotice {
    pub playlist: WatchedPlaylist,
    pub videos: Vec<VideoItem>,
    pub auto_queued: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchPlaylistRequest {
    pub id: String,
    pub title: String,
    pub url: String,
    pub video_ids: Vec<String>,
    pub auto_download: bool,
    pub format: String,
    pub quality: String,
    /// Folder that receives every new video from this channel or playlist.
    #[serde(default)]
    pub output_dir: Option<String>,
    #[serde(default)]
    pub stay_alert: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressEvent {
    pub task_id: String,
    pub status: DownloadStatus,
    pub progress: f64,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed: Option<f64>,
    pub eta: Option<u64>,
    pub filename: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadStatusEvent {
    pub task_id: String,
    pub status: DownloadStatus,
    pub error: Option<String>,
    pub technical_details: Option<String>,
    pub output_path: Option<String>,
    pub progress: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartDownloadsRequest {
    pub videos: Vec<VideoItem>,
    pub format: String,
    pub quality: String,
    /// When set, singles land here and each playlist gets a subfolder.
    #[serde(default)]
    pub output_directory: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ScheduleStatus {
    Pending,
    Running,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledDownload {
    pub id: String,
    pub starts_at: String,
    pub format: String,
    pub quality: String,
    #[serde(default)]
    pub videos: Vec<VideoItem>,
    /// Links to resolve when the scheduled time arrives.
    #[serde(default)]
    pub urls: Vec<String>,
    #[serde(default)]
    pub output_directory: Option<String>,
    pub status: ScheduleStatus,
    pub created_at: String,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateScheduleRequest {
    pub starts_at: String,
    pub format: String,
    pub quality: String,
    #[serde(default)]
    pub videos: Vec<VideoItem>,
    #[serde(default)]
    pub urls: Vec<String>,
    #[serde(default)]
    pub output_directory: Option<String>,
    /// Turn on tray + Windows startup so the job still runs after a reboot.
    #[serde(default)]
    pub stay_alert: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YtdlpUpdateInfo {
    pub current: Option<String>,
    pub latest: Option<String>,
    pub update_available: bool,
    pub release_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeProgressEvent {
    pub current: usize,
    pub total: usize,
    pub message: String,
}
