export type MediaFormat = "mp4" | "mp3";

export type QualityOption =
  | "best"
  | "2160"
  | "1440"
  | "1080"
  | "720"
  | "480"
  | "360";

export type ThemeOption = "dark" | "light" | "system";
export type LanguageOption = "en" | "pt";

export type AuthMode = "none" | "browser";
export type BrowserChoice =
  | "chrome"
  | "edge"
  | "firefox"
  | "brave"
  | "chromium"
  | "opera"
  | "vivaldi";

export type SubtitleMode = "off" | "auto" | "language" | "all";

export type DownloadStatus =
  | "queued"
  | "preparing"
  | "downloading"
  | "merging"
  | "completed"
  | "failed"
  | "cancelled"
  | "skipped"
  | "paused";

export interface AudioTrack {
  code: string;
  name: string;
}

export interface VideoItem {
  id: string;
  url: string;
  title: string;
  thumbnail: string | null;
  duration: number | null;
  uploader: string | null;
  webpageUrl: string;
  playlistId: string | null;
  playlistTitle: string | null;
  playlistIndex: number | null;
  availableQualities: number[];
  available: boolean;
  unavailableReason: string | null;
  selected: boolean;
  audioLanguages: AudioTrack[];
  selectedAudio: string | null;
}

export interface AudioProbeResult {
  id: string;
  audioLanguages: AudioTrack[];
}

export interface AnalyzeResult {
  videos: VideoItem[];
  playlists: PlaylistSummary[];
  invalidUrls: string[];
  warnings: string[];
}

export interface PlaylistSummary {
  id: string;
  title: string;
  videoCount: number;
}

export interface DownloadTask {
  id: string;
  videoId: string;
  url: string;
  title: string;
  thumbnail: string | null;
  duration: number | null;
  uploader: string | null;
  quality: QualityOption;
  format: MediaFormat;
  status: DownloadStatus;
  progress: number;
  speed: number | null;
  eta: number | null;
  downloadedBytes: number;
  totalBytes: number | null;
  outputPath: string | null;
  error: string | null;
  technicalDetails: string | null;
  startedAt: string | null;
  completedAt: string | null;
}

export type GlowWidth = "thin" | "medium" | "thick";

export interface AppSettings {
  theme: ThemeOption;
  language: LanguageOption;
  downloadDirectory: string;
  parallelDownloads: number;
  skipExisting: boolean;
  createPlaylistFolder: boolean;
  defaultFormat: MediaFormat;
  defaultQuality: QualityOption;
  embedMetadata: boolean;
  embedThumbnail: boolean;
  subtitles: SubtitleMode;
  subtitleLanguage: string;
  embedSubtitles: boolean;
  authMode: AuthMode;
  browser: BrowserChoice;
  enableTechnicalLogs: boolean;
  debugMode: boolean;
  audioOnlyFormat: string;
  writeAutoSubtitles: boolean;
  embedChapters: boolean;
  sponsorblockRemove: string[];
  sponsorblockMark: string[];
  globalShortcutsEnabled: boolean;
  shortcutDownloadVideo: string;
  shortcutDownloadAudio: string;
  rightsNoticeAccepted: boolean;
  cardGlow: boolean;
  cardGlowWidth: GlowWidth;
  launchAtStartup: boolean;
}

export interface BinaryVersions {
  appVersion: string;
  ytdlp: ComponentStatus;
  ffmpeg: ComponentStatus;
  ffprobe: ComponentStatus;
}

export interface ComponentStatus {
  installed: boolean;
  version: string | null;
  path: string | null;
}

export interface DiagnosticsInfo {
  appVersion: string;
  ytdlp: ComponentStatus;
  ffmpeg: ComponentStatus;
  ffprobe: ComponentStatus;
  internet: boolean;
  downloadDirectory: string;
  downloadDirectoryValid: boolean;
}

export interface HistoryItem {
  id: string;
  title: string;
  url: string;
  date: string;
  status: DownloadStatus;
  filePath: string | null;
  thumbnail?: string | null;
}

export interface WatchedPlaylist {
  id: string;
  title: string;
  url: string;
  seenIds: string[];
  autoDownload: boolean;
  format: MediaFormat;
  quality: QualityOption;
  lastChecked: string | null;
  outputDir: string | null;
  paused: boolean;
}

export interface WatchNotice {
  playlist: WatchedPlaylist;
  videos: VideoItem[];
  autoQueued: boolean;
}

export interface WatchPlaylistRequest {
  id: string;
  title: string;
  url: string;
  videoIds: string[];
  autoDownload: boolean;
  format: MediaFormat;
  quality: QualityOption;
  outputDir?: string | null;
  stayAlert?: boolean;
}

export interface DownloadProgressEvent {
  taskId: string;
  status: DownloadStatus;
  progress: number;
  downloadedBytes: number;
  totalBytes: number | null;
  speed: number | null;
  eta: number | null;
  filename: string | null;
}

export interface DownloadStatusEvent {
  taskId: string;
  status: DownloadStatus;
  error: string | null;
  technicalDetails: string | null;
  outputPath: string | null;
  progress: number;
}

export interface AnalyzeProgressEvent {
  current: number;
  total: number;
  message: string;
}

export interface StartDownloadsRequest {
  videos: VideoItem[];
  format: MediaFormat;
  quality: QualityOption;
  outputDirectory?: string | null;
}

export type ScheduleStatus = "pending" | "running" | "completed" | "cancelled" | "failed";

export interface ScheduledDownload {
  id: string;
  startsAt: string;
  format: MediaFormat;
  quality: QualityOption;
  videos: VideoItem[];
  urls?: string[];
  outputDirectory?: string | null;
  status: ScheduleStatus;
  createdAt: string;
  error?: string | null;
}

export interface CreateScheduleRequest {
  startsAt: string;
  format: MediaFormat;
  quality: QualityOption;
  videos: VideoItem[];
  urls?: string[];
  outputDirectory?: string | null;
  stayAlert?: boolean;
}

export interface LogEntry {
  timestamp: string;
  level: "info" | "warning" | "error" | "debug";
  message: string;
}

export interface YtdlpUpdateInfo {
  current: string | null;
  latest: string | null;
  updateAvailable: boolean;
  releaseUrl: string | null;
}

export type ToolId =
  | "trim"
  | "compress"
  | "convertVideo"
  | "gif"
  | "extractAudio"
  | "convertAudio"
  | "resize"
  | "removeAudio";

export interface FFmpegJob {
  id: string;
  tool: ToolId;
  status: "queued" | "running" | "completed" | "failed" | "cancelled";
  progress: number;
  inputPath: string;
  outputPath: string | null;
  error: string | null;
  startedAt: string;
}

export interface ToolOptions {
  start?: number | null;
  end?: number | null;
  duration?: number | null;
  fastCopy?: boolean;
  targetSizeMb?: number | null;
  quality?: string | null;
  fps?: number | null;
  width?: number | null;
  height?: number | null;
}

export interface ToolRequest {
  tool: ToolId;
  inputPath: string;
  /** Empty: save next to the input with a new name. */
  outputPath: string;
  format: string;
  options: ToolOptions;
}

export interface MediaInfo {
  duration: number | null;
  width: number | null;
  height: number | null;
  codec: string | null;
  audioCodec: string | null;
  fps: string | null;
  sampleRate: string | null;
  channels: number | null;
  bitrate: string | null;
  format: string | null;
  size: number | null;
  hasVideo: boolean;
  hasAudio: boolean;
}

export interface DownloadStats {
  files: number;
  bytes: number;
}

export interface AppUpdateInfo {
  available: boolean;
  current: string;
  version: string | null;
  notes: string | null;
  date: string | null;
}
