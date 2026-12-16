import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Copy, ExternalLink } from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../../lib/tauri";
import type { MessageKey } from "../../i18n";

interface VideoLinkMenuProps {
  url: string;
  x: number;
  y: number;
  onClose: () => void;
  t: (key: MessageKey) => string;
}

export function VideoLinkMenu({ url, x, y, onClose, t }: VideoLinkMenuProps) {
  const [copied, setCopied] = useState(false);
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    function onPointerDown(event: MouseEvent) {
      if (!ref.current?.contains(event.target as Node)) onClose();
    }
    function onKey(event: KeyboardEvent) {
      if (event.key === "Escape") onClose();
    }
    document.addEventListener("mousedown", onPointerDown);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onPointerDown);
      document.removeEventListener("keydown", onKey);
    };
  }, [onClose]);

  const left = Math.max(8, Math.min(x, window.innerWidth - 208));
  const top = Math.max(8, Math.min(y, window.innerHeight - 96));

  async function copy() {
    try {
      await api.copyText(url);
    } catch {
      await navigator.clipboard.writeText(url);
    }
    setCopied(true);
  }

  return createPortal(
    <div
      ref={ref}
      role="menu"
      className="fixed z-[90] w-48 rounded-md border border-border bg-surface-2 py-1 text-sm shadow-[var(--shadow)]"
      style={{ top, left }}
    >
      <button
        type="button"
        role="menuitem"
        className="flex w-full items-center gap-2 px-3 py-1.5 text-left hover:bg-surface"
        onClick={() => void copy()}
      >
        <Copy size={14} /> {copied ? t("linkCopied") : t("copyVideoLink")}
      </button>
      <button
        type="button"
        role="menuitem"
        className="flex w-full items-center gap-2 px-3 py-1.5 text-left hover:bg-surface"
        onClick={() => {
          void openUrl(url).catch(() => window.open(url, "_blank", "noopener"));
          onClose();
        }}
      >
        <ExternalLink size={14} /> {t("openVideoLink")}
      </button>
    </div>,
    document.body,
  );
}
