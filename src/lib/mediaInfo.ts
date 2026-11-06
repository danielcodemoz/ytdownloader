import type { MessageKey } from "../i18n";
import type { MediaInfo } from "../types";
import { formatBytes, formatDuration } from "./formatting";

type Translate = (key: MessageKey) => string;

export function mediaInfoRows(info: MediaInfo, path: string, t: Translate): [string, string][] {
  return [
    [t("inputFile"), path],
    [t("mediaDuration"), info.duration == null ? "—" : formatDuration(info.duration)],
    [t("mediaResolution"), info.width && info.height ? `${info.width}×${info.height}` : "—"],
    [t("mediaVideoCodec"), info.codec ?? "—"],
    [t("fps"), info.fps ?? "—"],
    [t("mediaAudioCodec"), info.audioCodec ?? "—"],
    [t("mediaSampleRate"), info.sampleRate ? `${info.sampleRate} Hz` : "—"],
    [t("mediaChannels"), info.channels == null ? "—" : String(info.channels)],
    [t("mediaBitrate"), info.bitrate ? `${Math.round(Number(info.bitrate) / 1000)} kb/s` : "—"],
    [t("mediaContainer"), info.format ?? "—"],
    [t("mediaSize"), info.size == null ? "—" : formatBytes(info.size)],
  ];
}

export function formatMediaInfoTxt(info: MediaInfo, path: string, t: Translate): string {
  const rows = mediaInfoRows(info, path, t);
  const labelWidth = Math.max(...rows.map(([label]) => label.length));
  return `ytDownloader — ${t("mediaInfo")}\n\n${rows.map(([label, value]) => `${label.padEnd(labelWidth)} : ${value.replace(/[\r\n]+/g, " ")}`).join("\n")}\n`;
}
