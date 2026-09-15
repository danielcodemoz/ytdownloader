import type { QualityOption } from "../types";

export function formatDuration(seconds: number | null | undefined): string {
  if (seconds == null || !Number.isFinite(seconds) || seconds < 0) return "--:--";
  const total = Math.floor(seconds);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const secs = total % 60;
  if (hours > 0) {
    return `${hours}:${String(minutes).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
  }
  return `${minutes}:${String(secs).padStart(2, "0")}`;
}

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes == null || bytes < 0) return "—";
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const digits = value >= 100 ? 0 : value >= 10 ? 1 : 2;
  return `${value.toFixed(digits)} ${units[unit]}`;
}

export function formatSpeed(bytesPerSecond: number | null | undefined): string {
  if (bytesPerSecond == null || bytesPerSecond <= 0) return "—";
  return `${formatBytes(bytesPerSecond)}/s`;
}

export function formatEta(seconds: number | null | undefined): string {
  if (seconds == null || !Number.isFinite(seconds) || seconds < 0) return "--:--";
  const total = Math.floor(seconds);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const secs = total % 60;
  if (hours > 0) {
    return `${hours}:${String(minutes).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
  }
  return `${String(minutes).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
}

export function qualityLabel(quality: QualityOption): string {
  if (quality === "best") return "Best";
  return `${quality}p`;
}

export function bestAvailableLabel(heights: number[]): string | null {
  if (!heights.length) return null;
  const max = Math.max(...heights);
  if (max >= 2160) return "2160p available";
  if (max >= 1440) return "1440p available";
  if (max >= 1080) return "1080p available";
  if (max >= 720) return "720p available";
  if (max >= 480) return "480p available";
  if (max >= 360) return "360p available";
  return `${max}p available`;
}

export function playlistIndexLabel(index: number | null): string {
  if (index == null) return "";
  return String(index).padStart(2, "0");
}

export function shortToolVersion(raw: string | null | undefined): string | null {
  if (!raw) return null;
  const trimmed = raw.trim();
  if (!trimmed) return null;
  const numbered = trimmed.match(/version\s+(\d+(?:\.\d+)*)/i);
  if (numbered) return numbered[1];
  const dated = trimmed.match(/^(\d{4}\.\d{2}\.\d{2})/);
  if (dated) return dated[1];
  return trimmed.split(/\s+/)[0] || trimmed;
}
