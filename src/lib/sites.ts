export type SiteId = "youtube" | "vimeo" | "tiktok" | "x" | "instagram" | "facebook";

export const SITE_LABELS: Record<SiteId, string> = {
  youtube: "YouTube",
  vimeo: "Vimeo",
  tiktok: "TikTok",
  x: "X",
  instagram: "Instagram",
  facebook: "Facebook",
};

const SITE_HOSTS: Array<[SiteId, string[]]> = [
  ["youtube", ["youtube.com", "youtu.be"]],
  ["vimeo", ["vimeo.com"]],
  ["tiktok", ["tiktok.com"]],
  ["x", ["x.com", "twitter.com"]],
  ["instagram", ["instagram.com"]],
  ["facebook", ["facebook.com", "fb.watch", "fb.com"]],
];

/** Paid courses and DRM-first platforms are refused on purpose. */
const BLOCKED_HOSTS = [
  "hotmart.com",
  "udemy.com",
  "kiwify.com.br",
  "kiwify.com",
  "coursera.org",
  "skillshare.com",
  "domestika.org",
  "teachable.com",
  "thinkific.com",
  "kajabi.com",
  "netflix.com",
  "disneyplus.com",
  "primevideo.com",
  "max.com",
  "hulu.com",
  "spotify.com",
];

function hostOf(value: string): string | null {
  try {
    const url = new URL(value.trim());
    if (url.protocol !== "https:" && url.protocol !== "http:") return null;
    return url.hostname.toLowerCase().replace(/\.$/, "");
  } catch {
    return null;
  }
}

function matches(host: string, suffix: string): boolean {
  return host === suffix || host.endsWith(`.${suffix}`);
}

export function detectSite(value: string): SiteId | null {
  const host = hostOf(value);
  if (!host) return null;
  for (const [site, hosts] of SITE_HOSTS) {
    if (hosts.some((suffix) => matches(host, suffix))) return site;
  }
  return null;
}

export function isBlockedUrl(value: string): boolean {
  const host = hostOf(value);
  return !!host && BLOCKED_HOSTS.some((suffix) => matches(host, suffix));
}

export function isSupportedUrl(value: string): boolean {
  return !isBlockedUrl(value) && detectSite(value) !== null;
}

/** Sites found in free text, in order, without duplicates. */
export function sitesInText(text: string): SiteId[] {
  const found: SiteId[] = [];
  for (const token of text.split(/\s+/)) {
    const site = detectSite(token.replace(/[)\].,;]+$/g, ""));
    if (site && !found.includes(site)) found.push(site);
  }
  return found;
}
