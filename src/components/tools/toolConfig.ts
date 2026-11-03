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
