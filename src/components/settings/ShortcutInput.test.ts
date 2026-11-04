import { describe, expect, it } from "vitest";
import { acceleratorFromEvent, displayAccelerator } from "./ShortcutInput";

const base = { ctrlKey: false, metaKey: false, shiftKey: false, altKey: false };

describe("shortcut recorder", () => {
  it("builds accelerators with modifiers", () => {
    expect(
      acceleratorFromEvent({ ...base, key: "D", code: "KeyD", ctrlKey: true, shiftKey: true }),
    ).toBe("CommandOrControl+Shift+D");
    expect(acceleratorFromEvent({ ...base, key: "F8", code: "F8", altKey: true })).toBe("Alt+F8");
  });
  it("needs a modifier and a real key", () => {
    expect(acceleratorFromEvent({ ...base, key: "d", code: "KeyD" })).toBeNull();
    expect(acceleratorFromEvent({ ...base, key: "Shift", code: "ShiftLeft", shiftKey: true })).toBeNull();
  });
  it("shows Ctrl instead of CommandOrControl", () => {
    expect(displayAccelerator("CommandOrControl+Shift+M")).toBe("Ctrl + Shift + M");
  });
});
