import { describe, expect, it } from "vitest";
import { translate } from "../i18n";
import type { MediaInfo } from "../types";
import { formatMediaInfoTxt } from "./mediaInfo";

const info: MediaInfo = {
  duration: 90, width: 1920, height: 1080, codec: "h264", audioCodec: "aac",
  fps: "30", sampleRate: "48000", channels: 2, bitrate: "1500000", format: "mp4", size: 2048,
  hasVideo: true, hasAudio: true,
};

describe("Media Info TXT export", () => {
  it.each(["en", "pt"] as const)("exports every field with aligned columns in %s", (language) => {
    const t = (key: Parameters<typeof translate>[1]) => translate(language, key);
    const text = formatMediaInfoTxt(info, "C:\\Media\\clip.mp4", t);
    const rows = text.trimEnd().split("\n").slice(2);
    expect(rows).toHaveLength(11);
    expect(new Set(rows.map((row) => row.indexOf(" : "))).size).toBe(1);
    for (const value of ["C:\\Media\\clip.mp4", "1:30", "1920×1080", "h264", "aac", "30", "48000 Hz", "2", "1500 kb/s", "mp4", "2.00 KB"]) {
      expect(text).toContain(value);
    }
  });

  it("keeps zero values and marks unavailable audio-only fields", () => {
    const text = formatMediaInfoTxt({ ...info, width: null, height: null, codec: null, duration: 0, size: 0 }, "audio.m4a", (key) => translate("en", key));
    expect(text).toContain("0:00");
    expect(text).toContain("—");
    expect(text).toContain("0 B");
  });
});
