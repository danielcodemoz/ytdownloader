import { useState } from "react";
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

interface ToolsViewProps {
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
  onOpenFile: (path: string) => void;
  onOpenFolder: (path: string) => void;
}

interface Tool {
  id: string;
  name: string;
  description: string;
  icon: React.ElementType;
  category: "video" | "audio" | "info";
}

export function ToolsView({ t, onOpenFile, onOpenFolder }: ToolsViewProps) {
  const [searchQuery, setSearchQuery] = useState("");
  const [selectedTool, setSelectedTool] = useState<string | null>(null);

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
      id: "convert",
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
      id: "extract-audio",
      name: t("extractAudio"),
      description: t("extractDesc"),
      icon: Music,
      category: "audio",
    },
    {
      id: "convert-audio",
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
      id: "remove-audio",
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
          Process local video and audio files with FFmpeg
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
            <p>No tools found matching "{searchQuery}"</p>
          </div>
        ) : null}
      </div>

      {selectedTool ? (
        <ToolModal
          toolId={selectedTool}
          onClose={() => setSelectedTool(null)}
          onOpenFile={onOpenFile}
          onOpenFolder={onOpenFolder}
          t={t}
        />
      ) : null}
    </div>
  );
}
