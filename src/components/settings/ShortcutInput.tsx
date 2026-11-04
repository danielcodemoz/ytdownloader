import { useState } from "react";

const MODIFIER_KEYS = new Set(["Control", "Shift", "Alt", "Meta"]);

/** Turns a key press into a Tauri accelerator such as "CommandOrControl+Shift+D". */
export function acceleratorFromEvent(event: {
  key: string;
  code: string;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
}): string | null {
  if (MODIFIER_KEYS.has(event.key)) return null;
  let key: string | null = null;
  if (/^Key[A-Z]$/.test(event.code)) key = event.code.slice(3);
  else if (/^Digit[0-9]$/.test(event.code)) key = event.code.slice(5);
  else if (/^F([1-9]|1[0-2])$/.test(event.key)) key = event.key;
  if (!key) return null;
  const parts: string[] = [];
  if (event.ctrlKey || event.metaKey) parts.push("CommandOrControl");
  if (event.altKey) parts.push("Alt");
  if (event.shiftKey) parts.push("Shift");
  if (!parts.length) return null;
  return [...parts, key].join("+");
}

export function displayAccelerator(value: string): string {
  return value.replace("CommandOrControl", "Ctrl").split("+").join(" + ");
}

interface ShortcutInputProps {
  value: string;
  label: string;
  recordLabel: string;
  pressLabel: string;
  disabled?: boolean;
  onChange: (value: string) => void;
}

export function ShortcutInput({
  value,
  label,
  recordLabel,
  pressLabel,
  disabled,
  onChange,
}: ShortcutInputProps) {
  const [recording, setRecording] = useState(false);
  return (
    <div className="flex items-center gap-2">
      <kbd className="min-w-36 rounded-md border border-border bg-surface-2 px-2 py-1.5 text-center text-xs">
        {recording ? pressLabel : displayAccelerator(value)}
      </kbd>
      <button
        type="button"
        aria-label={`${recordLabel}: ${label}`}
        disabled={disabled}
        onClick={() => setRecording(true)}
        onBlur={() => setRecording(false)}
        onKeyDown={(event) => {
          if (!recording) return;
          event.preventDefault();
          if (event.key === "Escape") {
            setRecording(false);
            return;
          }
          const next = acceleratorFromEvent(event);
          if (next) {
            onChange(next);
            setRecording(false);
          }
        }}
        className="rounded-md border border-border px-3 py-1.5 text-xs disabled:opacity-50"
      >
        {recordLabel}
      </button>
    </div>
  );
}
