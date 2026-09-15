const SKIP_SIGNALS = [
  "private video",
  "video unavailable",
  "age-restricted",
  "authentication",
  "membership",
  "cancelled",
  "network connection failed",
  "ffmpeg is missing",
];

const UPDATE_SIGNALS = [
  "yt-dlp needs to be updated",
  "requested quality is unavailable",
  "the download could not be completed",
  "could not analyze",
  "não foi possível analisar",
  "could not read video information",
  "po token",
  "n challenge",
  "signature",
  "only images",
  "temporarily rejected",
  "http error 403",
];

export function shouldAutoUpdateYtdlp(error: string | null | undefined): boolean {
  const text = (error ?? "").toLowerCase();
  if (!text.trim()) return false;
  if (SKIP_SIGNALS.some((signal) => text.includes(signal))) return false;
  return UPDATE_SIGNALS.some((signal) => text.includes(signal));
}
