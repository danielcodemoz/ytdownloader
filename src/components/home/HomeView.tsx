import { useState, useEffect, useRef } from "react";
import { Clipboard, ChevronDown, ChevronUp } from "lucide-react";
import type { MessageKey } from "../../i18n";
import type { HistoryItem } from "../../types";

interface HomeViewProps {
  input: string;
  onChange: (value: string) => void;
  onSubmit: () => void;
  analyzing: boolean;
  error: string | null;
  historyItems: HistoryItem[];
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

export function HomeView({
  input,
  onChange,
  onSubmit,
  analyzing,
  error,
  historyItems,
  t,
}: HomeViewProps) {
  const [showAdvanced, setShowAdvanced] = useState(false);
  const [multiInput, setMultiInput] = useState("");
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (inputRef.current) {
      inputRef.current.focus();
    }
  }, []);

  const stats = {
    totalFiles: historyItems.filter((item) => item.status === "completed").length,
    totalSizeMB: historyItems
      .filter((item) => item.filePath)
      .reduce((sum, item) => {
        try {
          // Would need to call a backend command to get actual file sizes
          return sum;
        } catch {
          return sum;
        }
      }, 0),
  };

  const handlePaste = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text) {
        onChange(text);
      }
    } catch {
      // Clipboard permission denied
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      onSubmit();
    }
    if ((e.ctrlKey || e.metaKey) && e.key === "v") {
      void handlePaste();
    }
  };

  const handleMultiSubmit = () => {
    if (multiInput.trim()) {
      onChange(multiInput);
      setMultiInput("");
      onSubmit();
    }
  };

  return (
    <div className="flex flex-1 flex-col items-center justify-center gap-6 p-8">
      <div className="w-full max-w-2xl space-y-6">
        <div className="text-center">
          <h1 className="text-3xl font-bold text-text">{t("appName")}</h1>
          <p className="mt-2 text-muted">{t("tagline")}</p>
        </div>

        <div className="relative">
          <input
            ref={inputRef}
            type="text"
            value={input}
            onChange={(e) => onChange(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder={t("pasteLink")}
            disabled={analyzing}
            className="w-full rounded-xl border-2 border-border bg-surface px-6 py-4 text-base text-text placeholder:text-muted focus:border-accent focus:outline-none disabled:cursor-not-allowed disabled:opacity-50"
          />
          <button
            type="button"
            onClick={handlePaste}
            className="absolute right-3 top-1/2 -translate-y-1/2 rounded-lg p-2 text-muted transition-colors hover:bg-bg hover:text-text"
            title="Paste (Ctrl+V)"
          >
            <Clipboard size={20} />
          </button>
        </div>

        <p className="text-center text-sm text-muted">{t("pasteHint")}</p>

        {error ? (
          <div className="rounded-lg border border-red-500/20 bg-red-500/10 px-4 py-3 text-sm text-red-400">
            {error}
          </div>
        ) : null}

        <div className="flex flex-col gap-2">
          <button
            type="button"
            onClick={() => setShowAdvanced(!showAdvanced)}
            className="flex items-center justify-center gap-2 text-sm text-muted hover:text-text"
          >
            <span>{showAdvanced ? t("advancedOptions") : t("manyLinks")}</span>
            {showAdvanced ? <ChevronUp size={16} /> : <ChevronDown size={16} />}
          </button>

          {showAdvanced ? (
            <div className="rounded-lg border border-border bg-surface p-4">
              <label className="block text-sm font-medium text-text">
                {t("manyLinks")}
              </label>
              <textarea
                ref={textareaRef}
                value={multiInput}
                onChange={(e) => setMultiInput(e.target.value)}
                placeholder="https://youtube.com/watch?v=...&#10;https://youtube.com/watch?v=..."
                rows={5}
                className="mt-2 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text placeholder:text-muted focus:border-accent focus:outline-none"
              />
              <button
                type="button"
                onClick={handleMultiSubmit}
                disabled={!multiInput.trim() || analyzing}
                className="mt-3 w-full rounded-lg bg-accent px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-accent/90 disabled:cursor-not-allowed disabled:opacity-50"
              >
                {analyzing ? t("analyzing") : t("analyze")}
              </button>
            </div>
          ) : null}
        </div>

        {stats.totalFiles > 0 ? (
          <div className="rounded-lg border border-border bg-surface px-4 py-3 text-center text-sm text-muted">
            {t("savedStats", {
              files: stats.totalFiles,
              size: Math.round(stats.totalSizeMB),
            })}
          </div>
        ) : null}
      </div>
    </div>
  );
}
