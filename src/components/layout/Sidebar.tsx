import { 
  Home, 
  Download, 
  History, 
  Calendar, 
  Eye, 
  Wrench, 
  Settings, 
  Info,
  Moon,
  Sun,
} from "lucide-react";
import type { MessageKey } from "../../i18n";
import { AppLogo } from "../common/AppLogo";

interface SidebarProps {
  currentView: string;
  onNavigate: (view: string) => void;
  queueCount: number;
  watchCount: number;
  scheduleCount: number;
  appVersion: string;
  theme: "dark" | "light";
  onToggleTheme: () => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

export function Sidebar({
  currentView,
  onNavigate,
  queueCount,
  watchCount,
  scheduleCount,
  appVersion,
  theme,
  onToggleTheme,
  t,
}: SidebarProps) {
  const items = [
    { id: "home", label: t("home"), icon: Home },
    { id: "downloads", label: t("downloads"), icon: Download, badge: queueCount },
    { id: "history", label: t("history"), icon: History },
    { id: "schedule", label: t("schedules"), icon: Calendar, badge: scheduleCount },
    { id: "watch", label: t("watchedPlaylists"), icon: Eye, badge: watchCount },
    { id: "tools", label: t("tools"), icon: Wrench },
    { id: "settings", label: t("settings"), icon: Settings },
    { id: "about", label: t("about"), icon: Info },
  ];

  return (
    <aside className="flex w-52 shrink-0 flex-col border-r border-border bg-gradient-to-b from-surface to-bg">
      <div className="flex h-14 items-center gap-2.5 px-4">
        <AppLogo size={26} />
        <div className="text-[15px] font-semibold tracking-tight text-text">{t("appName")}</div>
      </div>
      <nav className="flex flex-1 flex-col gap-0.5 p-2">
        {items.map((item) => {
          const Icon = item.icon;
          const isActive = currentView === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onNavigate(item.id)}
              className={`group relative flex items-center gap-3 rounded-lg px-3 py-2 text-sm transition-colors ${
                isActive
                  ? "bg-surface-2 text-text"
                  : "text-muted hover:bg-surface-2/60 hover:text-text"
              }`}
            >
              {isActive ? (
                <span className="absolute top-2 bottom-2 left-0 w-0.5 rounded-full bg-accent" aria-hidden />
              ) : null}
              <Icon size={18} />
              <span className="flex-1 text-left">{item.label}</span>
              {item.badge !== undefined && item.badge > 0 ? (
                <span
                  className={`rounded-full px-1.5 py-0.5 text-xs font-medium ${
                    isActive
                      ? "bg-accent text-white"
                      : "bg-surface-2 text-muted"
                  }`}
                >
                  {item.badge}
                </span>
              ) : null}
            </button>
          );
        })}
      </nav>
      <div className="flex items-center justify-between gap-2 px-3 py-3">
        <span className="truncate pl-1 text-[11px] text-muted">v{appVersion} · danielpro.dev</span>
        <button
          type="button"
          onClick={onToggleTheme}
          title={`${t("toggleTheme")} (${theme === "dark" ? t("themeLight") : t("themeDark")})`}
          aria-label={t("toggleTheme")}
          className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-border bg-surface-2 text-muted transition-colors hover:text-text"
        >
          {theme === "dark" ? <Sun size={16} /> : <Moon size={16} />}
        </button>
      </div>
    </aside>
  );
}
