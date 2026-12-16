import { useState } from "react";
import { Bell, Folder, Pause, Play, Plus, RefreshCw, Trash2 } from "lucide-react";
import type { WatchedPlaylist } from "../../types";
import { Modal } from "../common/Modal";
import { Switch } from "../common/Controls";
import type { MessageKey } from "../../i18n";

interface WatchViewProps {
  items: WatchedPlaylist[];
  checking: boolean;
  adding: boolean;
  error: string | null;
  globalPaused: boolean;
  onClose: () => void;
  onCheck: () => void;
  defaultFolder: string;
  onBrowseFolder: () => Promise<string | null>;
  onAdd: (url: string, autoDownload: boolean, folder: string, stayAlert: boolean) => void;
  onRemove: (id: string) => void;
  onToggleAuto: (id: string, enabled: boolean) => void;
  onTogglePaused: (id: string, paused: boolean) => void;
  onToggleGlobal: (paused: boolean) => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

export function WatchView({
  items,
  checking,
  adding,
  error,
  globalPaused,
  onClose,
  onCheck,
  defaultFolder,
  onBrowseFolder,
  onAdd,
  onRemove,
  onToggleAuto,
  onTogglePaused,
  onToggleGlobal,
  t,
}: WatchViewProps) {
  const [url, setUrl] = useState("");
  const [autoDownload, setAutoDownload] = useState(true);
  const [folder, setFolder] = useState("");
  const [stayAlert, setStayAlert] = useState(true);
  const chosenFolder = folder || defaultFolder;

  return (
    <Modal
      title={t("watchedPlaylists")}
      onClose={onClose}
      widthClass="w-[640px]"
      footer={
        <div className="flex flex-wrap items-center justify-between gap-3">
          <button type="button" onClick={() => onToggleGlobal(!globalPaused)} aria-pressed={globalPaused} className="inline-flex items-center gap-2 rounded-md border border-border px-3 py-2 text-sm">
            {globalPaused ? <Play size={14} /> : <Pause size={14} />}
            {t(globalPaused ? "resumeAllWatches" : "pauseAllWatches")}
          </button>
          <button
            type="button"
            className="inline-flex items-center gap-1.5 rounded-md border border-border px-3 py-2 text-sm"
            onClick={onCheck}
            disabled={checking || globalPaused || !items.some((item) => !item.paused)}
          >
            <RefreshCw size={14} />
            {t("checkNow")}
          </button>
        </div>
      }
    >
      <p className="mb-3 text-sm text-muted">{t("addPlaylistHelp")}</p>
      {globalPaused ? <p role="status" className="mb-4 rounded-lg border border-warning/30 bg-warning/10 p-3 text-sm">{t("watchesPausedHint")}</p> : null}
      <form
        className="mb-5 flex flex-col gap-3 rounded-xl border border-border p-4"
        onSubmit={(event) => {
          event.preventDefault();
          if (!url.trim() || adding) return;
          onAdd(url.trim(), autoDownload, chosenFolder, stayAlert);
          setUrl("");
        }}
      >
        <div className="flex gap-2">
          <input
            value={url}
            onChange={(event) => setUrl(event.target.value)}
            placeholder={t("playlistUrlPlaceholder")}
            className="h-10 min-w-0 flex-1 rounded-md border border-border bg-surface-2 px-3 text-sm"
          />
          <button
            type="submit"
            disabled={adding || !url.trim()}
            className="inline-flex items-center gap-1.5 rounded-md bg-text px-3 text-sm text-bg disabled:opacity-40"
          >
            <Plus size={14} />
            {t("addPlaylist")}
          </button>
        </div>
        <div className="text-xs text-muted">
          {t("watchFolder")}
          <div className="mt-1 flex gap-2">
            <input
              readOnly
              value={chosenFolder}
              title={chosenFolder}
              className="h-10 min-w-0 flex-1 truncate rounded-md border border-border bg-surface-2 px-3 text-sm text-text"
            />
            <button
              type="button"
              className="inline-flex h-10 items-center rounded-md border border-border px-3 text-text"
              onClick={() => {
                void onBrowseFolder().then((path) => {
                  if (path) setFolder(path);
                });
              }}
            >
              <Folder size={14} />
            </button>
          </div>
          <p className="mt-1">{t("watchFolderHint")}</p>
        </div>
        <label className="flex items-start gap-2 text-xs text-muted">
          <input
            type="checkbox"
            className="mt-0.5"
            checked={stayAlert}
            onChange={(event) => setStayAlert(event.target.checked)}
          />
          <span>
            <span className="text-text">{t("scheduleStayAlert")}</span>
            <span className="mt-0.5 block">{t("scheduleStayAlertHint")}</span>
          </span>
        </label>
        <label className="flex items-center justify-between gap-3 text-xs text-muted">
          <span className="inline-flex items-center gap-1.5">
            <Bell size={12} />
            {t("autoDownloadNew")}
          </span>
          <Switch
            label={t("autoDownloadNew")}
            checked={autoDownload}
            onChange={setAutoDownload}
          />
        </label>
      </form>
      {error ? <p role="alert" className="mb-4 text-sm text-danger">{error}</p> : null}

      {items.length === 0 ? (
        <p className="py-8 text-center text-sm text-muted">
          {t("noWatchedPlaylists")}
        </p>
      ) : (
        <div className="space-y-3">
          {items.map((item) => (
            <article
              key={item.id}
              className="rounded-xl border border-border bg-surface-2 p-4"
            >
              <div className="flex items-start justify-between gap-3">
                <div className="min-w-0">
                  <h3 className="truncate text-sm font-medium">{item.title}</h3>
                  <span className={`mt-2 inline-block rounded-full px-2 py-1 text-xs ${item.paused || globalPaused ? "bg-warning/15 text-warning" : "bg-success/15 text-success"}`}>
                    {t(item.paused || globalPaused ? "watchStandby" : "watchActive")}
                  </span>
                  <p className="mt-1 text-xs text-muted">
                    {t("lastChecked")}:{" "}
                    {item.lastChecked
                      ? item.lastChecked.replace("T", " ").slice(0, 16)
                      : "—"}
                  </p>
                  {item.outputDir ? <p className="mt-2 flex items-start gap-2 text-xs text-muted" title={item.outputDir}><Folder size={13} className="mt-0.5 shrink-0" /><span className="break-all">{item.outputDir}</span></p> : null}
                </div>
                <button
                  type="button"
                  className="rounded-md p-2 text-danger hover:bg-surface"
                  onClick={() => onRemove(item.id)}
                  aria-label={t("unwatchPlaylist")}
                  title={t("unwatchPlaylist")}
                >
                  <Trash2 size={14} />
                </button>
              </div>
              <button type="button" onClick={() => onTogglePaused(item.id, !item.paused)} className="mt-3 inline-flex items-center gap-2 rounded-md border border-border px-3 py-2 text-xs">
                {item.paused ? <Play size={14} /> : <Pause size={14} />}
                {t(item.paused ? "resumeWatch" : "pauseWatch")}
              </button>
              <div className="mt-3 flex items-center justify-between gap-3">
                <span className="inline-flex items-center gap-1.5 text-xs text-muted">
                  <Bell size={12} />
                  {t("autoDownloadNew")}
                </span>
                <Switch
                  label={t("autoDownloadNew")}
                  checked={item.autoDownload}
                  onChange={(enabled) => onToggleAuto(item.id, enabled)}
                />
              </div>
            </article>
          ))}
        </div>
      )}
    </Modal>
  );
}
