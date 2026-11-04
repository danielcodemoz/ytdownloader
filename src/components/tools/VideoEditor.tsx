import { useEffect, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Pause, Play } from "lucide-react";
import { clampRange, formatClock, presetDimensions } from "./toolConfig";

function previewSrc(path: string): string {
  if (/^(https?|blob|data):/.test(path)) return path;
  try {
    return convertFileSrc(path);
  } catch {
    return path;
  }
}

function usePlayer(path: string) {
  const ref = useRef<HTMLVideoElement>(null);
  const [current, setCurrent] = useState(0);
  const [duration, setDuration] = useState(0);
  const [playing, setPlaying] = useState(false);
  return { ref, current, setCurrent, duration, setDuration, playing, setPlaying, src: previewSrc(path) };
}

const btn = "rounded-md border border-border bg-surface-2 px-2.5 py-1.5 text-xs hover:text-text disabled:opacity-50";

interface TrimProps {
  path: string;
  knownDuration?: number | null;
  start: number;
  end: number;
  onChange: (start: number, end: number) => void;
  labels: { setStart: string; setEnd: string; play: string; selection: string };
}

export function TrimEditor({ path, knownDuration, start, end, onChange, labels }: TrimProps) {
  const p = usePlayer(path);
  const track = useRef<HTMLDivElement>(null);
  const drag = useRef<"start" | "end" | "seek" | null>(null);
  const duration = p.duration || knownDuration || 0;

  useEffect(() => {
    // Stop preview at the out point.
    const v = p.ref.current;
    if (v && p.playing && p.current >= end) v.pause();
  }, [p.current, end, p.playing]);

  const pct = (t: number) => (duration > 0 ? `${(t / duration) * 100}%` : "0%");
  const timeAt = (clientX: number) => {
    const rect = track.current?.getBoundingClientRect();
    if (!rect || duration <= 0) return 0;
    return Math.min(duration, Math.max(0, ((clientX - rect.left) / rect.width) * duration));
  };
  const seek = (t: number) => {
    if (p.ref.current) p.ref.current.currentTime = t;
    p.setCurrent(t);
  };
  const apply = (which: "start" | "end" | "seek", t: number) => {
    if (which === "start") onChange(...clampRange(t, end, duration));
    else if (which === "end") onChange(...clampRange(start, t, duration));
    seek(t);
  };
  const onPointerDown = (e: React.PointerEvent) => {
    const target = (e.target as HTMLElement).dataset.handle as "start" | "end" | undefined;
    drag.current = target ?? "seek";
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    apply(drag.current, timeAt(e.clientX));
  };
  const onPointerMove = (e: React.PointerEvent) => {
    if (drag.current) apply(drag.current, timeAt(e.clientX));
  };
  const handleKey = (which: "start" | "end") => (e: React.KeyboardEvent) => {
    const step = e.shiftKey ? 5 : 0.5;
    const base = which === "start" ? start : end;
    if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
      e.preventDefault();
      apply(which, base + (e.key === "ArrowLeft" ? -step : step));
    }
  };
  const toggle = () => {
    const v = p.ref.current;
    if (!v) return;
    if (v.paused) {
      if (v.currentTime < start || v.currentTime >= end) v.currentTime = start;
      void v.play();
    } else v.pause();
  };

  return (
    <div className="space-y-2">
      <video
        ref={p.ref}
        src={p.src}
        className="aspect-video w-full rounded-lg bg-black object-contain"
        preload="metadata"
        onLoadedMetadata={(e) => p.setDuration(e.currentTarget.duration || 0)}
        onTimeUpdate={(e) => p.setCurrent(e.currentTarget.currentTime)}
        onPlay={() => p.setPlaying(true)}
        onPause={() => p.setPlaying(false)}
        onClick={toggle}
      />
      <div
        ref={track}
        className="relative h-10 cursor-pointer touch-none select-none rounded-md bg-surface-2"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={() => (drag.current = null)}
        onPointerCancel={() => (drag.current = null)}
      >
        <div
          className="pointer-events-none absolute inset-y-0 rounded-md border-y-2 border-accent bg-accent/15"
          style={{ left: pct(start), width: duration > 0 ? `${((end - start) / duration) * 100}%` : "0%" }}
        />
        <div className="pointer-events-none absolute inset-y-0 w-0.5 bg-text/80" style={{ left: pct(p.current) }} />
        {(["start", "end"] as const).map((which) => (
          <button
            key={which}
            type="button"
            data-handle={which}
            aria-label={which === "start" ? labels.setStart : labels.setEnd}
            aria-valuemin={0}
            aria-valuemax={Math.round(duration)}
            aria-valuenow={Math.round(which === "start" ? start : end)}
            role="slider"
            onKeyDown={handleKey(which)}
            className="absolute inset-y-0 w-4 -translate-x-1/2 rounded-sm bg-accent shadow focus-visible:outline-2"
            style={{ left: pct(which === "start" ? start : end) }}
          />
        ))}
      </div>
      <div className="flex flex-wrap items-center gap-2 text-xs">
        <button type="button" className={btn} onClick={toggle} aria-label={labels.play}>
          {p.playing ? <Pause size={14} /> : <Play size={14} />}
        </button>
        <span className="tabular-nums text-muted">
          {formatClock(p.current)} / {formatClock(duration)}
        </span>
        <span className="flex-1" />
        <button type="button" className={btn} onClick={() => onChange(...clampRange(p.current, end, duration))}>
          {labels.setStart}
        </button>
        <button type="button" className={btn} onClick={() => onChange(...clampRange(start, p.current, duration))}>
          {labels.setEnd}
        </button>
      </div>
      <p className="text-xs text-muted">
        {labels.selection}: <span className="tabular-nums text-text">{formatClock(start)} – {formatClock(end)}</span> ({formatClock(Math.max(0, end - start))})
      </p>
    </div>
  );
}

interface ResizeProps {
  path: string;
  srcWidth?: number | null;
  srcHeight?: number | null;
  width: string;
  height: string;
  onChange: (width: string, height: string) => void;
  customLabel: string;
}

const PRESETS = [1080, 720, 480, 360];

export function ResizePreview({ path, srcWidth, srcHeight, width, height, onChange, customLabel }: ResizeProps) {
  const p = usePlayer(path);
  const [natural, setNatural] = useState<{ w: number; h: number } | null>(null);
  const w = srcWidth || natural?.w || 0;
  const h = srcHeight || natural?.h || 0;
  const active = PRESETS.find((target) => {
    const d = presetDimensions(w, h, target);
    return String(d.width) === width && String(d.height) === height;
  });
  return (
    <div className="space-y-2">
      <video
        ref={p.ref}
        src={p.src}
        className="aspect-video w-full rounded-lg bg-black object-contain"
        preload="metadata"
        controls
        onLoadedMetadata={(e) => setNatural({ w: e.currentTarget.videoWidth, h: e.currentTarget.videoHeight })}
      />
      <div className="flex flex-wrap gap-1.5" role="group">
        {PRESETS.map((target) => {
          const d = presetDimensions(w, h, target);
          const on = active === target;
          return (
            <button
              key={target}
              type="button"
              aria-pressed={on}
              onClick={() => onChange(String(d.width), String(d.height))}
              className={`rounded-md border px-3 py-1.5 text-xs ${on ? "border-accent bg-accent/15 text-text" : "border-border bg-surface-2 text-muted hover:text-text"}`}
            >
              {target}p
            </button>
          );
        })}
        <span className={`rounded-md border px-3 py-1.5 text-xs ${active ? "border-transparent text-muted" : "border-accent text-text"}`}>{customLabel}</span>
      </div>
      <p className="text-xs text-muted tabular-nums">
        {w && h ? `${w}×${h}` : "—"} → <span className="text-text">{width}×{height}</span>
      </p>
    </div>
  );
}
