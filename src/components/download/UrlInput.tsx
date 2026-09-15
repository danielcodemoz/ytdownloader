import { useLayoutEffect, useRef, type KeyboardEvent } from "react";
import { ArrowRight, Link2, Search } from "lucide-react";
import { Spinner } from "../common/Spinner";
import { parseInput, videoIdsFromUrls } from "../../lib/validation";
import type { MessageKey } from "../../i18n";

interface UrlInputProps {
  value: string;
  onChange: (value: string) => void;
  onSubmit: () => void;
  onCreatePlaylist?: () => void;
  analyzing: boolean;
  t: (key: MessageKey) => string;
  error: string | null;
}

const MIN_HEIGHT = 28;
const MAX_HEIGHT = 280;

export function UrlInput({
  value,
  onChange,
  onSubmit,
  onCreatePlaylist,
  analyzing,
  t,
  error,
}: UrlInputProps) {
  const ref = useRef<HTMLTextAreaElement>(null);
  const canJoin = videoIdsFromUrls(parseInput(value).urls).length >= 2;

  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.style.height = "0px";
    const next = Math.min(Math.max(el.scrollHeight, MIN_HEIGHT), MAX_HEIGHT);
    el.style.height = `${next}px`;
    el.style.overflowY = el.scrollHeight > MAX_HEIGHT ? "auto" : "hidden";
  }, [value]);

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      if (!analyzing) onSubmit();
    }
  }

  return (
    <div className="px-8">
      <div className="mx-auto max-w-3xl">
        <div className="flex items-start rounded-2xl border border-border bg-surface shadow-[var(--shadow)] transition-colors focus-within:border-muted">
          <label className="sr-only" htmlFor="url-input">
            {t("urlPlaceholder")}
          </label>
          <div className="flex w-full items-start gap-2 px-4 py-3">
            <Search className="mt-1 shrink-0 text-muted" size={18} />
            <textarea
              id="url-input"
              ref={ref}
              rows={1}
              value={value}
              disabled={analyzing}
              onChange={(event) => onChange(event.target.value)}
              onKeyDown={onKeyDown}
              placeholder={t("urlPlaceholder")}
              className="min-h-[28px] w-full resize-none overflow-hidden bg-transparent text-[15px] leading-7 text-text placeholder:text-muted outline-none focus:outline-none focus-visible:outline-none disabled:opacity-70"
            />
            <button
              type="button"
              onClick={onSubmit}
              disabled={analyzing || !value.trim()}
              className="mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-text text-bg disabled:opacity-40"
              aria-label={t("analyze")}
            >
              {analyzing ? <Spinner size={16} /> : <ArrowRight size={16} />}
            </button>
          </div>
        </div>
        <p className="mt-3 text-center text-sm text-muted">
          {t("helperPaste")}
        </p>
        <p className="mt-1 text-center text-sm text-muted">
          {t("helperShift")}
        </p>
        {onCreatePlaylist && canJoin ? (
          <div className="mt-3 flex justify-center">
            <button
              type="button"
              onClick={onCreatePlaylist}
              disabled={analyzing}
              className="inline-flex items-center gap-1.5 rounded-md border border-border bg-surface px-3 py-1.5 text-xs hover:bg-surface-2 disabled:opacity-40"
            >
              <Link2 size={14} />
              {t("createPlaylistLink")}
            </button>
          </div>
        ) : null}
        {error ? (
          <p className="mt-3 text-center text-sm text-danger" role="alert">
            {error}
          </p>
        ) : null}
      </div>
    </div>
  );
}
