import { describe, expect, it } from "vitest";
import { deepLinkMessageKey } from "./deepLink";

describe("deep link notices", () => {
  it("maps each rejection to its own message", () => {
    expect(deepLinkMessageKey("too_long")).toBe("deepLinkTooLong");
    expect(deepLinkMessageKey("missing_url")).toBe("deepLinkMissing");
    expect(deepLinkMessageKey("not_http")).toBe("deepLinkNotHttp");
    expect(deepLinkMessageKey("blocked")).toBe("deepLinkBlocked");
    expect(deepLinkMessageKey("unsupported")).toBe("deepLinkUnsupported");
    expect(deepLinkMessageKey(null)).toBe("deepLinkMalformed");
    expect(deepLinkMessageKey(undefined)).toBe("deepLinkMalformed");
  });
});
