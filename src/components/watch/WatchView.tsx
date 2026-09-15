import { useState } from "react";
import { Bell, Plus, RefreshCw, Trash2 } from "lucide-react";
import type { WatchedPlaylist } from "../../types";
import { Modal } from "../common/Modal";
import { Switch } from "../common/Controls";
import type { MessageKey } from "../../i18n";

interface WatchViewProps {
  items: WatchedPlaylist[];
  checking: boolean;
  adding: boolean;
  error: string | null;
  onClose: () => void;
  onCheck: () => void;
  onAdd: (url: string, autoDownload: boolean) => void;
  onRemove: (id: string) => void;
  onToggleAuto: (id: string, enabled: boolean) => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

export function WatchView({
  items,
  checking,
  adding,
  error,
  onClose,
  onCheck,
  onAdd,
  onRemove,
  onToggleAuto,
  t,
}: WatchViewProps) {
  const [url, setUrl] = useState("");
  const [autoDownload, setAutoDownload] = useState(false);

  return (
    <Modal
      title={t("watchedPlaylists")}
      onClose={onClose}
      widthClass="w-[640px]"
      footer={
        <div className="flex justify-end">
          <button
            type="button"
            className="inline-flex items-center gap-1.5 rounded-md border border-border px-3 py-2 text-sm"
            onClick={onCheck}
            disabled={checking}
          >
            <RefreshCw size={14} />
            {t("checkNow")}
          </button>
        </div>
      }
    >
      <p className="mb-3 text-sm text-muted">{t("addPlaylistHelp")}</p>
      <form
        className="mb-5 flex flex-col gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          if (!url.trim() || adding) return;
          onAdd(url.trim(), autoDownload);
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
        {error ? <p className="text-xs text-danger">{error}</p> : null}
      </form>

      {items.length === 0 ? (
        <p className="py-8 text-center text-sm text-muted">
          {t("noWatchedPlaylists")}
        </p>
      ) : (
        <div className="space-y-3">
          {items.map((item) => (
            <article
              key={item.id}
              className="rounded-xl border border-border bg-surface-2 p-3"
            >
              <div className="flex items-start justify-between gap-3">
                <div className="min-w-0">
                  <h3 className="truncate text-sm font-medium">{item.title}</h3>
                  <p className="mt-1 text-xs text-muted">
                    {t("lastChecked")}:{" "}
                    {item.lastChecked
                      ? item.lastChecked.replace("T", " ").slice(0, 16)
                      : "—"}
                  </p>
                </div>
                <button
                  type="button"
                  className="rounded-md p-1 text-danger hover:bg-surface"
                  onClick={() => onRemove(item.id)}
                  aria-label={t("unwatchPlaylist")}
                >
                  <Trash2 size={14} />
                </button>
              </div>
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
