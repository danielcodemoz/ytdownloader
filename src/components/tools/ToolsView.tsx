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
  CheckCircle,
  FolderOpen,
  Loader2,
  X,
  XCircle,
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
  const [clearing, setClearing] = useState(false);
  const [jobsMessage, setJobsMessage] = useState<string | null>(null);

  const clearFinished = async () => {
    setClearing(true);
    setJobsMessage(null);
    const knownIds = new Set(jobs.map((job) => job.id));
    try {
      const remaining = await api.ffmpegClearJobs();
      // Keep events received while the command was in flight, including new jobs.
      setJobs((current) => [
        ...current.filter((job) => !knownIds.has(job.id)),
        ...remaining.filter((job) => knownIds.has(job.id)).map((job) => current.find((item) => item.id === job.id) ?? job),
      ].sort((a, b) => b.startedAt.localeCompare(a.startedAt)));
      setJobsMessage(t("finishedJobsCleared"));
    } catch (err) {
      setJobsMessage(String(err));
    } finally {
      setClearing(false);
    }
  };

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;
    const updated = new Set<string>();
    const sortJobs = (list: FFmpegJob[]) =>
      [...list].sort((a, b) => b.startedAt.localeCompare(a.startedAt));
    void onToolJob((job) => {
      if (disposed) return;
      updated.add(job.id);
      setJobs((current) => sortJobs([job, ...current.filter((item) => item.id !== job.id)]));
    }).then(async (fn) => {
      if (disposed) { fn(); return; }
      unlisten = fn;
      const list = await api.ffmpegListJobs();
      if (!disposed) setJobs((current) => sortJobs([...current, ...list.filter((job) => !updated.has(job.id))]));
    }).catch((err) => { if (!disposed) setJobsMessage(String(err)); });
    return () => { disposed = true; unlisten?.(); };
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
    <div className="flex h-full min-h-0 flex-col">
      <div className="border-b border-border bg-surface px-6 py-4">
        <h2 className="text-xl font-semibold text-text">{t("tools")}</h2>
        <p className="mt-1 text-sm text-muted">
          {t("toolsSubtitle")}
        </p>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto p-6">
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

      {jobs.length || jobsMessage ? (
        <section className="mx-6 mb-5 max-h-[42%] shrink-0 overflow-y-auto rounded-xl border border-border bg-surface p-4" aria-label={t("recentJobs")}>
          <header className="mb-3 flex items-start justify-between gap-3">
            <div>
              <h3 className="text-sm font-semibold">{t("recentJobs")}</h3>
              <p className="mt-1 text-xs text-muted">{t("clearJobsHint")}</p>
            </div>
            <button type="button" onClick={() => void clearFinished()} disabled={clearing || !jobs.length} title={t("clearFinishedJobs")} aria-label={t("clearFinishedJobs")} className="rounded-lg p-2 text-muted hover:bg-surface-2 hover:text-text disabled:opacity-40">
              <X size={18} />
            </button>
          </header>
          {jobsMessage ? <p role="status" className="mb-3 text-xs text-muted">{jobsMessage}</p> : null}
          <ul className="space-y-3">
            {jobs.map((job) => {
              const name = tools.find((tool) => tool.id === job.tool)?.name ?? job.tool;
              const file = (job.outputPath ?? job.inputPath).split(/[\\/]/).pop();
              const active = job.status === "running" || job.status === "queued";
              return (
                <li key={job.id} className="rounded-lg border border-border bg-surface-2 p-3 text-sm">
                  <div className="flex flex-wrap items-center gap-3">
                    {active ? <Loader2 size={16} className="shrink-0 animate-spin text-accent motion-reduce:animate-none" /> : job.status === "completed" ? <CheckCircle size={16} className="shrink-0 text-success" /> : <XCircle size={16} className="shrink-0 text-muted" />}
                    <div className="min-w-0 flex-1">
                      <p className="truncate font-medium">{name}</p>
                      <p className="mt-1 truncate text-xs text-muted" title={job.outputPath ?? job.inputPath}>{file}</p>
                    </div>
                    <span className={`rounded-full px-2 py-1 text-xs ${job.status === "completed" ? "bg-success/15 text-success" : job.status === "failed" ? "bg-danger/15 text-danger" : active ? "bg-accent/15 text-accent" : "bg-bg text-muted"}`}>
                      {t(job.status === "running" ? "processing" : job.status === "queued" ? "queued" : job.status === "completed" ? "jobCompleted" : job.status === "cancelled" ? "jobCancelled" : "jobFailed")}
                    </span>
                  {active ? (
                    <button type="button" className="rounded-md border border-border px-3 py-1.5 text-xs" onClick={() => void api.toolsCancelJob(job.id).catch((err) => setJobsMessage(String(err)))}>
                      {t("cancel")}
                    </button>
                  ) : job.status === "completed" && job.outputPath ? (
                    <button type="button" className="inline-flex items-center gap-1.5 rounded-md border border-border px-3 py-1.5 text-xs" onClick={() => onOpenFolder(job.outputPath!)}>
                      <FolderOpen size={14} />
                      {t("openFolder")}
                    </button>
                  ) : null}
                  </div>
                  {active ? (
                    <div className="mt-3 flex items-center gap-3">
                      <div role="progressbar" aria-valuenow={Math.round(job.progress)} aria-valuemin={0} aria-valuemax={100} aria-label={`${name} ${t("processing")}`} className="h-1.5 min-w-0 flex-1 overflow-hidden rounded-full bg-bg">
                        <div className="h-full rounded-full bg-accent transition-[width] motion-reduce:transition-none" style={{ width: `${Math.max(0, Math.min(100, job.progress))}%` }} />
                      </div>
                      <span className="text-xs tabular-nums text-muted">{Math.round(job.progress)}%</span>
                    </div>
                  ) : null}
                  {job.error ? <p className="mt-2 break-words text-xs text-danger">{job.error}</p> : null}
                </li>
              );
            })}
          </ul>
        </section>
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
