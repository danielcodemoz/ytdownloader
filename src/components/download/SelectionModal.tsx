import { useMemo, useRef, useState } from "react";
import { CalendarClock, CheckSquare, FileDown, Link2, Repeat2, Square } from "lucide-react";
import type { MediaFormat, QualityOption, VideoItem } from "../../types";
import { usePointerReorder } from "../../hooks/usePointerReorder";
import { Modal } from "../common/Modal";
import { Select } from "../common/Controls";
import { VideoRow } from "./VideoRow";
import type { MessageKey } from "../../i18n";

interface SelectionModalProps {
  videos: VideoItem[];
  format: MediaFormat;
  quality: QualityOption;
  onFormatChange: (format: MediaFormat) => void;
  onQualityChange: (quality: QualityOption) => void;
  onToggle: (video: VideoItem) => void;
  onSelectAll: () => void;
  onClearAll: () => void;
  onInvert: () => void;
  onReorder: (ids: string[]) => void;
  onAudioChange: (id: string, code: string | null) => void;
  onCreatePlaylistLink?: () => void;
  playlistLinkHint?: string | null;
  onDownload: () => void;
  onSchedule: (startsAt: string) => void;
  onExportLinks: () => void;
  exportHint?: string | null;
  scheduleError?: string | null;
  onClose: () => void;
  watchingIds?: string[];
  onWatchPlaylist?: (playlistId: string) => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

const ROW_HEIGHT = 72;

function rowKey(video: VideoItem): string {
  return `${video.playlistId ?? ""}::${video.id}::${video.playlistIndex ?? ""}`;
}

function defaultScheduleLocal(): string {
  const date = new Date(Date.now() + 60 * 60 * 1000);
  date.setSeconds(0, 0);
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

function groupVideos(videos: VideoItem[]) {
  const groups: { id: string | null; title: string | null; videos: VideoItem[] }[] = [];
  const index = new Map<string, number>();
  for (const video of videos) {
    const key = video.playlistId || video.playlistTitle || "";
    if (!key) {
      const standalone = groups.find((group) => !group.id && !group.title);
      if (standalone) standalone.videos.push(video);
      else groups.push({ id: null, title: null, videos: [video] });
      continue;
    }
    const existing = index.get(key);
    if (existing != null) {
      groups[existing].videos.push(video);
    } else {
      index.set(key, groups.length);
      groups.push({
        id: video.playlistId,
        title: video.playlistTitle,
        videos: [video],
      });
    }
  }
  return groups;
}

export function SelectionModal({
  videos,
  format,
  quality,
  onFormatChange,
  onQualityChange,
  onToggle,
  onSelectAll,
  onClearAll,
  onInvert,
  onReorder,
  onAudioChange,
  onCreatePlaylistLink,
  playlistLinkHint,
  onDownload,
  onSchedule,
  onExportLinks,
  exportHint,
  scheduleError,
  onClose,
  watchingIds = [],
  onWatchPlaylist,
  t,
}: SelectionModalProps) {
  const selected = videos.filter((video) => video.selected && video.available);
  const groups = useMemo(() => groupVideos(videos), [videos]);
  const playlistCount = groups.filter((group) => group.id || group.title).length;
  const [scrollTop, setScrollTop] = useState(0);
  const [scheduleAt, setScheduleAt] = useState(defaultScheduleLocal);
  const { dragId, startDrag } = usePointerReorder(videos.map(rowKey), onReorder);
  const scrollerRef = useRef<HTMLDivElement>(null);
  const useVirtual = videos.length > 80 && playlistCount <= 1;
  const canJoin = selected.length >= 2;
  const visible = useMemo(() => {
    if (!useVirtual) return videos;
    const start = Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - 4);
    const count = Math.ceil(480 / ROW_HEIGHT) + 8;
    return videos.slice(start, start + count).map((video, index) => ({
      video,
      offset: (start + index) * ROW_HEIGHT,
    }));
  }, [videos, scrollTop, useVirtual]);

  return (
    <Modal
      title={t("download")}
      onClose={onClose}
      widthClass="w-[880px]"
      bodyClassName="flex min-h-0 flex-1 flex-col overflow-hidden px-5 py-4"
      footer={
        <div className="flex flex-col gap-4">
          <div className="flex flex-wrap items-end justify-between gap-4">
            <label className="flex flex-col gap-1 text-xs text-muted">
              {t("format")}
              <Select
                label={t("format")}
                value={format}
                className="min-w-44"
                onChange={(value) => onFormatChange(value as MediaFormat)}
              >
                <option value="mp4">{t("mp4")}</option>
                <option value="mp3">{t("mp3")}</option>
              </Select>
            </label>
            {format === "mp4" ? (
              <>
                <label className="flex flex-col gap-1 text-xs text-muted">
                  {t("quality")}
                  <Select
                    label={t("quality")}
                    value={quality}
                    className="min-w-40"
                    onChange={(value) => onQualityChange(value as QualityOption)}
                  >
                    <option value="best">{t("qualityBest")}</option>
                    <option value="2160">{t("quality2160")}</option>
                    <option value="1440">{t("quality1440")}</option>
                    <option value="1080">{t("quality1080")}</option>
                    <option value="720">{t("quality720")}</option>
                    <option value="480">{t("quality480")}</option>
                    <option value="360">{t("quality360")}</option>
                  </Select>
                </label>
                <p className="max-w-xs text-xs text-muted">{t("qualityFallback")}</p>
              </>
            ) : (
              <p className="max-w-xs text-xs text-muted">{t("mp3")}</p>
            )}
          </div>
          <div className="flex flex-wrap items-end justify-between gap-3">
            <label className="flex flex-col gap-1 text-xs text-muted">
              {t("scheduleFor")}
              <input
                type="datetime-local"
                value={scheduleAt}
                onChange={(event) => setScheduleAt(event.target.value)}
                className="h-10 rounded-lg border border-border bg-surface-2 px-3 text-sm text-text"
              />
            </label>
            <div className="flex flex-wrap justify-end gap-2">
              <button
                type="button"
                onClick={onExportLinks}
                disabled={selected.length === 0}
                className="inline-flex h-10 items-center gap-1.5 rounded-lg border border-border px-3 text-sm disabled:opacity-40"
              >
                <FileDown size={15} />
                {t("exportLinks")}
              </button>
              <button
                type="button"
                onClick={onClose}
                className="h-10 rounded-lg border border-border px-4 text-sm"
              >
                {t("cancel")}
              </button>
              <button
                type="button"
                onClick={() => onSchedule(scheduleAt)}
                disabled={selected.length === 0}
                className="inline-flex h-10 items-center gap-1.5 rounded-lg border border-border px-4 text-sm disabled:opacity-40"
              >
                <CalendarClock size={15} />
                {t("scheduleSave", { n: selected.length })}
              </button>
              <button
                type="button"
                onClick={onDownload}
                disabled={selected.length === 0}
                className="h-10 rounded-lg bg-text px-5 text-sm font-medium text-bg disabled:opacity-40"
              >
                {t("downloadN", { n: selected.length })}
              </button>
            </div>
          </div>
          {scheduleError ? (
            <p className="text-xs text-danger">{scheduleError}</p>
          ) : null}
          {exportHint ? <p className="text-xs text-muted">{exportHint}</p> : null}
        </div>
      }
    >
      <div className="mb-4 flex shrink-0 flex-wrap items-center justify-between gap-3">
        <div>
          <div className="text-sm text-muted">
            {t("videosSelected", { n: selected.length })}
            {playlistCount > 0
              ? ` · ${t("playlistVideos", { n: videos.length })}`
              : null}
          </div>
          {playlistLinkHint ? (
            <div className="mt-1 text-xs text-muted">{playlistLinkHint}</div>
          ) : null}
        </div>
        <div className="flex flex-wrap gap-2">
          {onCreatePlaylistLink ? (
            <button
              type="button"
              className="inline-flex items-center gap-1.5 rounded-md border border-border bg-surface-2 px-2.5 py-1.5 text-xs hover:bg-surface disabled:opacity-40"
              disabled={!canJoin}
              onClick={onCreatePlaylistLink}
            >
              <Link2 size={14} />
              {t("createPlaylistLink")}
            </button>
          ) : null}
          <button
            type="button"
            className="inline-flex items-center gap-1.5 rounded-md border border-border bg-surface-2 px-2.5 py-1.5 text-xs hover:bg-surface"
            onClick={onSelectAll}
          >
            <CheckSquare size={14} />
            {t("selectAll")}
          </button>
          <button
            type="button"
            className="inline-flex items-center gap-1.5 rounded-md border border-border bg-surface-2 px-2.5 py-1.5 text-xs hover:bg-surface"
            onClick={onClearAll}
          >
            <Square size={14} />
            {t("clearAll")}
          </button>
          <button
            type="button"
            className="inline-flex items-center gap-1.5 rounded-md border border-border bg-surface-2 px-2.5 py-1.5 text-xs hover:bg-surface"
            onClick={onInvert}
          >
            <Repeat2 size={14} />
            {t("invertSelection")}
          </button>
        </div>
      </div>
      {useVirtual ? (
        <div
          ref={scrollerRef}
          className="relative min-h-0 flex-1 overflow-y-auto"
          onScroll={(event) => setScrollTop(event.currentTarget.scrollTop)}
        >
          <div style={{ height: videos.length * ROW_HEIGHT }}>
            {(
              visible as {
                video: VideoItem;
                offset: number;
              }[]
            ).map(({ video, offset }) => (
              <div
                key={rowKey(video)}
                data-reorder-id={rowKey(video)}
                className="absolute right-0 left-0"
                style={{ top: offset, height: ROW_HEIGHT }}
              >
                <VideoRow
                  video={video}
                  onToggle={onToggle}
                  onAudioChange={onAudioChange}
                  dragging={dragId === rowKey(video)}
                  onHandlePointerDown={(event) => startDrag(rowKey(video), event)}
                  t={t}
                />
              </div>
            ))}
          </div>
        </div>
      ) : (
        <div className="min-h-0 flex-1 space-y-3 overflow-y-auto">
          {groups.map((group) => (
            <section key={`${group.id ?? "loose"}-${group.title ?? "videos"}`}>
              {group.title || group.id ? (
                <div className="mb-1 flex items-center justify-between gap-2 px-1">
                  <div>
                    <div className="text-sm font-medium">
                      {group.title || t("otherVideos")}
                    </div>
                    <div className="text-xs text-muted">
                      {t("videosInPlaylist", { n: group.videos.length })}
                    </div>
                  </div>
                  {group.id && onWatchPlaylist ? (
                    <button
                      type="button"
                      className="rounded-md border border-border px-2 py-1 text-xs"
                      onClick={() => onWatchPlaylist(group.id!)}
                    >
                      {watchingIds.includes(group.id)
                        ? t("watchingPlaylist")
                        : t("watchPlaylist")}
                    </button>
                  ) : null}
                </div>
              ) : null}
              <div className="space-y-0.5">
                {group.videos.map((video) => (
                  <VideoRow
                    key={rowKey(video)}
                    video={video}
                    reorderId={rowKey(video)}
                    onToggle={onToggle}
                    onAudioChange={onAudioChange}
                    dragging={dragId === rowKey(video)}
                    onHandlePointerDown={(event) => startDrag(rowKey(video), event)}
                    t={t}
                  />
                ))}
              </div>
            </section>
          ))}
        </div>
      )}
    </Modal>
  );
}
