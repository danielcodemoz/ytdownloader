import { useEffect, useRef, useState } from "react";
import { ChevronDown, ChevronUp, Clipboard, Music, Video, X } from "lucide-react";
import type { MessageKey } from "../../i18n";
import type { AppSettings, DownloadStats } from "../../types";
import { SITE_LABELS, sitesInText, type SiteId } from "../../lib/sites";
import { formatBytes } from "../../lib/formatting";
import { DownloadOptions } from "../common/DownloadOptions";
import { SiteBadge } from "../common/SiteBadge";

interface HomeViewProps {
  input: string;
  onChange: (value: string) => void;
  onSubmit: () => void;
  analyzing: boolean;
  error: string | null;
  stats: DownloadStats | null;
  audioOnly: boolean;
  onAudioOnlyChange: (audioOnly: boolean) => void;
  settings: AppSettings;
  onOptionsChange: (partial: Partial<AppSettings>) => void;
  focusNonce?: number;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

const GLOW_PALETTES = ["youtube", "instagram", "blue"] as const;

export function HomeView({
  input,
  onChange,
  onSubmit,
  analyzing,
  error,
  stats,
  audioOnly,
  onAudioOnlyChange,
  settings,
  onOptionsChange,
  focusNonce = 0,
  t,
}: HomeViewProps) {
  const [showOptions, setShowOptions] = useState(false);
  const boxRef = useRef<HTMLTextAreaElement>(null);
  const sites = sitesInText(input);
  const glowOn = settings.cardGlow ?? true;

  useEffect(() => {
    boxRef.current?.focus();
  }, [focusNonce]);

  const pasteFromClipboard = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text) onChange(input.trim() ? `${input.trim()}\n${text.trim()}` : text.trim());
      boxRef.current?.focus();
    } catch {
      // Clipboard permission denied: Ctrl+V in the box still works.
    }
  };

  const onKeyDown = (event: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      if (!analyzing) onSubmit();
    }
  };

  const rows = Math.min(6, Math.max(2, input.split("\n").length));
  const audioLabel = settings.audioOnlyFormat === "m4a" ? "M4A" : "MP3";

  return (
    <div className="flex flex-1 flex-col overflow-y-auto">
      <div className="mx-auto flex w-full max-w-2xl flex-1 flex-col justify-center gap-5 px-8 py-10">
        <div className="text-center">
          <h1 className="text-3xl font-semibold tracking-tight">{t("pasteLinkTitle")}</h1>
          <p className="mt-2 text-sm text-muted">
            {(Object.keys(SITE_LABELS) as SiteId[]).map((id) => SITE_LABELS[id]).join(" · ")}
          </p>
        </div>

        <div
          className={glowOn ? "glow-wrap" : "rounded-2xl border border-border shadow-[var(--shadow)]"}
          data-width={settings.cardGlowWidth ?? "thick"}
        >
          {glowOn &&
            GLOW_PALETTES.map((id) => (
              <span key={id} aria-hidden className={`glow-layer glow-${id}`}>
                <span className="glow-halo" />
                <span className="glow-line" />
              </span>
            ))}
          <div className={glowOn ? "glow-inner p-2" : "rounded-2xl bg-surface p-2"}>
          <textarea
            ref={boxRef}
            value={input}
            rows={rows}
            onChange={(event) => onChange(event.target.value)}
            onKeyDown={onKeyDown}
            placeholder={t("pasteLink")}
            disabled={analyzing}
            aria-label={t("pasteLink")}
            className="block w-full resize-none bg-transparent px-4 py-3 text-base leading-6 text-text placeholder:text-muted focus:outline-none disabled:opacity-60"
          />
          <div className="flex flex-wrap items-center gap-2 px-2 pb-1">
            <div className="flex min-h-6 flex-1 flex-wrap items-center gap-1.5">
              {sites.map((site) => (
                <SiteBadge key={site} site={site} />
              ))}
            </div>
            <div className="flex rounded-lg border border-border p-0.5" role="group" aria-label={t("format")}>
              <button
                type="button"
                aria-pressed={!audioOnly}
                onClick={() => onAudioOnlyChange(false)}
                className={`flex items-center gap-1.5 rounded-md px-2.5 py-1 text-xs ${
                  !audioOnly ? "bg-surface-2 text-text" : "text-muted hover:text-text"
                }`}
              >
                <Video size={14} /> {t("videoShort")}
              </button>
              <button
                type="button"
                aria-pressed={audioOnly}
                onClick={() => onAudioOnlyChange(true)}
                className={`flex items-center gap-1.5 rounded-md px-2.5 py-1 text-xs ${
                  audioOnly ? "bg-surface-2 text-text" : "text-muted hover:text-text"
                }`}
              >
                <Music size={14} /> {t("audioShort", { codec: audioLabel })}
              </button>
            </div>
            {input.length > 0 ? (
              <button
                type="button"
                onClick={() => { onChange(""); boxRef.current?.focus(); }}
                disabled={analyzing}
                className="rounded-lg p-2 text-muted hover:bg-surface-2 hover:text-text disabled:opacity-50"
                title={t("clearLinks")}
                aria-label={t("clearLinks")}
              >
                <X size={18} />
              </button>
            ) : null}
            <button
              type="button"
              onClick={() => void pasteFromClipboard()}
              className="rounded-lg p-2 text-muted hover:bg-surface-2 hover:text-text"
              title={t("pasteButton")}
              aria-label={t("pasteButton")}
            >
              <Clipboard size={18} />
            </button>
            <button
              type="button"
              onClick={onSubmit}
              disabled={analyzing || !input.trim()}
              className="rounded-lg bg-accent px-5 py-2 text-sm font-medium text-white hover:bg-accent-hover disabled:cursor-not-allowed disabled:opacity-50"
            >
              {analyzing ? t("analyzing") : t("analyze")}
            </button>
          </div>
          </div>
        </div>

        <p className="text-center text-xs text-muted">{t("pasteHint")}</p>

        {error ? (
          <div role="alert" className="rounded-lg border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-text">
            {error}
          </div>
        ) : null}

        <div>
          <button
            type="button"
            onClick={() => setShowOptions((open) => !open)}
            aria-expanded={showOptions}
            className="mx-auto flex items-center gap-1.5 text-sm text-muted hover:text-text"
          >
            {t("advancedOptions")}
            {showOptions ? <ChevronUp size={16} /> : <ChevronDown size={16} />}
          </button>
          {showOptions ? (
            <div className="mt-3 rounded-xl border border-border bg-surface px-4 py-1">
              <DownloadOptions settings={settings} onChange={onOptionsChange} t={t} />
            </div>
          ) : null}
        </div>

        {stats && stats.files > 0 ? (
          <p className="text-center text-xs text-muted">
            {t("savedStats", { files: stats.files, size: formatBytes(stats.bytes) })}
          </p>
        ) : null}
      </div>
    </div>
  );
}
