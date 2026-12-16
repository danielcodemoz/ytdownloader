import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { DeepLinkResult } from "./deepLink";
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
  ToolRequest,
  DownloadStats,
  AppUpdateInfo,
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
  getWatchPaused: () => invokeCmd<boolean>("get_watch_paused"),
  setWatchPaused: (playlistId: string, paused: boolean) =>
    invokeCmd<void>("set_watch_paused", { playlistId, paused }),
  setWatchGlobalPaused: (paused: boolean) =>
    invokeCmd<void>("set_watch_global_paused", { paused }),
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
  copyText: (text: string) => invokeCmd<void>("copy_text", { text }),
  openFile: (path: string) => invokeCmd<void>("open_file", { path }),
  openFolder: (path: string) => invokeCmd<void>("open_folder", { path }),
  openAppDataFolder: () => invokeCmd<void>("open_app_data_folder"),
  clearYtdlpCache: () => invokeCmd<void>("clear_ytdlp_cache"),
  getLogs: () => invokeCmd<LogEntry[]>("get_logs"),
  ffmpegGetMediaInfo: (path: string) =>
    invokeCmd<MediaInfo>("ffmpeg_get_media_info", { path }),
  toolsStartJob: (request: ToolRequest) =>
    invokeCmd<FFmpegJob>("tools_start_job", { request }),
  toolsCancelJob: (jobId: string) =>
    invokeCmd<void>("tools_cancel_job", { jobId }),
  ffmpegListJobs: () => invokeCmd<FFmpegJob[]>("ffmpeg_list_jobs"),
  ffmpegClearJobs: () => invokeCmd<FFmpegJob[]>("ffmpeg_clear_jobs"),
  ffmpegRemoveJob: (jobId: string) =>
    invokeCmd<void>("ffmpeg_remove_job", { jobId }),
  chooseFile: (options: {
    title: string;
    filters?: { name: string; extensions: string[] }[];
  }) => invokeCmd<string | null>("choose_file", options),
  chooseFiles: (options: {
    title: string;
    filters?: { name: string; extensions: string[] }[];
  }) => invokeCmd<string[]>("choose_files", options),
  saveFile: (options: {
    title: string;
    defaultPath?: string;
    filters?: { name: string; extensions: string[] }[];
    textContents?: string;
  }) => invokeCmd<string | null>("save_file", options),
  getDownloadStats: () => invokeCmd<DownloadStats>("get_download_stats"),
  appCheckUpdate: () => invokeCmd<AppUpdateInfo>("app_check_update"),
  appInstallUpdate: () => invokeCmd<void>("app_install_update"),
  peekDeepLinkResults: () => invokeCmd<DeepLinkResult[]>("peek_deep_link_results"),
  ackDeepLinkResults: (ids: number[]) =>
    invokeCmd<void>("ack_deep_link_results", { ids }),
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

export function onToolJob(handler: (job: FFmpegJob) => void): Promise<UnlistenFn> {
  return listen<FFmpegJob>("tools://job", (event) => handler(event.payload));
}

export function onAppUpdateProgress(
  handler: (downloaded: number, total: number | null) => void,
): Promise<UnlistenFn> {
  return listen<{ downloaded: number; total: number | null }>(
    "app-update://progress",
    (event) => handler(event.payload.downloaded, event.payload.total),
  );
}

export function onHotkeyQueued(handler: () => void): Promise<UnlistenFn> {
  return listen("downloads://queued", () => handler());
}

export function onDeepLink(
  handler: (result: DeepLinkResult) => void,
): Promise<UnlistenFn> {
  return listen<DeepLinkResult>("deeplink://result", (event) => {
    handler(event.payload);
  });
}
