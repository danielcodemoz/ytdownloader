import { describe, expect, it } from "vitest";
import {
  bestAvailableLabel,
  formatBytes,
  formatDuration,
  formatEta,
  formatSpeed,
  playlistIndexLabel,
  shortToolVersion,
} from "./formatting";

describe("formatting", () => {
  it("formats durations", () => {
    expect(formatDuration(0)).toBe("0:00");
    expect(formatDuration(12)).toBe("0:12");
    expect(formatDuration(762)).toBe("12:42");
    expect(formatDuration(3723)).toBe("1:02:03");
    expect(formatDuration(null)).toBe("--:--");
  });

  it("formats bytes and speed", () => {
    expect(formatBytes(840)).toBe("840 B");
    expect(formatBytes(8400)).toBe("8.20 KB");
    expect(formatBytes(8_400_000)).toBe("8.01 MB");
    expect(formatSpeed(8_400_000)).toBe("8.01 MB/s");
  });

  it("formats ETA", () => {
    expect(formatEta(31)).toBe("00:31");
    expect(formatEta(3725)).toBe("1:02:05");
  });

  it("labels playlist indexes and qualities", () => {
    expect(playlistIndexLabel(1)).toBe("01");
    expect(bestAvailableLabel([720, 1080, 480])).toBe("1080p available");
    expect(bestAvailableLabel([2160])).toBe("2160p available");
    expect(bestAvailableLabel([])).toBeNull();
  });

  it("shortens tool version strings", () => {
    expect(
      shortToolVersion(
        "ffmpeg version 9.0-full_build-www.gyan.dev Copyright (c) 2000-2026 the FFmpeg developers",
      ),
    ).toBe("9.0");
    expect(shortToolVersion("2026.07.04")).toBe("2026.07.04");
    expect(shortToolVersion(null)).toBeNull();
  });
});
