import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AnalyzeResult,
  AudioProbeResult,
  AppSettings,
  BinaryVersions,
  DiagnosticsInfo,
  DownloadProgressEvent,
  DownloadStatusEvent,
  DownloadTask,
  HistoryItem,
  LogEntry,
  StartDownloadsRequest,
  CreateScheduleRequest,
  ScheduledDownload,
  WatchNotice,
  WatchPlaylistRequest,
  WatchedPlaylist,
  YtdlpUpdateInfo,
  FFmpegJob,
  MediaInfo,
} from "../types";

export async function invokeCmd<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  return invoke<T>(command, args);
}

export const api = {
  analyzeUrls: (urls: string[], queries: string[] = []) =>
    invokeCmd<AnalyzeResult>("analyze_urls", { urls, queries }),
  probeAudioLanguages: (urls: string[]) =>
    invokeCmd<AudioProbeResult[]>("probe_audio_languages", { urls }),
  startDownloads: (payload: StartDownloadsRequest) =>
    invokeCmd<DownloadTask[]>("start_downloads", { payload }),
  cancelDownload: (taskId: string) =>
    invokeCmd<void>("cancel_download", { taskId }),
  cancelAll: () => invokeCmd<void>("cancel_all"),
  retryDownload: (taskId: string) =>
    invokeCmd<void>("retry_download", { taskId }),
  retryFailed: () => invokeCmd<void>("retry_failed"),
  pauseDownload: (taskId: string) =>
    invokeCmd<void>("pause_download", { taskId }),
  resumeDownload: (taskId: string) =>
    invokeCmd<void>("resume_download", { taskId }),
  reorderQueue: (ids: string[]) => invokeCmd<void>("reorder_queue", { ids }),
  removeDownload: (taskId: string) =>
    invokeCmd<void>("remove_download", { taskId }),
  clearCompleted: () => invokeCmd<void>("clear_completed"),
  getQueue: () => invokeCmd<DownloadTask[]>("get_queue"),
  chooseDownloadDirectory: () =>
    invokeCmd<string | null>("choose_download_directory"),
  getSettings: () => invokeCmd<AppSettings>("get_settings"),
  saveSettings: (settings: AppSettings) =>
    invokeCmd<AppSettings>("save_settings", { settings }),
  getBinaryVersions: () => invokeCmd<BinaryVersions>("get_binary_versions"),
  checkYtdlpUpdate: () => invokeCmd<YtdlpUpdateInfo>("check_ytdlp_update"),
  updateYtdlp: () => invokeCmd<string>("update_ytdlp"),
  getDiagnostics: () => invokeCmd<DiagnosticsInfo>("get_diagnostics"),
  getHistory: () => invokeCmd<HistoryItem[]>("get_history"),
  clearHistory: () => invokeCmd<void>("clear_history"),
  exportHistoryPdf: () => invokeCmd<string | null>("export_history_pdf"),
  listWatchedPlaylists: () =>
    invokeCmd<WatchedPlaylist[]>("list_watched_playlists"),
  watchPlaylist: (payload: WatchPlaylistRequest) =>
    invokeCmd<WatchedPlaylist>("watch_playlist", { payload }),
  unwatchPlaylist: (playlistId: string) =>
    invokeCmd<void>("unwatch_playlist", { playlistId }),
  setWatchAutoDownload: (playlistId: string, enabled: boolean) =>
    invokeCmd<void>("set_watch_auto_download", { playlistId, enabled }),
  checkWatchedPlaylists: () =>
    invokeCmd<WatchNotice[]>("check_watched_playlists"),
  listSchedules: () => invokeCmd<ScheduledDownload[]>("list_schedules"),
  createSchedule: (payload: CreateScheduleRequest) =>
    invokeCmd<ScheduledDownload>("create_schedule", { payload }),
  cancelSchedule: (scheduleId: string) =>
    invokeCmd<void>("cancel_schedule", { scheduleId }),
  removeSchedule: (scheduleId: string) =>
    invokeCmd<void>("remove_schedule", { scheduleId }),
  exportLinkList: (urls: string[]) =>
    invokeCmd<string | null>("export_link_list", { urls }),
  openFile: (path: string) => invokeCmd<void>("open_file", { path }),
  openFolder: (path: string) => invokeCmd<void>("open_folder", { path }),
  openAppDataFolder: () => invokeCmd<void>("open_app_data_folder"),
  clearYtdlpCache: () => invokeCmd<void>("clear_ytdlp_cache"),
  getLogs: () => invokeCmd<LogEntry[]>("get_logs"),
  ffmpegGetMediaInfo: (path: string) =>
    invokeCmd<MediaInfo>("ffmpeg_get_media_info", { path }),
  ffmpegTrimVideo: (request: {
    inputPath: string;
    outputPath: string;
    startTime: number;
    endTime: number;
    fastCopy: boolean;
  }) => invokeCmd<string>("ffmpeg_trim_video", { request }),
  ffmpegCompressVideo: (request: {
    inputPath: string;
    outputPath: string;
    targetSizeMb: number | null;
    qualityPreset: string | null;
  }) => invokeCmd<string>("ffmpeg_compress_video", { request }),
  ffmpegConvertFormat: (request: {
    inputPath: string;
    outputPath: string;
    format: string;
  }) => invokeCmd<string>("ffmpeg_convert_format", { request }),
  ffmpegCreateGif: (request: {
    inputPath: string;
    outputPath: string;
    fps: number;
    width: number;
    startTime: number;
    duration: number;
  }) => invokeCmd<string>("ffmpeg_create_gif", { request }),
  ffmpegExtractAudio: (request: {
    inputPath: string;
    outputPath: string;
    format: string;
  }) => invokeCmd<string>("ffmpeg_extract_audio", { request }),
  ffmpegResizeVideo: (request: {
    inputPath: string;
    outputPath: string;
    width: number;
    height: number;
  }) => invokeCmd<string>("ffmpeg_resize_video", { request }),
  ffmpegRemoveAudio: (inputPath: string, outputPath: string) =>
    invokeCmd<string>("ffmpeg_remove_audio", { inputPath, outputPath }),
  ffmpegGetJob: (jobId: string) =>
    invokeCmd<FFmpegJob | null>("ffmpeg_get_job", { jobId }),
  ffmpegListJobs: () => invokeCmd<FFmpegJob[]>("ffmpeg_list_jobs"),
  ffmpegRemoveJob: (jobId: string) =>
    invokeCmd<void>("ffmpeg_remove_job", { jobId }),
  chooseFile: (options: { title: string; filters?: { name: string; extensions: string[] }[] }) =>
    invokeCmd<string | null>("choose_file", options),
  saveFile: (options: { title: string; defaultPath?: string; filters?: { name: string; extensions: string[] }[] }) =>
    invokeCmd<string | null>("save_file", options),
};

export function onProgress(
  handler: (event: DownloadProgressEvent) => void,
): Promise<UnlistenFn> {
  return listen<DownloadProgressEvent>("download://progress", (event) => {
    handler(event.payload);
  });
}

export function onStatus(
  handler: (event: DownloadStatusEvent) => void,
): Promise<UnlistenFn> {
  return listen<DownloadStatusEvent>("download://status", (event) => {
    handler(event.payload);
  });
}

export function onClipboardUrls(
  handler: (urls: string[]) => void,
): Promise<UnlistenFn> {
  return listen<string[]>("clipboard://urls", (event) => {
    handler(event.payload);
  });
}

export function onAppNotice(
  handler: (title: string, body: string) => void,
): Promise<UnlistenFn> {
  return listen<{ title: string; body: string }>("app://notice", (event) => {
    handler(event.payload.title, event.payload.body);
  });
}

export function onWatchNotice(
  handler: (notice: WatchNotice) => void,
): Promise<UnlistenFn> {
  return listen<WatchNotice>("watch://new", (event) => {
    handler(event.payload);
  });
}

export function onScheduleUpdated(
  handler: () => void,
): Promise<UnlistenFn> {
  return listen("schedule://updated", () => {
    handler();
  });
}

export function onAnalyzeProgress(
  handler: (current: number, total: number, message: string) => void,
): Promise<UnlistenFn> {
  return listen<{ current: number; total: number; message: string }>(
    "analyze://progress",
    (event) => {
      handler(event.payload.current, event.payload.total, event.payload.message);
    },
  );
}
