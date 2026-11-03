import { describe, expect, it } from "vitest";
import { detectSite, isBlockedUrl, isSupportedUrl, sitesInText } from "./sites";
import { parseInput, mergeClipboardUrls } from "./validation";

describe("sites", () => {
  it("detects supported sites", () => {
    expect(detectSite("https://vimeo.com/76979871")).toBe("vimeo");
    expect(detectSite("https://www.tiktok.com/@a/video/1")).toBe("tiktok");
    expect(detectSite("https://twitter.com/a/status/1")).toBe("x");
    expect(detectSite("https://x.com/a/status/1")).toBe("x");
    expect(detectSite("https://www.instagram.com/reel/abc/")).toBe("instagram");
    expect(detectSite("https://fb.watch/abc/")).toBe("facebook");
    expect(detectSite("https://youtu.be/dQw4w9WgXcQ")).toBe("youtube");
  });

  it("rejects lookalikes and blocks paid courses", () => {
    expect(detectSite("https://youtube.com.evil.test/x")).toBeNull();
    expect(detectSite("https://xx.com/1")).toBeNull();
    expect(isBlockedUrl("https://www.udemy.com/course/x/")).toBe(true);
    expect(isSupportedUrl("https://app.hotmart.com/x")).toBe(false);
    expect(isSupportedUrl("https://example.com/v.mp4")).toBe(false);
  });

  it("lists sites in text", () => {
    expect(sitesInText("https://vimeo.com/1 https://youtu.be/x https://vimeo.com/2")).toEqual([
      "vimeo",
      "youtube",
    ]);
  });

  it("parseInput keeps other supported sites and drops blocked ones", () => {
    const parsed = parseInput(
      "https://vimeo.com/1\nhttps://www.udemy.com/course/x\nhttps://www.tiktok.com/@a/video/2",
    );
    expect(parsed.urls).toEqual([
      "https://vimeo.com/1",
      "https://www.tiktok.com/@a/video/2",
    ]);
    expect(parsed.invalid).toEqual(["https://www.udemy.com/course/x"]);
  });

  it("clipboard merge accepts other sites", () => {
    expect(mergeClipboardUrls("", ["https://x.com/a/status/1", "https://example.com"])).toBe(
      "https://x.com/a/status/1",
    );
  });
});
