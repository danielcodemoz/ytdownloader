import { describe, expect, it } from "vitest";
import {
  buildWatchVideosUrl,
  channelWatchUrl,
  extractVideoId,
  isChannelUrl,
  isPlaylistUrl,
  isYouTubeUrl,
  mergeClipboardUrls,
  parseInput,
  playlistWatchUrl,
  tryParseUrl,
  videoIdsFromUrls,
  videoIdsFromWatchVideosUrl,
  watchableUrl,
} from "./validation";

describe("YouTube URL handling", () => {
  it("accepts a standard watch URL", () => {
    expect(isYouTubeUrl("https://www.youtube.com/watch?v=dQw4w9WgXcQ")).toBe(true);
  });

  it("accepts youtu.be short links", () => {
    expect(isYouTubeUrl("https://youtu.be/dQw4w9WgXcQ")).toBe(true);
  });

  it("accepts Shorts URLs", () => {
    expect(isYouTubeUrl("https://www.youtube.com/shorts/abc123XYZ-_")).toBe(true);
  });

  it("normalizes channel links onto the videos tab", () => {
    expect(isChannelUrl("https://www.youtube.com/@SomeChannel")).toBe(true);
    expect(isChannelUrl("https://www.youtube.com/channel/UCabcdefghijklmnopqrstuv")).toBe(true);
    expect(isChannelUrl("https://www.youtube.com/user/SomeUser/videos")).toBe(true);
    expect(isChannelUrl("https://www.youtube.com/watch?v=dQw4w9WgXcQ")).toBe(false);
    expect(channelWatchUrl("https://www.youtube.com/@SomeChannel/shorts")).toBe(
      "https://www.youtube.com/@SomeChannel/videos",
    );
    expect(channelWatchUrl("https://www.youtube.com/c/Name")).toBe(
      "https://www.youtube.com/c/Name/videos",
    );
    expect(watchableUrl("https://www.youtube.com/playlist?list=PLtest123")).toBe(
      "https://www.youtube.com/playlist?list=PLtest123",
    );
    expect(isPlaylistUrl("https://www.youtube.com/user/SomeUser")).toBe(true);
  });

  it("detects playlist URLs", () => {
    expect(
      isPlaylistUrl("https://www.youtube.com/playlist?list=PLtest123"),
    ).toBe(true);
    expect(
      isPlaylistUrl(
        "https://www.youtube.com/watch_videos?video_ids=aaa11111111,bbb22222222",
      ),
    ).toBe(true);
  });

  it("treats watch URLs with a real playlist id as playlists", () => {
    expect(
      isPlaylistUrl("https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=PLtest"),
    ).toBe(true);
    expect(
      isPlaylistUrl("https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=RDmix"),
    ).toBe(false);
  });

  it("rejects non-YouTube hosts", () => {
    expect(isYouTubeUrl("https://example.com/watch?v=abc")).toBe(false);
    expect(isYouTubeUrl("https://vimeo.com/123")).toBe(false);
  });

  it("rejects dangerous schemes", () => {
    expect(isYouTubeUrl("file:///C:/Windows/notepad.exe")).toBe(false);
    expect(isYouTubeUrl("javascript:alert(1)")).toBe(false);
  });

  it("extracts video ids from several layouts", () => {
    const watch = tryParseUrl("https://www.youtube.com/watch?v=dQw4w9WgXcQ");
    const short = tryParseUrl("https://youtu.be/dQw4w9WgXcQ");
    const shorts = tryParseUrl("https://www.youtube.com/shorts/dQw4w9WgXcQ");
    expect(watch && extractVideoId(watch)).toBe("dQw4w9WgXcQ");
    expect(short && extractVideoId(short)).toBe("dQw4w9WgXcQ");
    expect(shorts && extractVideoId(shorts)).toBe("dQw4w9WgXcQ");
  });

  it("parses and deduplicates mixed input", () => {
    const parsed = parseInput(`
https://www.youtube.com/watch?v=aaa11111111
https://youtu.be/aaa11111111
https://www.youtube.com/watch?v=bbb22222222
https://www.youtube.com/playlist?list=PLexample
https://example.com/not-youtube
not a url
`);
    expect(parsed.urls).toHaveLength(3);
    expect(parsed.invalid).toEqual(["https://example.com/not-youtube"]);
    expect(parsed.queries).toEqual(["not a url"]);
  });

  it("splits comma and newline separated URLs", () => {
    const parsed = parseInput(
      "https://youtu.be/aaa11111111, https://youtu.be/bbb22222222\nhttps://youtu.be/ccc33333333",
    );
    expect(parsed.urls).toHaveLength(3);
  });

  it("merges copied YouTube links into a unique list", () => {
    const first = mergeClipboardUrls(
      "",
      ["https://www.youtube.com/watch?v=aaa11111111"],
    );
    const second = mergeClipboardUrls(first, [
      "https://youtu.be/aaa11111111",
      "https://www.youtube.com/watch?v=bbb22222222",
    ]);
    expect(second.split("\n")).toHaveLength(2);
    expect(second).toContain("bbb22222222");
  });

  it("expands generated playlist links and watch+list URLs", () => {
    expect(
      videoIdsFromWatchVideosUrl(
        "https://www.youtube.com/watch_videos?video_ids=aaa11111111,bbb22222222,aaa11111111",
      ),
    ).toEqual(["aaa11111111", "bbb22222222"]);
    expect(
      playlistWatchUrl(
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=PLtest&index=4",
      ),
    ).toBe("https://www.youtube.com/playlist?list=PLtest");
    const parsed = parseInput(
      "https://www.youtube.com/watch?v=aaa11111111&list=PLexample\nhttps://www.youtube.com/watch_videos?video_ids=aaa11111111,bbb22222222",
    );
    expect(parsed.urls).toContain("https://www.youtube.com/playlist?list=PLexample");
    expect(parsed.urls.some((url) => url.includes("watch_videos"))).toBe(true);
  });

  it("joins video ids into a watch_videos playlist URL", () => {
    const url = buildWatchVideosUrl(["aaa11111111", "aaa11111111", "bbb22222222"]);
    expect(url).toBe(
      "https://www.youtube.com/watch_videos?video_ids=aaa11111111,bbb22222222",
    );
    expect(buildWatchVideosUrl(["onlyone"])).toBeNull();
    const ids = videoIdsFromUrls([
      "https://www.youtube.com/watch?v=aaa11111111",
      "https://youtu.be/bbb22222222",
      "https://www.youtube.com/playlist?list=PLskip",
    ]);
    expect(ids).toEqual(["aaa11111111", "bbb22222222"]);
  });
});
