import { 
  Home, 
  Download, 
  History, 
  Calendar, 
  Eye, 
  Wrench, 
  Settings, 
  Info 
} from "lucide-react";
import type { MessageKey } from "../../i18n";

interface SidebarProps {
  currentView: string;
  onNavigate: (view: string) => void;
  queueCount: number;
  watchCount: number;
  scheduleCount: number;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

export function Sidebar({
  currentView,
  onNavigate,
  queueCount,
  watchCount,
  scheduleCount,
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
    <aside className="flex w-48 shrink-0 flex-col border-r border-border bg-surface">
      <div className="flex h-14 items-center gap-2 border-b border-border px-4">
        <div className="h-8 w-8 rounded-lg bg-gradient-to-br from-accent to-purple-600" />
        <div className="text-base font-semibold text-text">{t("appName")}</div>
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
                  ? "bg-accent text-white"
                  : "text-muted hover:bg-bg hover:text-text"
              }`}
            >
              <Icon size={18} />
              <span className="flex-1 text-left">{item.label}</span>
              {item.badge !== undefined && item.badge > 0 ? (
                <span
                  className={`rounded-full px-1.5 py-0.5 text-xs font-medium ${
                    isActive
                      ? "bg-white/20 text-white"
                      : "bg-accent/10 text-accent"
                  }`}
                >
                  {item.badge}
                </span>
              ) : null}
            </button>
          );
        })}
      </nav>
    </aside>
  );
}
