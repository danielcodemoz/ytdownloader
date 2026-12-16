import { useMemo, useState } from "react";
import { FileDown, FolderOpen, RotateCcw, Search, Trash2 } from "lucide-react";
import type { HistoryItem } from "../../types";
import { Modal } from "../common/Modal";
import { VideoLinkMenu } from "../common/VideoLinkMenu";
import { extractVideoId, thumbnailFromId, tryParseUrl } from "../../lib/validation";
import type { MessageKey } from "../../i18n";

interface HistoryViewProps {
  items: HistoryItem[];
  status: string | null;
  onClose: () => void;
  onClear: () => void;
  onExport: () => void;
  onRedownload: (item: HistoryItem) => void;
  onOpenFile: (path: string) => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

function historyThumb(item: HistoryItem): string {
  if (item.thumbnail) return item.thumbnail;
  const parsed = tryParseUrl(item.url);
  const id = parsed ? extractVideoId(parsed) : null;
  return id ? thumbnailFromId(id) : "";
}

function statusLabel(
  status: HistoryItem["status"],
  t: HistoryViewProps["t"],
): { text: string; className: string } {
  if (status === "completed" || status === "skipped") {
    return { text: t("statusDownloaded"), className: "text-success" };
  }
  if (status === "failed") {
    return { text: t("statusFailed"), className: "text-danger" };
  }
  if (status === "cancelled") {
    return { text: t("cancelled"), className: "text-muted" };
  }
  return { text: t("failed"), className: "text-muted" };
}

export function HistoryView({
  items,
  status,
  onClose,
  onClear,
  onExport,
  onRedownload,
  onOpenFile,
  t,
}: HistoryViewProps) {
  const [query, setQuery] = useState("");
  const [linkMenu, setLinkMenu] = useState<{ url: string; x: number; y: number } | null>(null);
  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase();
    if (!needle) return items;
    return items.filter((item) =>
      `${item.title} ${item.url}`.toLowerCase().includes(needle),
    );
  }, [items, query]);

  return (
    <Modal title={t("history")} onClose={onClose} widthClass="w-[720px]">
      <div className="mb-4 flex flex-wrap items-center gap-3 rounded-lg border border-border bg-surface-2 p-3">
        <label className="relative min-w-40 flex-1">
          <Search
            size={14}
            className="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-muted"
          />
          <input
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder={t("historySearch")}
            className="h-9 w-full rounded-md border border-border bg-surface-2 pr-3 pl-8 text-sm"
          />
        </label>
        <button
          type="button"
          className="inline-flex items-center gap-1.5 rounded-md border border-border px-3 py-2 text-xs"
          onClick={onExport}
        >
          <FileDown size={14} />
          {t("exportPdf")}
        </button>
        <button
          type="button"
          className="inline-flex items-center gap-1.5 rounded-md border border-border px-3 py-2 text-xs text-danger"
          onClick={onClear}
        >
          <Trash2 size={14} />
          {t("clearHistory")}
        </button>
      </div>
      {status ? <p className="mb-3 text-xs text-muted">{status}</p> : null}
      {filtered.length === 0 ? (
        <p className="py-10 text-center text-sm text-muted">{t("noHistory")}</p>
      ) : (
        <div className="max-h-[460px] space-y-2 overflow-y-auto pr-1">
          {filtered.map((item) => {
            const badge = statusLabel(item.status, t);
            const thumb = historyThumb(item);
            return (
              <article
                key={item.id}
                className="flex gap-3 rounded-xl border border-border bg-surface-2 p-3"
                onContextMenu={(event) => {
                  if (!item.url) return;
                  if (item.status !== "completed" && item.status !== "failed" && item.status !== "skipped") {
                    return;
                  }
                  event.preventDefault();
                  setLinkMenu({ url: item.url, x: event.clientX, y: event.clientY });
                }}
              >
                {thumb ? (
                  <img
                    src={thumb}
                    alt=""
                    className="h-14 w-[96px] rounded-md object-cover bg-surface"
                  />
                ) : (
                  <div className="h-14 w-[96px] rounded-md bg-surface" />
                )}
                <div className="min-w-0 flex-1">
                  <h3 className="truncate text-sm font-medium">{item.title}</h3>
                  <p className={`mt-1 text-sm font-semibold ${badge.className}`}>
                    {badge.text}
                  </p>
                  <p className="text-xs text-muted">
                    {item.date.replace("T", " ").slice(0, 16)}
                  </p>
                </div>
                <div className="flex flex-col gap-1">
                  <button
                    type="button"
                    className="inline-flex items-center gap-1 rounded-md border border-border px-2 py-1 text-xs"
                    onClick={() => onRedownload(item)}
                  >
                    <RotateCcw size={12} />
                    {t("redownload")}
                  </button>
                  {item.filePath ? (
                    <button
                      type="button"
                      className="inline-flex items-center gap-1 rounded-md border border-border px-2 py-1 text-xs"
                      onClick={() => onOpenFile(item.filePath!)}
                    >
                      <FolderOpen size={12} />
                      {t("openFile")}
                    </button>
                  ) : null}
                </div>
              </article>
            );
          })}
        </div>
      )}
      {linkMenu ? (
        <VideoLinkMenu
          url={linkMenu.url}
          x={linkMenu.x}
          y={linkMenu.y}
          t={t}
          onClose={() => setLinkMenu(null)}
        />
      ) : null}
    </Modal>
  );
}
