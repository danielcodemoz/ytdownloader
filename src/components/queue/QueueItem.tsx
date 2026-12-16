import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import {
  Check,
  AlertTriangle,
  Copy,
  ExternalLink,
  FolderOpen,
  MoreVertical,
  RotateCcw,
  Trash2,
  X,
  FileVideo,
  GripVertical,
  Pause,
  Play,
} from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../../lib/tauri";
import type { DownloadTask } from "../../types";
import { ProgressBar } from "../common/ProgressBar";
import {
  formatBytes,
  formatEta,
  formatSpeed,
  qualityLabel,
} from "../../lib/formatting";
import { thumbnailFromId } from "../../lib/validation";
import { VideoLinkMenu } from "../common/VideoLinkMenu";
import type { MessageKey } from "../../i18n";

interface QueueItemProps {
  task: DownloadTask;
  t: (key: MessageKey) => string;
  onCancel: (id: string) => void;
  onRetry: (id: string) => void;
  onRemove: (id: string) => void;
  onOpenFile: (path: string) => void;
  onOpenFolder: (path: string) => void;
  onPause: (id: string) => void;
  onResume: (id: string) => void;
  dragging?: boolean;
  onHandlePointerDown: (event: React.PointerEvent) => void;
}

export function QueueItem({
  task,
  t,
  onCancel,
  onRetry,
  onRemove,
  onOpenFile,
  onOpenFolder,
  onPause,
  onResume,
  dragging,
  onHandlePointerDown,
}: QueueItemProps) {
  const [menu, setMenu] = useState<{ top: number; left: number } | null>(null);
  const [linkMenu, setLinkMenu] = useState<{ x: number; y: number } | null>(null);
  const [details, setDetails] = useState(false);
  const menuButtonRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const thumb = task.thumbnail || thumbnailFromId(task.videoId);
  const active =
    task.status === "downloading" ||
    task.status === "preparing" ||
    task.status === "merging" ||
    task.status === "queued";
  const inProgress = task.status === "downloading" || task.status === "merging";
  const canOpen =
    Boolean(task.outputPath) &&
    (task.status === "completed" || task.status === "skipped");
  const canUseLink =
    Boolean(task.url) &&
    (task.status === "completed" ||
      task.status === "failed" ||
      task.status === "skipped");

  function openIfReady() {
    if (canOpen && task.outputPath) {
      onOpenFile(task.outputPath);
    }
  }

  function toggleMenu(event: React.MouseEvent<HTMLButtonElement>) {
    event.stopPropagation();
    if (menu) {
      setMenu(null);
      return;
    }
    const rect = event.currentTarget.getBoundingClientRect();
    const width = 176;
    const height = canUseLink ? 240 : 168;
    const left = Math.min(
      Math.max(8, rect.right - width),
      window.innerWidth - width - 8,
    );
    const openUp = rect.bottom + height > window.innerHeight - 8;
    const top = openUp
      ? Math.max(8, rect.top - height - 4)
      : rect.bottom + 4;
    setMenu({ top, left });
  }

  useEffect(() => {
    if (!menu) return;
    function onPointerDown(event: MouseEvent) {
      const target = event.target as Node;
      if (menuRef.current?.contains(target) || menuButtonRef.current?.contains(target)) {
        return;
      }
      setMenu(null);
    }
    function onKey(event: KeyboardEvent) {
      if (event.key === "Escape") setMenu(null);
    }
    function onViewport() {
      setMenu(null);
    }
    document.addEventListener("mousedown", onPointerDown);
    document.addEventListener("keydown", onKey);
    window.addEventListener("resize", onViewport);
    window.addEventListener("scroll", onViewport, true);
    return () => {
      document.removeEventListener("mousedown", onPointerDown);
      document.removeEventListener("keydown", onKey);
      window.removeEventListener("resize", onViewport);
      window.removeEventListener("scroll", onViewport, true);
    };
  }, [menu]);

  return (
    <article
      data-reorder-id={task.id}
      className={`rounded-xl border border-border bg-surface p-3 ${
        canOpen ? "cursor-pointer hover:border-accent/40" : ""
      } ${dragging ? "opacity-60" : ""}`}
      role={canOpen ? "button" : undefined}
      tabIndex={canOpen ? 0 : undefined}
      title={canOpen ? t("openFile") : undefined}
      onClick={openIfReady}
      onContextMenu={(event) => {
        if (!canUseLink) return;
        event.preventDefault();
        setMenu(null);
        setLinkMenu({ x: event.clientX, y: event.clientY });
      }}
      onKeyDown={(event) => {
        if (!canOpen) return;
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          openIfReady();
        }
      }}
    >
      <div className="flex gap-3">
        <span
          className={`mt-5 shrink-0 touch-none text-muted hover:text-text ${
            dragging ? "cursor-grabbing" : "cursor-grab"
          }`}
          title={t("dragToReorder")}
          aria-label={t("dragToReorder")}
          onClick={(event) => event.stopPropagation()}
          onPointerDown={onHandlePointerDown}
        >
          <GripVertical size={16} />
        </span>
        <img
          src={thumb}
          alt=""
          draggable={false}
          loading="lazy"
          className="pointer-events-none h-16 w-[112px] rounded-md object-cover bg-surface-2"
        />
        <div className="min-w-0 flex-1">
          <div className="flex items-start justify-between gap-2">
            <div className="min-w-0">
              <h3 className="truncate text-sm font-medium">{task.title}</h3>
              <p className="truncate text-xs text-muted">{task.uploader || "YouTube"}</p>
              <p className="mt-0.5 text-xs text-muted">
                {task.format === "mp3"
                  ? t("mp3")
                  : `${qualityLabel(task.quality)} · ${t("mp4")}`}
              </p>
            </div>
            <div className="relative flex items-center gap-0.5" onClick={(event) => event.stopPropagation()}>
              {task.status === "paused" ? (
                <button
                  type="button"
                  className="rounded-md p-1 text-muted hover:bg-surface-2 hover:text-text"
                  aria-label={t("resume")}
                  title={t("resume")}
                  onClick={() => onResume(task.id)}
                >
                  <Play size={16} />
                </button>
              ) : active ? (
                <button
                  type="button"
                  className="rounded-md p-1 text-muted hover:bg-surface-2 hover:text-text"
                  aria-label={t("pause")}
                  title={t("pause")}
                  onClick={() => onPause(task.id)}
                >
                  <Pause size={16} />
                </button>
              ) : null}
              <button
                type="button"
                className="rounded-md p-1 text-text/80 hover:bg-surface-2 hover:text-text"
                aria-label={t("remove")}
                title={t("remove")}
                onClick={() => onRemove(task.id)}
              >
                <X size={18} />
              </button>
              <button
                ref={menuButtonRef}
                type="button"
                className="rounded-md p-1 text-muted hover:bg-surface-2 hover:text-text"
                aria-label="Actions"
                aria-expanded={Boolean(menu)}
                onClick={toggleMenu}
              >
                <MoreVertical size={16} />
              </button>
              {menu
                ? createPortal(
                    <div
                      ref={menuRef}
                      className="fixed z-[80] w-44 rounded-md border border-border bg-surface-2 py-1 text-sm shadow-[var(--shadow)]"
                      style={{ top: menu.top, left: menu.left }}
                      onClick={(event) => event.stopPropagation()}
                    >
                      {task.outputPath ? (
                        <>
                          <button
                            className="flex w-full items-center gap-2 px-3 py-1.5 hover:bg-surface"
                            onClick={() => {
                              onOpenFile(task.outputPath!);
                              setMenu(null);
                            }}
                          >
                            <FileVideo size={14} /> {t("openFile")}
                          </button>
                          <button
                            className="flex w-full items-center gap-2 px-3 py-1.5 hover:bg-surface"
                            onClick={() => {
                              onOpenFolder(task.outputPath!);
                              setMenu(null);
                            }}
                          >
                            <FolderOpen size={14} /> {t("openFolder")}
                          </button>
                        </>
                      ) : null}
                      {active ? (
                        <button
                          className="flex w-full items-center gap-2 px-3 py-1.5 hover:bg-surface"
                          onClick={() => {
                            onCancel(task.id);
                            setMenu(null);
                          }}
                        >
                          <X size={14} /> {t("cancelDownload")}
                        </button>
                      ) : null}
                      {task.status === "paused" ? (
                        <button
                          className="flex w-full items-center gap-2 px-3 py-1.5 hover:bg-surface"
                          onClick={() => {
                            onResume(task.id);
                            setMenu(null);
                          }}
                        >
                          <Play size={14} /> {t("resume")}
                        </button>
                      ) : null}
                      {canUseLink ? (
                        <>
                          <button
                            className="flex w-full items-center gap-2 px-3 py-1.5 hover:bg-surface"
                            onClick={() => {
                              void api.copyText(task.url).catch(() =>
                                navigator.clipboard.writeText(task.url),
                              );
                              setMenu(null);
                            }}
                          >
                            <Copy size={14} /> {t("copyVideoLink")}
                          </button>
                          <button
                            className="flex w-full items-center gap-2 px-3 py-1.5 hover:bg-surface"
                            onClick={() => {
                              void openUrl(task.url).catch(() =>
                                window.open(task.url, "_blank", "noopener"),
                              );
                              setMenu(null);
                            }}
                          >
                            <ExternalLink size={14} /> {t("openVideoLink")}
                          </button>
                        </>
                      ) : null}
                      {task.status === "failed" || task.status === "cancelled" ? (
                        <button
                          className="flex w-full items-center gap-2 px-3 py-1.5 hover:bg-surface"
                          onClick={() => {
                            onRetry(task.id);
                            setMenu(null);
                          }}
                        >
                          <RotateCcw size={14} /> {t("retry")}
                        </button>
                      ) : null}
                      <button
                        className="flex w-full items-center gap-2 px-3 py-1.5 text-danger hover:bg-surface"
                        onClick={() => {
                          onRemove(task.id);
                          setMenu(null);
                        }}
                      >
                        <Trash2 size={14} /> {t("remove")}
                      </button>
                    </div>,
                    document.body,
                  )
                : null}
            </div>
          </div>

          {inProgress ? (
            <div className="mt-2">
              <ProgressBar value={task.progress} />
              <div className="mt-1 flex justify-between text-xs text-muted">
                <span>
                  {task.status === "merging"
                    ? t("merging")
                    : task.status === "preparing"
                      ? t("preparing")
                      : `${Math.round(task.progress)}%`}
                </span>
                <span>
                  {task.status === "downloading"
                    ? `${formatSpeed(task.speed)}    ETA ${formatEta(task.eta)}`
                    : null}
                </span>
              </div>
              {task.totalBytes ? (
                <div className="text-xs text-muted">
                  {formatBytes(task.downloadedBytes)} / {formatBytes(task.totalBytes)}
                </div>
              ) : null}
            </div>
          ) : (
            <div className="mt-2 flex items-center gap-2 text-xs">
              {task.status === "completed" ? (
                task.error ? (
                  <span className="flex items-center gap-1 text-amber-500">
                    <AlertTriangle size={14} /> {t("completedWithWarning")}
                    <span className="text-muted">— {task.error}</span>
                  </span>
                ) : (
                  <span className="flex items-center gap-1 text-success">
                    <Check size={14} /> {t("completed")}
                  </span>
                )
              ) : null}
              {task.status === "failed" ? (
                <span className="flex items-center gap-1 text-danger">
                  <AlertTriangle size={14} /> {task.error || t("failed")}
                  <button
                    className="ml-2 underline"
                    onClick={(event) => {
                      event.stopPropagation();
                      onRetry(task.id);
                    }}
                  >
                    {t("retry")}
                  </button>
                </span>
              ) : null}
              {task.status === "queued" || task.status === "preparing" ? (
                <span className="text-muted">
                  {task.status === "preparing" ? t("preparing") : t("queued")}
                </span>
              ) : null}
              {task.status === "paused" ? (
                <span className="text-muted">{t("paused")}</span>
              ) : null}
              {task.status === "cancelled" ? (
                <span className="text-muted">{t("cancelled")}</span>
              ) : null}
              {task.status === "skipped" ? (
                <span className="text-muted">{t("skipped")}</span>
              ) : null}
            </div>
          )}

          {task.status === "failed" && task.technicalDetails ? (
            <button
              type="button"
              className="mt-1 text-xs text-muted underline"
              onClick={(event) => {
                event.stopPropagation();
                setDetails((open) => !open);
              }}
            >
              {details ? t("hideDetails") : t("viewDetails")}
            </button>
          ) : null}
          {details && task.technicalDetails ? (
            <pre
              className="mt-2 max-h-32 overflow-auto rounded bg-bg p-2 text-[11px] text-muted"
              onClick={(event) => event.stopPropagation()}
            >
              {task.technicalDetails}
            </pre>
          ) : null}
        </div>
      </div>
      {linkMenu ? (
        <VideoLinkMenu
          url={task.url}
          x={linkMenu.x}
          y={linkMenu.y}
          t={t}
          onClose={() => setLinkMenu(null)}
        />
      ) : null}
    </article>
  );
}
