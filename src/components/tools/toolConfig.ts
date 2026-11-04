import type { ToolId } from "../../types";

export type ToolKey = ToolId | "info";

export const VIDEO_INPUT = ["mp4", "mkv", "webm", "mov", "avi", "m4v", "flv", "wmv", "ts"];
export const AUDIO_INPUT = ["mp3", "m4a", "wav", "opus", "ogg", "flac", "aac", "wma"];

/** Output formats offered per tool; the first one is the default. */
export function outputFormats(tool: ToolKey, inputPath: string): string[] {
  const ext = inputPath.split(".").pop()?.toLowerCase() ?? "";
  const audioInput = AUDIO_INPUT.includes(ext);
  switch (tool) {
    case "gif":
      return ["gif"];
    case "extractAudio":
    case "convertAudio":
      return ["mp3", "m4a", "wav", "opus", "flac"];
    case "convertVideo":
      return ["mp4", "mkv", "webm", "mov"];
    case "trim":
      return audioInput ? [ext === "aac" || ext === "wma" ? "m4a" : ext] : ["mp4", "mkv", "webm", "mov"];
    case "info":
      return [];
    default:
      return ["mp4", "mkv", "webm", "mov"];
  }
}

export function inputExtensions(tool: ToolKey): string[] {
  if (tool === "convertAudio") return [...AUDIO_INPUT, ...VIDEO_INPUT];
  if (tool === "trim" || tool === "info" || tool === "extractAudio") return [...VIDEO_INPUT, ...AUDIO_INPUT];
  return VIDEO_INPUT;
}

/** "1:23", "01:02:03" or "83.5" -> seconds. */
export function parseTime(value: string): number | null {
  const text = value.trim();
  if (!text) return null;
  const parts = text.split(":");
  if (parts.length > 3 || parts.some((part) => part.trim() === "" || Number.isNaN(Number(part)))) {
    return null;
  }
  const seconds = parts.reduce((total, part) => total * 60 + Number(part), 0);
  return seconds >= 0 ? seconds : null;
}

export function folderOf(path: string): string {
  const index = Math.max(path.lastIndexOf("\\"), path.lastIndexOf("/"));
  return index > 0 ? path.slice(0, index) : path;
}

/** Tools that accept several files and process them one after another. */
export const BATCH_TOOLS: ToolKey[] = ["convertVideo", "compress", "extractAudio", "convertAudio", "resize", "removeAudio"];

export function supportsBatch(tool: ToolKey): boolean {
  return BATCH_TOOLS.includes(tool);
}

/** Output size for a resolution preset, keeping aspect ratio and even numbers. */
export function presetDimensions(srcW: number, srcH: number, target: number): { width: number; height: number } {
  if (!(srcW > 0) || !(srcH > 0)) return { width: Math.round((target * 16) / 9 / 2) * 2, height: target };
  const even = (n: number) => Math.max(2, Math.round(n / 2) * 2);
  if (srcW >= srcH) return { width: even((srcW * target) / srcH), height: even(target) };
  return { width: even(target), height: even((srcH * target) / srcW) };
}

/** Keep a trim range valid: 0 <= start < end <= duration, at least `gap` apart. */
export function clampRange(start: number, end: number, duration: number, gap = 0.1): [number, number] {
  const d = Math.max(0, duration);
  let s = Math.min(Math.max(0, start), Math.max(0, d - gap));
  let e = Math.min(Math.max(end, s + gap), d);
  if (e - s < gap) s = Math.max(0, e - gap);
  return [Number(s.toFixed(2)), Number(e.toFixed(2))];
}

/** Seconds -> "m:ss.s" or "h:mm:ss.s" (parseTime reads both). */
export function formatClock(seconds: number): string {
  const total = Math.max(0, seconds);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const sec = s.toFixed(1).padStart(4, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${sec}` : `${m}:${sec}`;
}
