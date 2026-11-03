import { useEffect, useState } from "react";
import {
  Scissors,
  Minimize2,
  RefreshCw,
  Image,
  Music,
  FileAudio,
  Maximize2,
  VolumeX,
  Info,
  Search,
} from "lucide-react";
import type { MessageKey } from "../../i18n";
import { ToolModal } from "./ToolModal";
import type { ToolKey } from "./toolConfig";
import type { FFmpegJob } from "../../types";
import { api, onToolJob } from "../../lib/tauri";

interface ToolsViewProps {
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
  onOpenFile: (path: string) => void;
  onOpenFolder: (path: string) => void;
}

interface Tool {
  id: ToolKey;
  name: string;
  description: string;
  icon: React.ElementType;
  category: "video" | "audio" | "info";
}

export function ToolsView({ t, onOpenFile, onOpenFolder }: ToolsViewProps) {
  const [jobs, setJobs] = useState<FFmpegJob[]>([]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    const sortJobs = (list: FFmpegJob[]) =>
      [...list].sort((a, b) => b.startedAt.localeCompare(a.startedAt));
    void api.ffmpegListJobs().then((list) => setJobs(sortJobs(list))).catch(() => undefined);
    void onToolJob((job) =>
      setJobs((current) => sortJobs([job, ...current.filter((item) => item.id !== job.id)])),
    ).then((fn) => {
      unlisten = fn;
    });
    return () => unlisten?.();
  }, []);

  const [searchQuery, setSearchQuery] = useState("");
  const [selectedTool, setSelectedTool] = useState<ToolKey | null>(null);

  const tools: Tool[] = [
    {
      id: "trim",
      name: t("trimVideo"),
      description: t("trimDesc"),
      icon: Scissors,
      category: "video",
    },
    {
      id: "compress",
      name: t("compressVideo"),
      description: t("compressDesc"),
      icon: Minimize2,
      category: "video",
    },
    {
      id: "convertVideo",
      name: t("convertFormat"),
      description: t("convertDesc"),
      icon: RefreshCw,
      category: "video",
    },
    {
      id: "gif",
      name: t("videoToGif"),
      description: t("gifDesc"),
      icon: Image,
      category: "video",
    },
    {
      id: "extractAudio",
      name: t("extractAudio"),
      description: t("extractDesc"),
      icon: Music,
      category: "audio",
    },
    {
      id: "convertAudio",
      name: t("convertAudio"),
      description: t("audioDesc"),
      icon: FileAudio,
      category: "audio",
    },
    {
      id: "resize",
      name: t("changeResolution"),
      description: t("resolutionDesc"),
      icon: Maximize2,
      category: "video",
    },
    {
      id: "removeAudio",
      name: t("removeAudio"),
      description: t("removeAudioDesc"),
      icon: VolumeX,
      category: "video",
    },
    {
      id: "info",
      name: t("mediaInfo"),
      description: t("mediaInfoDesc"),
      icon: Info,
      category: "info",
    },
  ];

  const filteredTools = tools.filter(
    (tool) =>
      tool.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
      tool.description.toLowerCase().includes(searchQuery.toLowerCase()),
  );

  return (
    <div className="flex h-full flex-col">
      <div className="border-b border-border bg-surface px-6 py-4">
        <h2 className="text-xl font-semibold text-text">{t("tools")}</h2>
        <p className="mt-1 text-sm text-muted">
          {t("toolsSubtitle")}
        </p>
      </div>

      <div className="flex-1 overflow-y-auto p-6">
        <div className="mb-6">
          <div className="relative">
            <Search
              size={18}
              className="absolute left-3 top-1/2 -translate-y-1/2 text-muted"
            />
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder={t("toolsSearch")}
              className="w-full rounded-lg border border-border bg-bg py-2 pl-10 pr-4 text-sm text-text placeholder:text-muted focus:border-accent focus:outline-none"
            />
          </div>
        </div>

        <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
          {filteredTools.map((tool) => {
            const Icon = tool.icon;
            return (
              <button
                key={tool.id}
                type="button"
                onClick={() => setSelectedTool(tool.id)}
                className="group flex flex-col gap-3 rounded-lg border border-border bg-surface p-4 text-left transition-all hover:border-accent hover:shadow-lg"
              >
                <div className="flex items-start gap-3">
                  <div className="rounded-lg bg-accent/10 p-2 text-accent group-hover:bg-accent group-hover:text-white">
                    <Icon size={20} />
                  </div>
                  <div className="flex-1">
                    <h3 className="font-medium text-text">{tool.name}</h3>
                    <p className="mt-1 text-xs text-muted">{tool.description}</p>
                  </div>
                </div>
              </button>
            );
          })}
        </div>

        {filteredTools.length === 0 ? (
          <div className="flex flex-col items-center justify-center py-12 text-muted">
            <Search size={48} className="mb-2 opacity-50" />
            <p>{t("noToolsFound")}</p>
          </div>
        ) : null}
      </div>

      {jobs.length ? (
        <div className="border-t border-border px-6 py-4">
          <h3 className="mb-2 text-xs font-semibold uppercase tracking-wide text-muted">{t("recentJobs")}</h3>
          <ul className="space-y-1.5">
            {jobs.slice(0, 5).map((job) => {
              const name = tools.find((tool) => tool.id === job.tool)?.name ?? job.tool;
              const file = (job.outputPath ?? job.inputPath).split(/[\\/]/).pop();
              const active = job.status === "running" || job.status === "queued";
              return (
                <li key={job.id} className="flex items-center gap-3 text-sm">
                  <span className="w-32 shrink-0 truncate text-muted">{name}</span>
                  <span className="min-w-0 flex-1 truncate">{file}</span>
                  <span className="w-24 shrink-0 text-right text-xs text-muted">
                    {active ? `${Math.round(job.progress)}%` : t(job.status === "completed" ? "jobCompleted" : job.status === "cancelled" ? "jobCancelled" : "jobFailed")}
                  </span>
                  {active ? (
                    <button type="button" className="text-xs underline" onClick={() => void api.toolsCancelJob(job.id)}>
                      {t("cancel")}
                    </button>
                  ) : job.status === "completed" && job.outputPath ? (
                    <button type="button" className="text-xs underline" onClick={() => onOpenFolder(job.outputPath!)}>
                      {t("openFolder")}
                    </button>
                  ) : null}
                </li>
              );
            })}
          </ul>
        </div>
      ) : null}

      {selectedTool ? (
        <ToolModal
          toolId={selectedTool}
          title={tools.find((tool) => tool.id === selectedTool)?.name ?? ""}
          onClose={() => setSelectedTool(null)}
          onOpenFile={onOpenFile}
          onOpenFolder={onOpenFolder}
          t={t}
        />
      ) : null}
    </div>
  );
}
