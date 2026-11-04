import { describe, expect, it } from "vitest";
import { folderOf, outputFormats, parseTime } from "./toolConfig";

describe("tool helpers", () => {
  it("parses times", () => {
    expect(parseTime("90")).toBe(90);
    expect(parseTime("1:30")).toBe(90);
    expect(parseTime("01:00:05")).toBe(3605);
    expect(parseTime("1.5")).toBe(1.5);
    expect(parseTime("abc")).toBeNull();
    expect(parseTime("")).toBeNull();
  });
  it("offers output formats per tool", () => {
    expect(outputFormats("gif", "a.mp4")).toEqual(["gif"]);
    expect(outputFormats("trim", "C:\\a\\song.mp3")).toEqual(["mp3"]);
    expect(outputFormats("extractAudio", "a.mp4")[0]).toBe("mp3");
  });
  it("finds the folder of windows and unix paths", () => {
    expect(folderOf("D:\\Videos\\a.mp4")).toBe("D:\\Videos");
    expect(folderOf("/home/a/b.mp4")).toBe("/home/a");
  });
});

import { clampRange, formatClock, presetDimensions, supportsBatch } from "./toolConfig";
describe("editor helpers", () => {
  it("keeps aspect for presets", () => {
    expect(presetDimensions(1920, 1080, 720)).toEqual({ width: 1280, height: 720 });
    expect(presetDimensions(1080, 1920, 720)).toEqual({ width: 720, height: 1280 });
  });
  it("clamps ranges", () => {
    expect(clampRange(-5, 200, 100)).toEqual([0, 100]);
    expect(clampRange(50, 40, 100)).toEqual([50, 50.1]);
  });
  it("formats clock and batch tools", () => {
    expect(formatClock(83.5)).toBe("1:23.5");
    expect(supportsBatch("compress")).toBe(true);
    expect(supportsBatch("trim")).toBe(false);
  });
});
