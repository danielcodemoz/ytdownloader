import { describe, expect, it } from "vitest";
import { shouldAutoUpdateYtdlp } from "./ytdlp-recovery";

describe("shouldAutoUpdateYtdlp", () => {
  it("updates when the extractor looks stale", () => {
    expect(shouldAutoUpdateYtdlp("yt-dlp needs to be updated")).toBe(true);
    expect(shouldAutoUpdateYtdlp("Requested quality is unavailable")).toBe(true);
    expect(shouldAutoUpdateYtdlp("The download could not be completed.")).toBe(true);
    expect(shouldAutoUpdateYtdlp("Could not analyze the provided URLs.")).toBe(true);
  });

  it("skips content and user errors", () => {
    expect(shouldAutoUpdateYtdlp("Private video")).toBe(false);
    expect(shouldAutoUpdateYtdlp("Video unavailable")).toBe(false);
    expect(shouldAutoUpdateYtdlp("Age-restricted content requires authentication")).toBe(false);
    expect(shouldAutoUpdateYtdlp("Download was cancelled")).toBe(false);
    expect(shouldAutoUpdateYtdlp("Network connection failed")).toBe(false);
    expect(shouldAutoUpdateYtdlp(null)).toBe(false);
  });
});
