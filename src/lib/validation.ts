import { isBlockedUrl, isSupportedUrl } from "./sites";

export const YOUTUBE_HOSTS = new Set([
  "youtube.com",
  "www.youtube.com",
  "m.youtube.com",
  "music.youtube.com",
  "youtu.be",
  "www.youtu.be",
]);

const URL_TOKEN =
  /https?:\/\/[^\s,]+/gi;

export type ParsedInput = {
  urls: string[];
  invalid: string[];
  queries: string[];
};

export function isYouTubeHost(hostname: string): boolean {
  return YOUTUBE_HOSTS.has(hostname.toLowerCase().replace(/\.$/, ""));
}

export function isYouTubeUrl(value: string): boolean {
  const parsed = tryParseUrl(value);
  if (!parsed) return false;
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") return false;
  return isYouTubeHost(parsed.hostname);
}

export function isEnumerablePlaylistId(list: string | null | undefined): boolean {
  if (!list) return false;
  const id = list.trim();
  if (!id) return false;
  const upper = id.toUpperCase();
  if (
    upper === "WL" ||
    upper === "LL" ||
    upper.startsWith("RD") ||
    upper.startsWith("UL") ||
    upper.startsWith("TL")
  ) {
    return false;
  }
  return (
    upper.startsWith("PL") ||
    upper.startsWith("UU") ||
    upper.startsWith("FL") ||
    upper.startsWith("OLAK")
  );
}

export function playlistWatchUrl(value: string): string | null {
  const parsed = tryParseUrl(value.trim());
  if (!parsed || !isYouTubeUrl(value.trim())) return null;
  const path = parsed.pathname.toLowerCase();
  if (path.includes("/watch_videos")) {
    const ids = videoIdsFromWatchVideosUrl(value.trim());
    if (ids.length >= 1) {
      return `https://www.youtube.com/watch_videos?video_ids=${ids.join(",")}`;
    }
  }
  const list = parsed.searchParams.get("list");
  if (path.includes("/playlist") && list) {
    return `https://www.youtube.com/playlist?list=${list}`;
  }
  if (isEnumerablePlaylistId(list) && list) {
    return `https://www.youtube.com/playlist?list=${list}`;
  }
  if (isPlaylistUrl(value.trim())) return value.trim();
  return null;
}

export function isChannelUrl(value: string): boolean {
  const parsed = tryParseUrl(value);
  if (!parsed || !isYouTubeUrl(value)) return false;
  const parts = parsed.pathname.split("/").filter(Boolean);
  const head = parts[0]?.toLowerCase() ?? "";
  return (
    head.startsWith("@") ||
    head === "channel" ||
    head === "c" ||
    head === "user"
  );
}

/** Channel links are stored as the uploads tab so only new videos are listed. */
export function channelWatchUrl(value: string): string | null {
  const parsed = tryParseUrl(value.trim());
  if (!parsed || !isChannelUrl(value.trim())) return null;
  const parts = parsed.pathname.split("/").filter(Boolean);
  const head = parts[0] ?? "";
  if (head.startsWith("@")) {
    return `https://www.youtube.com/${head}/videos`;
  }
  if (parts.length >= 2 && ["channel", "c", "user"].includes(head.toLowerCase())) {
    return `https://www.youtube.com/${head.toLowerCase()}/${parts[1]}/videos`;
  }
  return null;
}

export function watchableUrl(value: string): string | null {
  return channelWatchUrl(value) || playlistWatchUrl(value);
}

export function isPlaylistUrl(value: string): boolean {
  const parsed = tryParseUrl(value);
  if (!parsed || !isYouTubeUrl(value)) return false;
  const path = parsed.pathname.toLowerCase();
  if (path.includes("/playlist") || path.includes("/watch_videos")) return true;
  if (
    path.includes("/channel/") ||
    path.includes("/c/") ||
    path.includes("/user/") ||
    path.startsWith("/@")
  ) {
    return true;
  }
  return isEnumerablePlaylistId(parsed.searchParams.get("list"));
}

export function videoIdsFromWatchVideosUrl(value: string): string[] {
  const parsed = tryParseUrl(value);
  if (!parsed) return [];
  const path = parsed.pathname.toLowerCase();
  if (!path.includes("/watch_videos")) return [];
  const raw = parsed.searchParams.get("video_ids") ?? "";
  const ids: string[] = [];
  const seen = new Set<string>();
  for (const token of raw.split(",")) {
    const id = token.trim();
    if (!id || seen.has(id)) continue;
    seen.add(id);
    ids.push(id);
    if (ids.length >= WATCH_VIDEOS_LIMIT) break;
  }
  return ids;
}

export function isVideoUrl(value: string): boolean {
  if (!isYouTubeUrl(value)) return false;
  return !isPlaylistUrl(value);
}

export function tryParseUrl(value: string): URL | null {
  const trimmed = value.trim();
  if (!trimmed) return null;
  try {
    return new URL(trimmed);
  } catch {
    return null;
  }
}

export function extractUrls(text: string): string[] {
  const matches = text.match(URL_TOKEN) ?? [];
  return matches.map((item) => item.replace(/[)\].,;]+$/g, ""));
}

export function parseInput(text: string): ParsedInput {
  const urls: string[] = [];
  const invalid: string[] = [];
  const queries: string[] = [];
  const seen = new Set<string>();

  const lines = text.split(/\r?\n/);
  for (const line of lines) {
    const trimmed = line.trim();
    if (!trimmed) continue;

    const found = extractUrls(trimmed);
    if (found.length > 0) {
      for (const raw of found) {
        classifyToken(raw, urls, invalid, queries, seen);
      }
      const remainder = trimmed
        .replace(URL_TOKEN, " ")
        .split(/[,\s]+/)
        .map((part) => part.trim())
        .filter(Boolean);
      for (const token of remainder) {
        classifyToken(token, urls, invalid, queries, seen);
      }
      continue;
    }

    const parts = trimmed
      .split(/[,\s]+/)
      .map((part) => part.trim())
      .filter(Boolean);
    if (parts.length > 1 && parts.every((part) => part.startsWith("http"))) {
      for (const token of parts) {
        classifyToken(token, urls, invalid, queries, seen);
      }
      continue;
    }

    classifyToken(trimmed, urls, invalid, queries, seen);
  }

  return { urls, invalid, queries };
}

function classifyToken(
  token: string,
  urls: string[],
  invalid: string[],
  queries: string[],
  seen: Set<string>,
) {
  if (!token) return;
  if (looksLikeUrl(token)) {
    if (isBlockedUrl(token) || !isSupportedUrl(token)) {
      if (!seen.has(token)) {
        seen.add(token);
        invalid.push(token);
      }
      return;
    }
    if (!isYouTubeUrl(token)) {
      const key = token.trim();
      if (seen.has(key)) return;
      seen.add(key);
      urls.push(key);
      return;
    }
    const canonical = playlistWatchUrl(token) || token;
    const key = normalizeUrlKey(canonical);
    if (seen.has(key)) return;
    seen.add(key);
    urls.push(canonical);
    return;
  }
  if (!seen.has(token)) {
    seen.add(token);
    queries.push(token);
  }
}

export function looksLikeUrl(value: string): boolean {
  return /^https?:\/\//i.test(value.trim());
}

export function normalizeUrlKey(value: string): string {
  const parsed = tryParseUrl(value);
  if (!parsed) return value.trim();
  const host = parsed.hostname.toLowerCase().replace(/^www\./, "");
  const watchVideos = videoIdsFromWatchVideosUrl(value);
  if (watchVideos.length) return `watch_videos:${watchVideos.join(",")}`;
  const list = parsed.searchParams.get("list");
  if (isEnumerablePlaylistId(list) && list) return `playlist:${list}`;
  if (parsed.pathname.toLowerCase().includes("/playlist") && list) {
    return `playlist:${list}`;
  }
  const id = extractVideoId(parsed);
  if (id) return `video:${id}`;
  if (isPlaylistUrl(value) && list) return `playlist:${list}`;
  parsed.hash = "";
  parsed.hostname = host;
  return parsed.toString();
}

export function extractVideoId(url: URL): string | null {
  const host = url.hostname.toLowerCase().replace(/^www\./, "");
  if (host === "youtu.be") {
    const id = url.pathname.split("/").filter(Boolean)[0];
    return id || null;
  }
  const parts = url.pathname.split("/").filter(Boolean);
  if (parts[0] === "watch_videos") return null;
  if (parts[0] === "watch") return url.searchParams.get("v");
  if (parts[0] === "shorts" || parts[0] === "embed" || parts[0] === "live") {
    return parts[1] || null;
  }
  return url.searchParams.get("v");
}

export const WATCH_VIDEOS_LIMIT = 50;

export function buildWatchVideosUrl(ids: string[]): string | null {
  const unique: string[] = [];
  const seen = new Set<string>();
  for (const raw of ids) {
    const id = raw.trim();
    if (!id || seen.has(id)) continue;
    seen.add(id);
    unique.push(id);
    if (unique.length >= WATCH_VIDEOS_LIMIT) break;
  }
  if (unique.length < 2) return null;
  return `https://www.youtube.com/watch_videos?video_ids=${unique.join(",")}`;
}

export function videoIdsFromUrls(urls: string[]): string[] {
  const ids: string[] = [];
  const seen = new Set<string>();
  for (const url of urls) {
    const parsed = tryParseUrl(url);
    if (!parsed || isPlaylistUrl(url)) continue;
    const id = extractVideoId(parsed);
    if (!id || seen.has(id)) continue;
    seen.add(id);
    ids.push(id);
  }
  return ids;
}

export function thumbnailFromId(videoId: string): string {
  return `https://i.ytimg.com/vi/${videoId}/mqdefault.jpg`;
}

export function mergeClipboardUrls(current: string, incoming: string[]): string {
  const lines = current
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean);
  const keys = new Set(
    lines.map((line) => (isYouTubeUrl(line) ? normalizeUrlKey(line) : line)),
  );
  const next = [...lines];
  for (const url of incoming) {
    const cleaned = url.trim();
    if (!cleaned || !isSupportedUrl(cleaned)) continue;
    const key = isYouTubeUrl(cleaned) ? normalizeUrlKey(cleaned) : cleaned;
    if (keys.has(key)) continue;
    keys.add(key);
    next.push(cleaned);
  }
  return next.join("\n");
}
