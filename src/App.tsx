import { version as buildVersion } from "../package.json";
import { useCallback, useEffect, useRef, useState } from "react";
import type {
  AnalyzeResult,
  AppSettings,
  BinaryVersions,
  DiagnosticsInfo,
  DownloadStats,
  DownloadTask,
  HistoryItem,
  MediaFormat,
  QualityOption,
  ScheduledDownload,
  VideoItem,
  WatchNotice,
  WatchedPlaylist,
} from "./types";
import { translate, type MessageKey } from "./i18n";
import {
  api,
  onAppNotice,
  onAppUpdateProgress,
  onClipboardUrls,
  onDeepLink,
  onHotkeyQueued,
  onProgress,
  onScheduleUpdated,
  onStatus,
  onWatchNotice,
} from "./lib/tauri";
import { deepLinkMessageKey, type DeepLinkResult } from "./lib/deepLink";
import { detectSite, isSupportedUrl } from "./lib/sites";
import {
  buildWatchVideosUrl,
  extractVideoId,
  mergeClipboardUrls,
  parseInput,
  watchableUrl,
  thumbnailFromId,
  tryParseUrl,
} from "./lib/validation";
import { Sidebar } from "./components/layout/Sidebar";
import { HomeView } from "./components/home/HomeView";
import { EmptyState } from "./components/download/EmptyState";
import { SelectionModal } from "./components/download/SelectionModal";
import { QueueList } from "./components/queue/QueueList";
import { SettingsModal } from "./components/settings/SettingsModal";
import { DiagnosticsView } from "./components/diagnostics/DiagnosticsView";
import { AboutView, type UpdateState } from "./components/diagnostics/AboutView";
import { RightsNotice } from "./components/common/RightsNotice";
import { HistoryView } from "./components/history/HistoryView";
import { WatchView } from "./components/watch/WatchView";
import { WatchNoticeModal } from "./components/watch/WatchNoticeModal";
import { ScheduleView } from "./components/schedule/ScheduleView";
import { ToolsView } from "./components/tools/ToolsView";
import { Modal } from "./components/common/Modal";
import { shouldAutoUpdateYtdlp } from "./lib/ytdlp-recovery";

function videoFromHistory(item: HistoryItem): VideoItem {
  const parsed = tryParseUrl(item.url);
  const youtube = detectSite(item.url) === "youtube";
  const id = (youtube && parsed && extractVideoId(parsed)) || item.id;
  return {
    id,
    url: item.url,
    title: item.title,
    thumbnail: item.thumbnail || (youtube && id ? thumbnailFromId(id) : null),
    duration: null,
    uploader: null,
    webpageUrl: item.url,
    playlistId: null,
    playlistTitle: null,
    playlistIndex: null,
    availableQualities: [],
    available: true,
    unavailableReason: null,
    selected: true,
    audioLanguages: [],
    selectedAudio: null,
  };
}

function resolvedTheme(theme: AppSettings["theme"]): "dark" | "light" {
  if (theme === "system") {
    return window.matchMedia?.("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }
  return theme === "light" ? "light" : "dark";
}

function applyTheme(theme: AppSettings["theme"]) {
  const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  const resolved = theme === "system" ? (prefersDark ? "dark" : "light") : theme;
  document.documentElement.dataset.theme = resolved;
}

export default function App() {
  const [currentView, setCurrentView] = useState("home");
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [draftSettings, setDraftSettings] = useState<AppSettings | null>(null);
  const [input, setInput] = useState("");
  const [homeFocusNonce, setHomeFocusNonce] = useState(0);
  const [analyzing, setAnalyzing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [videos, setVideos] = useState<VideoItem[]>([]);
  const [selectionOpen, setSelectionOpen] = useState(false);
  const [format, setFormat] = useState<MediaFormat>("mp4");
  const [quality, setQuality] = useState<QualityOption>("1080");
  const [tasks, setTasks] = useState<DownloadTask[]>([]);
  const [diagnosticsOpen, setDiagnosticsOpen] = useState(false);
  const [diagnostics, setDiagnostics] = useState<DiagnosticsInfo | null>(null);
  const [versions, setVersions] = useState<BinaryVersions | null>(null);
  const [settingsStatus, setSettingsStatus] = useState<string | null>(null);
  const [missingBinaries, setMissingBinaries] = useState(false);
  const [historyItems, setHistoryItems] = useState<HistoryItem[]>([]);
  const [historyStatus, setHistoryStatus] = useState<string | null>(null);
  const [watched, setWatched] = useState<WatchedPlaylist[]>([]);
  const [watchChecking, setWatchChecking] = useState(false);
  const [watchAdding, setWatchAdding] = useState(false);
  const [watchError, setWatchError] = useState<string | null>(null);
  const [watchNotice, setWatchNotice] = useState<WatchNotice | null>(null);
  const [watchesPaused, setWatchesPaused] = useState(false);
  const [watchToRemove, setWatchToRemove] = useState<string | null>(null);
  const [watchRemoving, setWatchRemoving] = useState(false);
  const [ytdlpUpdatedOpen, setYtdlpUpdatedOpen] = useState(false);
  const [ytdlpUpdatedVersion, setYtdlpUpdatedVersion] = useState<string | null>(
    null,
  );
  const [playlistLinkHint, setPlaylistLinkHint] = useState<string | null>(null);
  const [schedules, setSchedules] = useState<ScheduledDownload[]>([]);
  const [scheduleStatus, setScheduleStatus] = useState<string | null>(null);
  const [scheduleError, setScheduleError] = useState<string | null>(null);
  const [exportHint, setExportHint] = useState<string | null>(null);
  const [appNotice, setAppNotice] = useState<{ title: string; body: string } | null>(
    null,
  );
  const [stats, setStats] = useState<DownloadStats | null>(null);
  const [rightsPromptOpen, setRightsPromptOpen] = useState(false);
  const [update, setUpdate] = useState<UpdateState>({
    checking: false,
    installing: false,
    info: null,
    message: null,
    percent: null,
  });
  const [updateBannerDismissed, setUpdateBannerDismissed] = useState(false);
  const recovery = useRef({
    inFlight: false,
    lastAttempt: 0,
    updatedThisSession: false,
  });

  const seenDeepLinks = useRef(new Set<number>());
  const queuedDeepLinks = useRef<DeepLinkResult[]>([]);
  const settingsReady = useRef(false);
  const t = useCallback(
    (key: MessageKey, vars?: Record<string, string | number>) =>
      translate(settings?.language ?? "en", key, vars),
    [settings?.language],
  );

  const recoverYtdlpIfNeeded = useCallback(async (reason: string) => {
    if (!shouldAutoUpdateYtdlp(reason)) return;
    const state = recovery.current;
    if (state.inFlight || state.updatedThisSession) return;
    if (Date.now() - state.lastAttempt < 15 * 60 * 1000) return;
    state.inFlight = true;
    state.lastAttempt = Date.now();
    try {
      const info = await api.checkYtdlpUpdate();
      if (!info.updateAvailable) return;
      const version = await api.updateYtdlp();
      state.updatedThisSession = true;
      const bins = await api.getBinaryVersions();
      setVersions(bins);
      setMissingBinaries(
        !bins.ytdlp.installed || !bins.ffmpeg.installed || !bins.ffprobe.installed,
      );
      setYtdlpUpdatedVersion(version);
      setYtdlpUpdatedOpen(true);
      await api.retryFailed();
      setTasks((current) =>
        current.map((task) =>
          task.status === "failed"
            ? { ...task, status: "queued", error: null, progress: 0 }
            : task,
        ),
      );
    } catch {
      // Settings still expose a manual update if recovery fails.
    } finally {
      state.inFlight = false;
    }
  }, []);
  const recoverYtdlpRef = useRef(recoverYtdlpIfNeeded);
  recoverYtdlpRef.current = recoverYtdlpIfNeeded;
  const languageRef = useRef(settings?.language ?? "en");
  languageRef.current = settings?.language ?? "en";

  const applyDeepLink = useCallback((result: DeepLinkResult) => {
    if (seenDeepLinks.current.has(result.id)) return;
    if (!settingsReady.current) {
      queuedDeepLinks.current.push(result);
      return;
    }
    seenDeepLinks.current.add(result.id);
    setCurrentView("home");
    setHomeFocusNonce((nonce) => nonce + 1);
    const page = result.url?.trim();
    if (result.accepted && page && isSupportedUrl(page)) {
      setInput((current) => mergeClipboardUrls(current, [page]));
      setError(null);
      setAppNotice({
        title: translate(languageRef.current, "deepLinkTitle"),
        body: translate(languageRef.current, "deepLinkAdded"),
      });
      return;
    }
    setError(translate(languageRef.current, deepLinkMessageKey(result.reason)));
  }, []);

  useEffect(() => {
    languageRef.current = settings?.language ?? "en";
    if (!settings) return;
    settingsReady.current = true;
    const queued = queuedDeepLinks.current.splice(0);
    queued.forEach((result) => applyDeepLink(result));
  }, [settings, applyDeepLink]);

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const loaded = await api.getSettings();
        if (cancelled) return;
        setSettings(loaded);
        setDraftSettings(loaded);
        setFormat(loaded.defaultFormat);
        setQuality(loaded.defaultQuality);
        applyTheme(loaded.theme);
        document.documentElement.lang = loaded.language;
        const [queue, bins, watches, planned, paused] = await Promise.all([
          api.getQueue(),
          api.getBinaryVersions(),
          api.listWatchedPlaylists().catch(() => []),
          api.listSchedules().catch(() => []),
          api.getWatchPaused(),
        ]);
        if (cancelled) return;
        setTasks(queue);
        setWatched(watches);
        setWatchesPaused(paused);
        setSchedules(planned);
        void api.getDownloadStats().then(setStats).catch(() => undefined);
        // Silent check: never blocks or errors on startup.
        void api
          .appCheckUpdate()
          .then((info) => {
            if (!cancelled && info.available) {
              setUpdate((current) => ({ ...current, info }));
            }
          })
          .catch(() => undefined);
        let resolved = bins;
        if (!bins.ytdlp.installed) {
          try {
            await api.updateYtdlp();
            resolved = await api.getBinaryVersions();
          } catch {
            // Diagnostics will still show the missing component.
          }
        }
        setVersions(resolved);
        setMissingBinaries(
          !resolved.ytdlp.installed || !resolved.ffmpeg.installed || !resolved.ffprobe.installed,
        );
      } catch (err) {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : String(err));
        }
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (settings) applyTheme(settings.theme);
  }, [settings?.theme]);

  useEffect(() => {
    if (!appNotice) return;
    const timer = window.setTimeout(() => setAppNotice(null), 4000);
    return () => window.clearTimeout(timer);
  }, [appNotice]);

  useEffect(() => {
    let disposed = false;
    const unsubs: Array<() => void> = [];
    const setup = async () => {
      const progressUnsub = await onProgress((event) => {
        setTasks((current) =>
          current.map((task) =>
            task.id === event.taskId
              ? {
                  ...task,
                  status: event.status,
                  progress: event.progress,
                  downloadedBytes: event.downloadedBytes,
                  totalBytes: event.totalBytes,
                  speed: event.speed,
                  eta: event.eta,
                }
              : task,
          ),
        );
      });
      if (disposed) {
        progressUnsub();
        return;
      }
      unsubs.push(progressUnsub);
      const statusUnsub = await onStatus((event) => {
        setTasks((current) =>
          current.map((task) =>
            task.id === event.taskId
              ? {
                  ...task,
                  status: event.status,
                  error: event.error,
                  technicalDetails: event.technicalDetails,
                  outputPath: event.outputPath ?? task.outputPath,
                  progress: event.progress,
                }
              : task,
          ),
        );
        if (event.status === "completed") {
          void api.getDownloadStats().then(setStats).catch(() => undefined);
        }
        if (event.status === "failed") {
          void recoverYtdlpRef.current(
            `${event.error ?? ""} ${event.technicalDetails ?? ""}`,
          );
        }
      });
      if (disposed) {
        statusUnsub();
        return;
      }
      unsubs.push(statusUnsub);
      const watchUnsub = await onWatchNotice((notice) => {
        setWatchNotice(notice);
        void api.getQueue().then(setTasks);
        void api.listWatchedPlaylists().then(setWatched);
      });
      if (disposed) {
        watchUnsub();
        return;
      }
      unsubs.push(watchUnsub);
      const clipboardUnsub = await onClipboardUrls((urls) => {
        setInput((current) => mergeClipboardUrls(current, urls));
      });
      if (disposed) {
        clipboardUnsub();
        return;
      }
      unsubs.push(clipboardUnsub);
      const scheduleUnsub = await onScheduleUpdated(() => {
        void api.listSchedules().then(setSchedules);
        void api.getQueue().then(setTasks);
      });
      if (disposed) {
        scheduleUnsub();
        return;
      }
      unsubs.push(scheduleUnsub);
      const noticeUnsub = await onAppNotice((title, body) => {
        setAppNotice({ title, body });
      });
      if (disposed) {
        noticeUnsub();
        return;
      }
      unsubs.push(noticeUnsub);
      const hotkeyUnsub = await onHotkeyQueued(() => {
        void api.getQueue().then(setTasks);
      });
      if (disposed) {
        hotkeyUnsub();
        return;
      }
      unsubs.push(hotkeyUnsub);
      const updateUnsub = await onAppUpdateProgress((downloaded, total) => {
        setUpdate((current) => ({
          ...current,
          percent: total ? Math.min(100, Math.round((downloaded / total) * 100)) : null,
        }));
      });
      if (disposed) {
        updateUnsub();
        return;
      }
      unsubs.push(updateUnsub);
      const pendingAcks = new Set<number>();
      let ackTimer = 0;
      const scheduleAck = (id: number) => {
        pendingAcks.add(id);
        window.clearTimeout(ackTimer);
        ackTimer = window.setTimeout(() => {
          const ids = [...pendingAcks];
          pendingAcks.clear();
          if (ids.length) void api.ackDeepLinkResults(ids).catch(() => undefined);
        }, 50);
      };
      const deepLinkUnsub = await onDeepLink((result) => {
        applyDeepLink(result);
        scheduleAck(result.id);
      });
      if (disposed) {
        deepLinkUnsub();
        window.clearTimeout(ackTimer);
        return;
      }
      unsubs.push(deepLinkUnsub);
      const pending = await api.peekDeepLinkResults().catch(() => []);
      if (!disposed) {
        pending.forEach((result) => {
          applyDeepLink(result);
          scheduleAck(result.id);
        });
      }
      unsubs.push(() => window.clearTimeout(ackTimer));
    };
    void setup();
    return () => {
      disposed = true;
      unsubs.forEach((fn) => fn());
    };
  }, [applyDeepLink]);

  async function analyze(rightsOk = false) {
    setError(null);
    const parsed = parseInput(input);
    if (!input.trim()) {
      setError(t("emptyInput"));
      return;
    }
    if (parsed.urls.length === 0 && parsed.queries.length === 0) {
      setError(parsed.invalid.length ? t("invalidUrl") : t("emptyInput"));
      return;
    }
    const needsRights = parsed.urls.some((url) => detectSite(url) !== "youtube");
    if (needsRights && !rightsOk && !settings?.rightsNoticeAccepted) {
      setRightsPromptOpen(true);
      return;
    }
    setAnalyzing(true);
    try {
      const result: AnalyzeResult = await api.analyzeUrls(
        parsed.urls,
        parsed.queries,
      );
      const next = result.videos.map((video) => ({
        ...video,
        selected: video.available,
        audioLanguages: video.audioLanguages ?? [],
        selectedAudio: video.selectedAudio ?? null,
      }));
      if (next.length === 0) {
        setError(result.invalidUrls.length ? t("invalidUrl") : t("noVideosFound"));
        return;
      }
      setVideos(next);
      setSelectionOpen(true);
      setCurrentView("downloads");
      setPlaylistLinkHint(null);
      setScheduleError(null);
      setExportHint(null);
      void probeAudioTracks(next);
      if (result.invalidUrls.length) {
        setError(t("invalidUrl"));
      }
    } catch (err) {
      const message =
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : t("analyzeFailed");
      setError(message);
      void recoverYtdlpIfNeeded(message);
    } finally {
      setAnalyzing(false);
    }
  }

  async function probeAudioTracks(items: VideoItem[]) {
    const urls = items.filter((video) => video.available).map((video) => video.url);
    if (!urls.length) return;
    try {
      const results = await api.probeAudioLanguages(urls);
      const map = new Map(results.map((item) => [item.id, item.audioLanguages]));
      setVideos((current) =>
        current.map((video) => {
          const languages = map.get(video.id);
          return languages ? { ...video, audioLanguages: languages } : video;
        }),
      );
    } catch {
      // Keep the fast selection list even if language probing fails.
    }
  }

  async function copyPlaylistLink(ids: string[]) {
    const link = buildWatchVideosUrl(ids);
    if (!link) {
      setPlaylistLinkHint(t("playlistLinkNeedTwo"));
      return;
    }
    try {
      await navigator.clipboard.writeText(link);
    } catch {
      // The generated URL is still placed in the input box.
    }
    setInput(link);
    setPlaylistLinkHint(t("playlistLinkCopied"));
    setError(null);
  }

  async function startDownload() {
    const chosen = videos.filter((video) => video.selected && video.available);
    if (!chosen.length) return;
    const queued = await api.startDownloads({
      videos: chosen,
      format,
      quality,
    });
    setSelectionOpen(false);
    setVideos([]);
    try {
      setTasks(await api.getQueue());
    } catch {
      setTasks((current) => {
        const incoming = new Map(queued.map((task) => [task.id, task]));
        const others = current.filter((task) => !incoming.has(task.id));
        return [...others, ...queued];
      });
    }
  }

  function selectedVideos() {
    return videos.filter((video) => video.selected && video.available);
  }

  async function scheduleDownload(localValue: string) {
    const chosen = selectedVideos();
    if (!chosen.length) return;
    const starts = new Date(localValue);
    if (Number.isNaN(starts.getTime()) || starts.getTime() <= Date.now()) {
      setScheduleError(t("scheduleNeedTime"));
      return;
    }
    try {
      await api.createSchedule({
        videos: chosen,
        format,
        quality,
        startsAt: starts.toISOString(),
      });
      setScheduleError(null);
      setSelectionOpen(false);
      setVideos([]);
      setSchedules(await api.listSchedules());
      setScheduleStatus(t("scheduleSaved"));
      setCurrentView("schedule");
      const saved = await api.getSettings();
      setSettings(saved);
      setDraftSettings(saved);
    } catch (err) {
      setScheduleError(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : t("scheduleNeedTime"),
      );
    }
  }

  async function scheduleFromLinks(
    raw: string,
    localValue: string,
    folder: string | null,
    stayAlert: boolean,
  ): Promise<boolean> {
    const parsed = parseInput(raw);
    if (!parsed.urls.length) {
      setScheduleError(t("scheduleNeedLinks"));
      return false;
    }
    const starts = new Date(localValue);
    if (Number.isNaN(starts.getTime()) || starts.getTime() <= Date.now()) {
      setScheduleError(t("scheduleNeedTime"));
      return false;
    }
    try {
      await api.createSchedule({
        videos: [],
        urls: parsed.urls.map((url) => watchableUrl(url) || url),
        format,
        quality,
        startsAt: starts.toISOString(),
        outputDirectory: folder,
        stayAlert,
      });
      setScheduleError(null);
      setSchedules(await api.listSchedules());
      setScheduleStatus(t("scheduleSaved"));
      if (stayAlert) {
        const saved = await api.getSettings();
        setSettings(saved);
        setDraftSettings(saved);
      }
      return true;
    } catch (err) {
      setScheduleError(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : t("scheduleNeedLinks"),
      );
      return false;
    }
  }

  async function exportSelectedLinks(items = selectedVideos()) {
    const urls = items
      .map((video) => video.webpageUrl || video.url)
      .filter(Boolean);
    if (!urls.length) return;
    try {
      const path = await api.exportLinkList(urls);
      if (path) {
        setExportHint(t("linksExported"));
        setScheduleStatus(t("linksExported"));
      }
    } catch (err) {
      setExportHint(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : t("analyzeFailed"),
      );
    }
  }

  async function persistSettings(next: AppSettings, keepFormat = false) {
    try {
      const saved = await api.saveSettings(next);
      setSettings(saved);
      setDraftSettings(saved);
      applyTheme(saved.theme);
      document.documentElement.lang = saved.language;
      if (!keepFormat) {
        setFormat(saved.defaultFormat);
        setQuality(saved.defaultQuality);
      }
      setSettingsStatus(t("settingsSaved"));
    } catch (err) {
      // Settings are stored even when a shortcut could not be registered.
      setSettingsStatus(
        typeof err === "string" ? err : err instanceof Error ? err.message : t("analyzeFailed"),
      );
    }
  }

  async function checkAppUpdate() {
    setUpdate((current) => ({ ...current, checking: true, message: null }));
    try {
      const info = await api.appCheckUpdate();
      setUpdate((current) => ({
        ...current,
        checking: false,
        info,
        message: info.available
          ? t("updateAvailableApp", { version: info.version ?? "" })
          : t("appUpToDate", { version: info.current }),
      }));
    } catch (err) {
      setUpdate((current) => ({
        ...current,
        checking: false,
        message: `${t("updateCheckFailed")}: ${typeof err === "string" ? err : err instanceof Error ? err.message : ""}`,
      }));
    }
  }

  async function installAppUpdate() {
    setUpdate((current) => ({ ...current, installing: true, percent: 0, message: null }));
    try {
      await api.appInstallUpdate();
    } catch (err) {
      setUpdate((current) => ({
        ...current,
        installing: false,
        message: typeof err === "string" ? err : err instanceof Error ? err.message : t("updateCheckFailed"),
      }));
    }
  }

  async function loadDiagnostics() {
    setDiagnostics(await api.getDiagnostics());
    setVersions(await api.getBinaryVersions());
  }

  if (!settings || !draftSettings) {
    return (
      <div className="flex h-full items-center justify-center bg-bg text-muted">
        ytDownloader
      </div>
    );
  }

  const handleNavigate = (view: string) => {
    setCurrentView(view);
    if (view === "home") {
      void api.getDownloadStats().then(setStats).catch(() => undefined);
    } else if (view === "history") {
      setHistoryStatus(null);
      void api.getHistory().then(setHistoryItems);
    } else if (view === "schedule") {
      setScheduleStatus(null);
      void api.listSchedules().then(setSchedules);
    } else if (view === "watch") {
      setWatchError(null);
      void api.listWatchedPlaylists().then(setWatched);
      void api.getWatchPaused().then(setWatchesPaused).catch((err) => setWatchError(String(err)));
    } else if (view === "settings") {
      setDraftSettings(settings);
      setSettingsStatus(null);
    }
  };

  const renderView = () => {
    switch (currentView) {
      case "home":
        return (
          <HomeView
            input={input}
            onChange={setInput}
            onSubmit={() => void analyze()}
            analyzing={analyzing}
            error={error}
            stats={stats}
            audioOnly={format === "mp3"}
            onAudioOnlyChange={(audio) => {
              setFormat(audio ? "mp3" : "mp4");
              if (!audio && quality === "best" && settings.defaultQuality !== "best") {
                setQuality(settings.defaultQuality);
              }
            }}
            settings={settings}
            onOptionsChange={(partial) => void persistSettings({ ...settings, ...partial }, true)}
            focusNonce={homeFocusNonce}
            t={t}
          />
        );
      case "downloads":
        return (
          <div className="flex min-h-0 flex-1 flex-col overflow-hidden">
            <div className="border-b border-border bg-surface px-6 py-4">
              <h2 className="text-xl font-semibold text-text">{t("downloads")}</h2>
            </div>
            {missingBinaries ? (
              <div className="mx-6 mt-4 flex items-center justify-between rounded-lg border border-border bg-surface px-4 py-3 text-sm">
                <span>{t("missingComponent")}</span>
                <button
                  type="button"
                  className="text-accent underline"
                  onClick={() => {
                    setDiagnosticsOpen(true);
                    void loadDiagnostics();
                  }}
                >
                  {t("openDiagnostics")}
                </button>
              </div>
            ) : null}
            {tasks.length === 0 ? (
              <EmptyState analyzing={analyzing} t={t} />
            ) : (
              <QueueList
          tasks={tasks}
                t={t}
                onCancel={(id) => void api.cancelDownload(id)}
                onRetry={(id) => {
                  void api.retryDownload(id);
                  setTasks((current) =>
                    current.map((task) =>
                      task.id === id
                        ? { ...task, status: "queued", error: null, progress: 0 }
                        : task,
                    ),
                  );
                }}
                onRemove={(id) => {
                  void api.removeDownload(id);
                  setTasks((current) => current.filter((task) => task.id !== id));
                }}
                onRetryFailed={() => {
                  void api.retryFailed();
                  setTasks((current) =>
                    current.map((task) =>
                      task.status === "failed"
                        ? { ...task, status: "queued", error: null, progress: 0 }
                        : task,
                    ),
                  );
                }}
                onCancelAll={() => void api.cancelAll()}
                onClearCompleted={() => {
                  void api.clearCompleted();
                  setTasks((current) =>
                    current.filter(
                      (task) => task.status !== "completed" && task.status !== "skipped",
                    ),
                  );
                }}
                onOpenFile={(path) => void api.openFile(path)}
                onOpenFolder={(path) => void api.openFolder(path)}
                onPause={(id) => {
                  void api.pauseDownload(id);
                  setTasks((current) =>
                    current.map((task) =>
                      task.id === id &&
                      (task.status === "queued" ||
                        task.status === "preparing" ||
                        task.status === "downloading" ||
                        task.status === "merging")
                        ? { ...task, status: "paused" }
                        : task,
                    ),
                  );
                }}
                onResume={(id) => {
                  void api.resumeDownload(id);
                  setTasks((current) =>
                    current.map((task) =>
                      task.id === id
                        ? { ...task, status: "queued", error: null }
                        : task,
                    ),
                  );
                }}
                onReorder={(ids) => {
                  void api.reorderQueue(ids);
                  setTasks((current) => {
                    const map = new Map(current.map((task) => [task.id, task]));
                    return ids
                      .map((id) => map.get(id))
                      .filter((task): task is DownloadTask => Boolean(task));
                  });
                }}
              />
            )}
          </div>
        );
      case "history":
        return (
          <HistoryView
            items={historyItems}
            status={historyStatus}
            onClose={() => setCurrentView("home")}
            onClear={() => {
              void api.clearHistory();
              setHistoryItems([]);
            }}
            onExport={async () => {
              const path = await api.exportHistoryPdf();
              if (path) setHistoryStatus(t("pdfExported"));
            }}
            onRedownload={async (item) => {
              const queued = await api.startDownloads({
                videos: [videoFromHistory(item)],
                format,
                quality,
              });
              setTasks((current) => [...current, ...queued]);
              setCurrentView("downloads");
            }}
            onOpenFile={(path) => void api.openFile(path)}
            t={t}
          />
        );
      case "schedule":
        return (
          <ScheduleView
            items={schedules}
            status={scheduleStatus}
            error={scheduleError}
            defaultFolder={settings.downloadDirectory}
            onClose={() => setCurrentView("home")}
            onCreate={(links, when, folder, stayAlert) =>
              scheduleFromLinks(links, when, folder, stayAlert)
            }
            onBrowseFolder={() => api.chooseDownloadDirectory()}
            onCancel={(id) => {
              void api.cancelSchedule(id);
              setSchedules((current) =>
                current.map((item) =>
                  item.id === id ? { ...item, status: "cancelled" } : item,
                ),
              );
            }}
            onRemove={(id) => {
              void api.removeSchedule(id);
              setSchedules((current) => current.filter((item) => item.id !== id));
            }}
            onExport={(item) => {
              if (item.videos.length) {
                void exportSelectedLinks(item.videos);
                return;
              }
              const urls = item.urls ?? [];
              if (!urls.length) return;
              void api.exportLinkList(urls).then((path) => {
                if (path) setScheduleStatus(t("linksExported"));
              });
            }}
            t={t}
          />
        );
      case "watch":
        return (
          <WatchView
            items={watched}
            globalPaused={watchesPaused}
            checking={watchChecking}
            adding={watchAdding}
            error={watchError}
            defaultFolder={settings.downloadDirectory}
            onBrowseFolder={() => api.chooseDownloadDirectory()}
            onClose={() => setCurrentView("home")}
            onAdd={async (url, autoDownload, folder, stayAlert) => {
              setWatchError(null);
              const playlistUrl = watchableUrl(url);
              if (!playlistUrl) {
                setWatchError(t("notAPlaylist"));
                return;
              }
              setWatchAdding(true);
              try {
                const result = await api.analyzeUrls([playlistUrl], []);
                const playlist = result.playlists[0];
                const playlistId =
                  playlist?.id ||
                  result.videos.find((video) => video.playlistId)?.playlistId;
                if (!playlistId) {
                  setWatchError(t("notAPlaylist"));
                  return;
                }
                const saved = await api.watchPlaylist({
                  id: playlistId,
                  title: playlist?.title || result.videos[0]?.playlistTitle || "Playlist",
                  url: playlistUrl,
                  videoIds: result.videos.map((video) => video.id),
                  autoDownload,
                  format,
                  quality,
                  outputDir: folder || null,
                  stayAlert,
                });
                setWatched((current) => [
                  ...current.filter((item) => item.id !== saved.id),
                  saved,
                ]);
                if (stayAlert) {
                  const next = await api.getSettings();
                  setSettings(next);
                  setDraftSettings(next);
                }
              } catch (err) {
                setWatchError(
                  typeof err === "string"
                    ? err
                    : err instanceof Error
                      ? err.message
                      : t("analyzeFailed"),
                );
              } finally {
                setWatchAdding(false);
              }
            }}
            onCheck={async () => {
              setWatchError(null);
              setWatchChecking(true);
              try {
                const notices = await api.checkWatchedPlaylists();
                setWatched(await api.listWatchedPlaylists());
                if (notices[0]) setWatchNotice(notices[0]);
              } catch (err) {
                setWatchError(String(err));
              } finally {
                setWatchChecking(false);
              }
            }}
            onRemove={(id) => {
              setWatchError(null);
              setWatchToRemove(id);
            }}
            onToggleAuto={(id, enabled) => {
              void api.setWatchAutoDownload(id, enabled).then(() => setWatched((current) =>
                current.map((item) =>
                  item.id === id ? { ...item, autoDownload: enabled } : item,
                ),
              )).catch((err) => setWatchError(String(err)));
            }}
            onTogglePaused={(id, paused) => {
              void api.setWatchPaused(id, paused).then(() => setWatched((current) => current.map((item) => item.id === id ? { ...item, paused } : item))).catch((err) => setWatchError(String(err)));
            }}
            onToggleGlobal={(paused) => {
              void api.setWatchGlobalPaused(paused).then(() => setWatchesPaused(paused)).catch((err) => setWatchError(String(err)));
            }}
            t={t}
          />
        );
      case "tools":
        return (
          <ToolsView
            t={t}
            onOpenFile={(path) => void api.openFile(path)}
            onOpenFolder={(path) => void api.openFolder(path)}
          />
        );
      case "settings":
        return (
          <SettingsModal
            settings={draftSettings!}
            versions={versions}
            onChange={setDraftSettings}
            onSave={() => void persistSettings(draftSettings!)}
            onBrowse={async () => {
              const path = await api.chooseDownloadDirectory();
              if (path && draftSettings) setDraftSettings({ ...draftSettings, downloadDirectory: path });
            }}
            onCheckUpdate={async () => {
              const info = await api.checkYtdlpUpdate();
              setSettingsStatus(
                info.updateAvailable
                  ? t("updateAvailable", { version: info.latest ?? "" })
                  : t("upToDate"),
              );
            }}
            onUpdateYtdlp={async () => {
              try {
                setSettingsStatus("Downloading yt-dlp...");
                const version = await api.updateYtdlp();
                setSettingsStatus(t("updateSuccess", { version }));
                const bins = await api.getBinaryVersions();
                setVersions(bins);
                setMissingBinaries(
                  !bins.ytdlp.installed || !bins.ffmpeg.installed || !bins.ffprobe.installed,
                );
              } catch (err) {
                setSettingsStatus(
                  typeof err === "string"
                    ? err
                    : err instanceof Error
                      ? err.message
                      : "Could not update yt-dlp.",
                );
              }
            }}
            onClearCache={async () => {
              await api.clearYtdlpCache();
              setSettingsStatus(t("cacheCleared"));
            }}
            onOpenAppFolder={() => void api.openAppDataFolder()}
            onOpenDiagnostics={() => {
              setCurrentView("home");
              setDiagnosticsOpen(true);
              void loadDiagnostics();
            }}
            onClose={() => setCurrentView("home")}
            status={settingsStatus}
            t={t}
          />
        );
      case "about":
        return (
          <AboutView
            versions={versions}
            update={update}
            onCheckUpdate={() => void checkAppUpdate()}
            onInstallUpdate={() => void installAppUpdate()}
            onClose={() => setCurrentView("home")}
            t={t}
          />
        );
      default:
        return null;
    }
  };

  return (
    <div className="flex h-full bg-bg text-text">
      {appNotice ? (
        <div className="pointer-events-none fixed top-4 right-4 z-[70] max-w-sm rounded-lg border border-border bg-surface px-4 py-3 shadow-[var(--shadow)]">
          <div className="text-sm font-medium">{appNotice.title}</div>
          <div className="mt-0.5 text-xs text-muted">{appNotice.body}</div>
        </div>
      ) : null}
      
      <Sidebar
        currentView={currentView}
        onNavigate={handleNavigate}
        queueCount={tasks.length}
        watchCount={watched.length}
        scheduleCount={schedules.filter((item) => item.status === "pending").length}
        appVersion={versions?.appVersion ?? buildVersion}
        theme={resolvedTheme(settings?.theme ?? "dark")}
        onToggleTheme={() => {
          if (!settings) return;
          const next = resolvedTheme(settings.theme) === "dark" ? "light" : "dark";
          void persistSettings({ ...settings, theme: next }, true);
        }}
        t={t}
      />

      <div className="flex flex-1 flex-col overflow-hidden">
        {update.info?.available && !updateBannerDismissed && currentView !== "about" ? (
          <div className="flex items-center justify-between gap-3 border-b border-border bg-surface px-6 py-2 text-sm">
            <span>{t("updateAvailableApp", { version: update.info.version ?? "" })}</span>
            <span className="flex gap-3">
              <button type="button" className="text-accent underline" onClick={() => handleNavigate("about")}>
                {t("seeUpdate")}
              </button>
              <button type="button" className="text-muted" onClick={() => setUpdateBannerDismissed(true)}>
                {t("later")}
              </button>
            </span>
          </div>
        ) : null}
        {renderView()}
      </div>

      {rightsPromptOpen ? (
        <RightsNotice
          t={t}
          onClose={() => setRightsPromptOpen(false)}
          onAccept={() => {
            setRightsPromptOpen(false);
            void persistSettings({ ...settings, rightsNoticeAccepted: true }, true).then(() =>
              analyze(true),
            );
          }}
        />
      ) : null}

      {selectionOpen ? (
        <SelectionModal
          videos={videos}
          format={format}
          quality={quality}
          onFormatChange={setFormat}
          onQualityChange={setQuality}
          onToggle={(target) =>
            setVideos((current) =>
              current.map((video) =>
                video.id === target.id &&
                video.playlistId === target.playlistId &&
                video.playlistIndex === target.playlistIndex &&
                video.available
                  ? { ...video, selected: !video.selected }
                  : video,
              ),
            )
          }
          onSelectAll={() =>
            setVideos((current) =>
              current.map((video) =>
                video.available ? { ...video, selected: true } : video,
              ),
            )
          }
          onClearAll={() =>
            setVideos((current) =>
              current.map((video) => ({ ...video, selected: false })),
            )
          }
          onInvert={() =>
            setVideos((current) =>
              current.map((video) =>
                video.available ? { ...video, selected: !video.selected } : video,
              ),
            )
          }
          onReorder={(ids) =>
            setVideos((current) => {
              const map = new Map(
                current.map((video) => [
                  `${video.playlistId ?? ""}::${video.id}::${video.playlistIndex ?? ""}`,
                  video,
                ]),
              );
              return ids
                .map((id) => map.get(id))
                .filter((video): video is VideoItem => Boolean(video));
            })
          }
          onAudioChange={(id, code) =>
            setVideos((current) =>
              current.map((video) =>
                video.id === id ? { ...video, selectedAudio: code } : video,
              ),
            )
          }
          onCreatePlaylistLink={() =>
            void copyPlaylistLink(
              videos
                .filter((video) => video.selected && video.available)
                .map((video) => video.id),
            )
          }
          playlistLinkHint={playlistLinkHint}
          onDownload={() => void startDownload()}
          onSchedule={(localValue) => void scheduleDownload(localValue)}
          onExportLinks={() => void exportSelectedLinks()}
          exportHint={exportHint}
          scheduleError={scheduleError}
          onClose={() => {
            setSelectionOpen(false);
            setScheduleError(null);
            setExportHint(null);
          }}
          watchingIds={watched.map((item) => item.id)}
          onWatchPlaylist={(playlistId) => {
            const group = videos.filter((video) => video.playlistId === playlistId);
            const playlistTitle =
              group.find((video) => video.playlistTitle)?.playlistTitle || "Playlist";
            const already = watched.some((item) => item.id === playlistId);
            if (already) {
              setWatchError(null);
              setWatchToRemove(playlistId);
              return;
            }
            void api
              .watchPlaylist({
                id: playlistId,
                title: playlistTitle,
                url: `https://www.youtube.com/playlist?list=${playlistId}`,
                videoIds: group.map((video) => video.id),
                autoDownload: false,
                format,
                quality,
              })
              .then((saved) =>
                setWatched((current) => [
                  ...current.filter((item) => item.id !== saved.id),
                  saved,
                ]),
              );
          }}
          t={t}
        />
      ) : null}

      {diagnosticsOpen ? (
        <DiagnosticsView
          info={diagnostics}
          onCheckAgain={() => void loadDiagnostics()}
          onOpenFolder={() => void api.openAppDataFolder()}
          onInstallYtdlp={async () => {
            try {
              await api.updateYtdlp();
              await loadDiagnostics();
              const bins = await api.getBinaryVersions();
              setVersions(bins);
              setMissingBinaries(
                !bins.ytdlp.installed || !bins.ffmpeg.installed || !bins.ffprobe.installed,
              );
            } catch {
              await loadDiagnostics();
            }
          }}
          onClose={() => setDiagnosticsOpen(false)}
          t={t}
        />
      ) : null}

      {watchNotice ? (
        <WatchNoticeModal
          notice={watchNotice}
          onClose={() => setWatchNotice(null)}
          onDownload={async () => {
            const queued = await api.startDownloads({
              videos: watchNotice.videos.map((video) => ({
                ...video,
                selected: true,
              })),
              format: watchNotice.playlist.format,
              quality: watchNotice.playlist.quality,
            });
            setTasks((current) => [...current, ...queued]);
            setWatchNotice(null);
          }}
          t={t}
        />
      ) : null}

      {watchToRemove ? (
        <Modal title={t("stopWatching")} onClose={() => { if (!watchRemoving) setWatchToRemove(null); }} widthClass="w-[440px]" footer={
          <div className="flex flex-wrap justify-end gap-3">
            <button type="button" disabled={watchRemoving} onClick={() => setWatchToRemove(null)} className="rounded-md border border-border px-4 py-2 text-sm">{t("cancel")}</button>
            <button type="button" disabled={watchRemoving} onClick={() => {
              setWatchRemoving(true);
              void api.unwatchPlaylist(watchToRemove).then(() => {
                setWatched((current) => current.filter((item) => item.id !== watchToRemove));
                setWatchToRemove(null);
              }).catch((err) => setWatchError(String(err))).finally(() => setWatchRemoving(false));
            }} className="rounded-md bg-danger px-4 py-2 text-sm text-white disabled:opacity-50">{t("stopWatching")}</button>
          </div>
        }>
          <p className="text-sm">{t("confirmWatchStop", { title: watched.find((item) => item.id === watchToRemove)?.title ?? "" })}</p>
          {watchError ? <p role="alert" className="mt-3 text-sm text-danger">{watchError}</p> : null}
        </Modal>
      ) : null}

      {ytdlpUpdatedOpen ? (
        <Modal
          title={t("ytdlpAutoUpdatedTitle")}
          onClose={() => setYtdlpUpdatedOpen(false)}
          widthClass="w-[420px]"
          footer={
            <div className="flex justify-end">
              <button
                type="button"
                className="rounded-md bg-accent px-4 py-2 text-sm text-white"
                onClick={() => setYtdlpUpdatedOpen(false)}
              >
                {t("close")}
              </button>
            </div>
          }
        >
          <p className="text-sm">
            {t("ytdlpAutoUpdated", { version: ytdlpUpdatedVersion ?? "" })}
          </p>
          <p className="mt-3 text-sm text-muted">{t("ytdlpAutoUpdatedRetry")}</p>
        </Modal>
      ) : null}
    </div>
  );
}
