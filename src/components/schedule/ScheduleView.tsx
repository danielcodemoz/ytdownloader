import { useState } from "react";
import { CalendarClock, FileDown, Folder, Trash2, X } from "lucide-react";
import type { ScheduledDownload } from "../../types";
import { Modal } from "../common/Modal";
import type { MessageKey } from "../../i18n";

interface ScheduleViewProps {
  items: ScheduledDownload[];
  status: string | null;
  error: string | null;
  defaultFolder: string;
  onClose: () => void;
  onCancel: (id: string) => void;
  onRemove: (id: string) => void;
  onExport: (item: ScheduledDownload) => void;
  onCreate: (
    links: string,
    when: string,
    folder: string | null,
    stayAlert: boolean,
  ) => Promise<boolean>;
  onBrowseFolder: () => Promise<string | null>;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

function formatWhen(raw: string): string {
  const parsed = new Date(raw);
  if (Number.isNaN(parsed.getTime())) return raw;
  return parsed.toLocaleString();
}

function defaultLocalValue(): string {
  const next = new Date(Date.now() + 60 * 60 * 1000);
  next.setSeconds(0, 0);
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${next.getFullYear()}-${pad(next.getMonth() + 1)}-${pad(next.getDate())}T${pad(next.getHours())}:${pad(next.getMinutes())}`;
}

function statusLabel(
  status: ScheduledDownload["status"],
  t: ScheduleViewProps["t"],
): { text: string; className: string } {
  if (status === "pending") return { text: t("schedulePending"), className: "text-accent" };
  if (status === "completed") return { text: t("scheduleCompleted"), className: "text-success" };
  if (status === "cancelled") return { text: t("scheduleCancelled"), className: "text-muted" };
  if (status === "failed") return { text: t("scheduleFailed"), className: "text-danger" };
  return { text: t("scheduleStarted"), className: "text-muted" };
}

export function ScheduleView({
  items,
  status,
  error,
  defaultFolder,
  onClose,
  onCancel,
  onRemove,
  onExport,
  onCreate,
  onBrowseFolder,
  t,
}: ScheduleViewProps) {
  const [links, setLinks] = useState("");
  const [when, setWhen] = useState(defaultLocalValue);
  const [folder, setFolder] = useState<string | null>(null);
  const [stayAlert, setStayAlert] = useState(true);

  return (
    <Modal title={t("schedules")} onClose={onClose} widthClass="w-[760px]">
      <form
        className="mb-5 space-y-3 rounded-xl border border-border p-4"
        onSubmit={(event) => {
          event.preventDefault();
          void onCreate(links, when, folder, stayAlert).then((ok) => {
            if (ok) setLinks("");
          });
        }}
      >
        <label className="block text-xs text-muted">
          {t("scheduleLinks")}
          <textarea
            value={links}
            onChange={(event) => setLinks(event.target.value)}
            placeholder={t("scheduleLinksPlaceholder")}
            rows={4}
            className="mt-1 w-full resize-y rounded-md border border-border bg-surface-2 px-3 py-2 text-sm text-text"
          />
        </label>
        <div className="flex flex-wrap items-end gap-3">
          <label className="text-xs text-muted">
            {t("scheduleFor")}
            <input
              type="datetime-local"
              value={when}
              onChange={(event) => setWhen(event.target.value)}
              className="mt-1 block h-10 rounded-md border border-border bg-surface-2 px-3 text-sm text-text"
            />
          </label>
          <div className="min-w-0 flex-1 text-xs text-muted">
            {t("scheduleFolder")}
            <div className="mt-1 flex gap-2">
              <input
                readOnly
                value={folder || defaultFolder || t("scheduleUseDefaultFolder")}
                className="h-10 min-w-0 flex-1 truncate rounded-md border border-border bg-surface-2 px-3 text-sm text-text"
              />
              <button
                type="button"
                className="inline-flex h-10 items-center gap-1.5 rounded-md border border-border px-3 text-sm text-text"
                onClick={() => {
                  void onBrowseFolder().then((path) => {
                    if (path) setFolder(path);
                  });
                }}
              >
                <Folder size={14} />
              </button>
            </div>
          </div>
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
        {error ? <p className="text-xs text-danger">{error}</p> : null}
        <button
          type="submit"
          className="rounded-md bg-text px-4 py-2 text-sm text-bg disabled:opacity-40"
          disabled={!links.trim()}
        >
          {t("scheduleAdd")}
        </button>
      </form>

      {status ? <p className="mb-3 text-xs text-muted">{status}</p> : null}
      {items.length === 0 ? (
        <p className="text-sm text-muted">{t("noSchedules")}</p>
      ) : (
        <div className="space-y-2">
          {items.map((item) => {
            const label = statusLabel(item.status, t);
            const playlists = [
              ...new Set(
                item.videos
                  .map((video) => video.playlistTitle)
                  .filter((title): title is string => Boolean(title)),
              ),
            ];
            const count = item.videos.length || item.urls?.length || 0;
            const preview = item.urls?.filter(Boolean).slice(0, 2).join(" · ");
            return (
              <div
                key={item.id}
                className="rounded-lg border border-border bg-surface-2 px-3 py-3"
              >
                <div className="flex items-start justify-between gap-3">
                  <div className="min-w-0">
                    <div className="flex items-center gap-2 text-sm">
                      <CalendarClock size={15} className="text-muted" />
                      <span className="font-medium">{formatWhen(item.startsAt)}</span>
                      <span className={`text-xs ${label.className}`}>{label.text}</span>
                    </div>
                    <div className="mt-1 text-xs text-muted">
                      {t("videosSelected", { n: count })}
                      {playlists.length ? ` · ${playlists.join(" · ")}` : null}
                      {` · ${item.format === "mp3" ? t("mp3") : `${item.quality}p`}`}
                    </div>
                    {preview ? (
                      <p className="mt-1 truncate text-xs text-muted" title={preview}>
                        {preview}
                      </p>
                    ) : null}
                    {item.outputDirectory ? (
                      <p className="mt-1 truncate text-xs text-muted" title={item.outputDirectory}>
                        {item.outputDirectory}
                      </p>
                    ) : null}
                    {item.error ? <p className="mt-1 text-xs text-danger">{item.error}</p> : null}
                  </div>
                  <div className="flex shrink-0 gap-1">
                    <button
                      type="button"
                      className="rounded-md p-2 text-muted hover:bg-surface hover:text-text"
                      title={t("exportLinks")}
                      onClick={() => onExport(item)}
                    >
                      <FileDown size={15} />
                    </button>
                    {item.status === "pending" ? (
                      <button
                        type="button"
                        className="rounded-md p-2 text-muted hover:bg-surface hover:text-text"
                        title={t("cancelSchedule")}
                        onClick={() => onCancel(item.id)}
                      >
                        <X size={15} />
                      </button>
                    ) : (
                      <button
                        type="button"
                        className="rounded-md p-2 text-muted hover:bg-surface hover:text-text"
                        title={t("removeSchedule")}
                        onClick={() => onRemove(item.id)}
                      >
                        <Trash2 size={15} />
                      </button>
                    )}
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </Modal>
  );
}
