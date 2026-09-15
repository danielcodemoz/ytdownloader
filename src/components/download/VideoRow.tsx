import { AlertTriangle, GripVertical } from "lucide-react";
import type { VideoItem } from "../../types";
import {
  bestAvailableLabel,
  formatDuration,
  playlistIndexLabel,
} from "../../lib/formatting";
import { thumbnailFromId } from "../../lib/validation";
import type { MessageKey } from "../../i18n";

interface VideoRowProps {
  video: VideoItem;
  onToggle: (video: VideoItem) => void;
  onAudioChange?: (id: string, code: string | null) => void;
  dragging?: boolean;
  reorderId?: string;
  onHandlePointerDown?: (event: React.PointerEvent) => void;
  t: (key: MessageKey) => string;
}

export function VideoRow({
  video,
  onToggle,
  onAudioChange,
  dragging,
  reorderId,
  onHandlePointerDown,
  t,
}: VideoRowProps) {
  const thumb = video.thumbnail || thumbnailFromId(video.id);
  const quality = bestAvailableLabel(video.availableQualities);
  const disabled = !video.available;
  const audioTracks = video.audioLanguages ?? [];
  const showAudio = !disabled && audioTracks.length > 1;

  return (
    <div
      data-reorder-id={reorderId ?? video.id}
      className={`flex cursor-pointer items-center gap-3 rounded-lg px-2 py-2 hover:bg-surface-2 ${
        disabled ? "cursor-not-allowed opacity-60" : ""
      } ${dragging ? "opacity-50" : ""}`}
    >
      <span
        className={`shrink-0 touch-none text-muted ${
          disabled ? "cursor-not-allowed" : dragging ? "cursor-grabbing" : "cursor-grab"
        }`}
        title={t("dragToReorder")}
        aria-label={t("dragToReorder")}
        onPointerDown={(event) => {
          if (disabled) return;
          onHandlePointerDown?.(event);
        }}
      >
        <GripVertical size={16} />
      </span>
      <input
        type="checkbox"
        checked={video.selected && video.available}
        disabled={disabled}
        onChange={() => onToggle(video)}
        onClick={(event) => event.stopPropagation()}
        className="h-4 w-4 accent-accent"
      />
      <img
        src={thumb}
        alt=""
        draggable={false}
        loading="lazy"
        className="pointer-events-none h-12 w-[84px] rounded object-cover bg-surface-2"
      />
      {video.playlistIndex != null ? (
        <span className="w-7 shrink-0 text-xs text-muted">
          {playlistIndexLabel(video.playlistIndex)}
        </span>
      ) : null}
      <div className="min-w-0 flex-1">
        <div className="truncate text-sm">{video.title}</div>
        <div className="truncate text-xs text-muted">
          {disabled
            ? video.unavailableReason || t("videoUnavailable")
            : [video.uploader, quality].filter(Boolean).join(" · ")}
        </div>
      </div>
      {showAudio ? (
        <label
          className="flex shrink-0 flex-col gap-0.5 text-[10px] text-muted"
          onMouseDown={(event) => event.stopPropagation()}
          onClick={(event) => event.stopPropagation()}
        >
          {t("audioLanguage")}
          <select
            aria-label={t("audioLanguage")}
            value={video.selectedAudio ?? ""}
            onChange={(event) =>
              onAudioChange?.(video.id, event.target.value || null)
            }
            className="h-8 max-w-36 rounded-md border border-border bg-surface-2 px-1.5 text-xs text-text"
          >
            <option value="">{t("audioDefault")}</option>
            {audioTracks.map((track) => (
              <option key={track.code} value={track.code}>
                {track.name}
              </option>
            ))}
          </select>
        </label>
      ) : null}
      {disabled ? (
        <AlertTriangle size={16} className="text-warning" />
      ) : (
        <span className="shrink-0 text-xs text-muted">
          {formatDuration(video.duration)}
        </span>
      )}
    </div>
  );
}
