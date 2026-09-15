import { Bell, CalendarClock, History, Moon, Settings, Sun } from "lucide-react";
import type { MessageKey } from "../../i18n";

interface HeaderProps {
  t: (key: MessageKey) => string;
  theme: "dark" | "light" | "system";
  onToggleTheme: () => void;
  onOpenSettings: () => void;
  onOpenHistory: () => void;
  onOpenWatch: () => void;
  onOpenSchedules: () => void;
  queueCount: number;
  watchCount: number;
  scheduleCount: number;
}

export function Header({
  t,
  theme,
  onToggleTheme,
  onOpenSettings,
  onOpenHistory,
  onOpenWatch,
  onOpenSchedules,
  queueCount,
  watchCount,
  scheduleCount,
}: HeaderProps) {
  const resolvedDark =
    theme === "dark" ||
    (theme === "system" &&
      window.matchMedia("(prefers-color-scheme: dark)").matches);

  return (
    <header className="flex items-center justify-end px-6 pt-4 pb-2">
      <div className="flex items-center gap-1">
        {queueCount > 0 ? (
          <span className="mr-2 text-xs text-muted">
            {t("downloads")} · {queueCount}
          </span>
        ) : null}
        <button
          type="button"
          onClick={onOpenHistory}
          className="rounded-md p-2 text-muted hover:bg-surface-2 hover:text-text"
          aria-label={t("history")}
          title={t("history")}
        >
          <History size={18} />
        </button>
        <button
          type="button"
          onClick={onOpenSchedules}
          className="relative rounded-md p-2 text-muted hover:bg-surface-2 hover:text-text"
          aria-label={t("schedules")}
          title={t("schedules")}
        >
          <CalendarClock size={18} />
          {scheduleCount > 0 ? (
            <span className="absolute top-1 right-1 h-1.5 w-1.5 rounded-full bg-accent" />
          ) : null}
        </button>
        <button
          type="button"
          onClick={onOpenWatch}
          className="relative rounded-md p-2 text-muted hover:bg-surface-2 hover:text-text"
          aria-label={t("watchedPlaylists")}
          title={t("watchedPlaylists")}
        >
          <Bell size={18} />
          {watchCount > 0 ? (
            <span className="absolute top-1 right-1 h-1.5 w-1.5 rounded-full bg-accent" />
          ) : null}
        </button>
        <button
          type="button"
          onClick={onToggleTheme}
          className="rounded-md p-2 text-muted hover:bg-surface-2 hover:text-text"
          aria-label={t("toggleTheme")}
          title={t("toggleTheme")}
        >
          {resolvedDark ? <Sun size={18} /> : <Moon size={18} />}
        </button>
        <button
          type="button"
          onClick={onOpenSettings}
          className="rounded-md p-2 text-muted hover:bg-surface-2 hover:text-text"
          aria-label={t("settings")}
          title={t("settings")}
        >
          <Settings size={18} />
        </button>
      </div>
    </header>
  );
}
