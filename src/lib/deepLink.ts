import type { MessageKey } from "../i18n";

export type DeepLinkReason =
  | "too_long"
  | "malformed"
  | "missing_url"
  | "not_http"
  | "blocked"
  | "unsupported";

export interface DeepLinkResult {
  id: number;
  accepted: boolean;
  url?: string | null;
  reason?: DeepLinkReason | null;
}

/** Maps a backend rejection code to a PT/EN message. Unknown codes stay generic. */
export function deepLinkMessageKey(reason: DeepLinkReason | null | undefined): MessageKey {
  switch (reason) {
    case "too_long":
      return "deepLinkTooLong";
    case "missing_url":
      return "deepLinkMissing";
    case "not_http":
      return "deepLinkNotHttp";
    case "blocked":
      return "deepLinkBlocked";
    case "unsupported":
      return "deepLinkUnsupported";
    default:
      return "deepLinkMalformed";
  }
}
