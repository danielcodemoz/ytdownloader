import { CalendarClock, FileDown, Trash2, X } from "lucide-react";
import type { ScheduledDownload } from "../../types";
import { Modal } from "../common/Modal";
import type { MessageKey } from "../../i18n";

interface ScheduleViewProps {
  items: ScheduledDownload[];
  status: string | null;
  onClose: () => void;
  onCancel: (id: string) => void;
  onRemove: (id: string) => void;
  onExport: (item: ScheduledDownload) => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

function formatWhen(raw: string): string {
  const parsed = new Date(raw);
  if (Number.isNaN(parsed.getTime())) return raw;
  return parsed.toLocaleString();
}

function statusLabel(
  status: ScheduledDownload["status"],
  t: ScheduleViewProps["t"],
): { text: string; className: string } {
  if (status === "pending") return { text: t("schedulePending"), className: "text-accent" };
  if (status === "completed") return { text: t("scheduleCompleted"), className: "text-success" };
  if (status === "cancelled") return { text: t("scheduleCancelled"), className: "text-muted" };
  return { text: t("scheduleStarted"), className: "text-muted" };
}

export function ScheduleView({
  items,
  status,
  onClose,
  onCancel,
  onRemove,
  onExport,
  t,
}: ScheduleViewProps) {
  return (
    <Modal title={t("schedules")} onClose={onClose} widthClass="w-[720px]">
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
                      {t("videosSelected", { n: item.videos.length })}
                      {playlists.length
                        ? ` · ${playlists.join(" · ")}`
                        : null}
                      {` · ${item.format === "mp3" ? t("mp3") : `${item.quality}p`}`}
                    </div>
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
