import { useState } from "react";
import { Folder, CheckCircle, XCircle, Loader2 } from "lucide-react";
import { Modal } from "../common/Modal";
import type { MessageKey } from "../../i18n";
import { api } from "../../lib/tauri";
import type { FFmpegJob } from "../../types";

interface ToolModalProps {
  toolId: string;
  onClose: () => void;
  onOpenFile: (path: string) => void;
  onOpenFolder: (path: string) => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

export function ToolModal({
  toolId,
  onClose,
  onOpenFile,
  onOpenFolder,
  t,
}: ToolModalProps) {
  const [inputPath, setInputPath] = useState("");
  const [outputPath, setOutputPath] = useState("");
  const [processing, setProcessing] = useState(false);
  const [job, setJob] = useState<FFmpegJob | null>(null);
  const [error, setError] = useState<string | null>(null);

  // Tool-specific parameters
  const [startTime, setStartTime] = useState("0");
  const [endTime, setEndTime] = useState("10");
  const [fastCopy, setFastCopy] = useState(true);
  const [targetSize, setTargetSize] = useState("");
  const [qualityPreset, setQualityPreset] = useState("medium");
  const [outputFormat, setOutputFormat] = useState("mp4");
  const [audioFormat, setAudioFormat] = useState("mp3");
  const [fps, setFps] = useState("10");
  const [width, setWidth] = useState("480");
  const [gifDuration, setGifDuration] = useState("5");
  const [gifStartTime, setGifStartTime] = useState("0");
  const [newWidth, setNewWidth] = useState("1280");
  const [newHeight, setNewHeight] = useState("720");

  const chooseInputFile = async () => {
    try {
      const path = await api.chooseFile({
        title: t("selectFile"),
        filters: [
          { name: "Video files", extensions: ["mp4", "mkv", "webm", "avi", "mov"] },
          { name: "Audio files", extensions: ["mp3", "m4a", "wav", "opus", "aac"] },
        ],
      });
      if (path) {
        setInputPath(path);
        if (!outputPath) {
          const ext = getOutputExtension();
          const basePath = path.substring(0, path.lastIndexOf("."));
          setOutputPath(`${basePath}-${toolId}.${ext}`);
        }
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const chooseOutputFile = async () => {
    try {
      const ext = getOutputExtension();
      const path = await api.saveFile({
        title: "Save output as",
        defaultPath: outputPath || `output.${ext}`,
        filters: [{ name: "Output", extensions: [ext] }],
      });
      if (path) {
        setOutputPath(path);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const getOutputExtension = (): string => {
    switch (toolId) {
      case "trim":
      case "compress":
      case "resize":
      case "remove-audio":
        return "mp4";
      case "convert":
        return outputFormat;
      case "gif":
        return "gif";
      case "extract-audio":
      case "convert-audio":
        return audioFormat;
      default:
        return "mp4";
    }
  };

  const startProcessing = async () => {
    if (!inputPath || !outputPath) {
      setError("Please select input and output files");
      return;
    }

    setProcessing(true);
    setError(null);

    try {
      let jobId: string;

      switch (toolId) {
        case "trim":
          jobId = await api.ffmpegTrimVideo({
            inputPath,
            outputPath,
            startTime: parseFloat(startTime),
            endTime: parseFloat(endTime),
            fastCopy,
          });
          break;
        case "compress":
          jobId = await api.ffmpegCompressVideo({
            inputPath,
            outputPath,
            targetSizeMb: targetSize ? parseFloat(targetSize) : null,
            qualityPreset: targetSize ? null : qualityPreset,
          });
          break;
        case "convert":
          jobId = await api.ffmpegConvertFormat({
            inputPath,
            outputPath,
            format: outputFormat,
          });
          break;
        case "gif":
          jobId = await api.ffmpegCreateGif({
            inputPath,
            outputPath,
            fps: parseInt(fps),
            width: parseInt(width),
            startTime: parseFloat(gifStartTime),
            duration: parseFloat(gifDuration),
          });
          break;
        case "extract-audio":
          jobId = await api.ffmpegExtractAudio({
            inputPath,
            outputPath,
            format: audioFormat,
          });
          break;
        case "resize":
          jobId = await api.ffmpegResizeVideo({
            inputPath,
            outputPath,
            width: parseInt(newWidth),
            height: parseInt(newHeight),
          });
          break;
        case "remove-audio":
          jobId = await api.ffmpegRemoveAudio(inputPath, outputPath);
          break;
        case "info":
          const info = await api.ffmpegGetMediaInfo(inputPath);
          alert(JSON.stringify(info, null, 2));
          setProcessing(false);
          return;
        default:
          throw new Error("Unknown tool");
      }

      // Poll for job status
      const pollJob = async () => {
        const currentJob = await api.ffmpegGetJob(jobId);
        if (currentJob) {
          setJob(currentJob);
          if (
            currentJob.status === "completed" ||
            currentJob.status === "failed" ||
            currentJob.status === "cancelled"
          ) {
            setProcessing(false);
            if (currentJob.status === "failed") {
              setError(currentJob.error || "Processing failed");
            }
          } else {
            setTimeout(pollJob, 500);
          }
        }
      };

      pollJob();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setProcessing(false);
    }
  };

  const renderToolForm = () => {
    switch (toolId) {
      case "trim":
        return (
          <>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="block text-sm font-medium text-text">
                  {t("startTime")}
                </label>
                <input
                  type="number"
                  value={startTime}
                  onChange={(e) => setStartTime(e.target.value)}
                  className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-text">
                  {t("endTime")}
                </label>
                <input
                  type="number"
                  value={endTime}
                  onChange={(e) => setEndTime(e.target.value)}
                  className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
                />
              </div>
            </div>
            <label className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                checked={fastCopy}
                onChange={(e) => setFastCopy(e.target.checked)}
                className="rounded border-border"
              />
              {t("fastCopy")}
            </label>
          </>
        );
      case "compress":
        return (
          <>
            <div>
              <label className="block text-sm font-medium text-text">
                {t("targetSize")}
              </label>
              <input
                type="number"
                value={targetSize}
                onChange={(e) => setTargetSize(e.target.value)}
                placeholder="Leave empty for quality-based"
                className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
              />
            </div>
            {!targetSize ? (
              <div>
                <label className="block text-sm font-medium text-text">
                  {t("qualityPreset")}
                </label>
                <select
                  value={qualityPreset}
                  onChange={(e) => setQualityPreset(e.target.value)}
                  className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
                >
                  <option value="ultrafast">Ultrafast</option>
                  <option value="fast">Fast</option>
                  <option value="medium">Medium</option>
                  <option value="slow">Slow</option>
                </select>
              </div>
            ) : null}
          </>
        );
      case "convert":
        return (
          <div>
            <label className="block text-sm font-medium text-text">
              {t("outputFormat")}
            </label>
            <select
              value={outputFormat}
              onChange={(e) => setOutputFormat(e.target.value)}
              className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
            >
              <option value="mp4">MP4</option>
              <option value="mkv">MKV</option>
              <option value="webm">WebM</option>
            </select>
          </div>
        );
      case "gif":
        return (
          <>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="block text-sm font-medium text-text">
                  {t("fps")}
                </label>
                <input
                  type="number"
                  value={fps}
                  onChange={(e) => setFps(e.target.value)}
                  className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-text">
                  {t("width")}
                </label>
                <input
                  type="number"
                  value={width}
                  onChange={(e) => setWidth(e.target.value)}
                  className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
                />
              </div>
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="block text-sm font-medium text-text">
                  {t("startTime")}
                </label>
                <input
                  type="number"
                  value={gifStartTime}
                  onChange={(e) => setGifStartTime(e.target.value)}
                  className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-text">
                  {t("gifDuration")}
                </label>
                <input
                  type="number"
                  value={gifDuration}
                  onChange={(e) => setGifDuration(e.target.value)}
                  className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
                />
              </div>
            </div>
          </>
        );
      case "extract-audio":
      case "convert-audio":
        return (
          <div>
            <label className="block text-sm font-medium text-text">
              {t("audioFormat")}
            </label>
            <select
              value={audioFormat}
              onChange={(e) => setAudioFormat(e.target.value)}
              className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
            >
              <option value="mp3">MP3</option>
              <option value="m4a">M4A</option>
              <option value="wav">WAV</option>
              <option value="opus">Opus</option>
            </select>
          </div>
        );
      case "resize":
        return (
          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-sm font-medium text-text">
                {t("newWidth")}
              </label>
              <input
                type="number"
                value={newWidth}
                onChange={(e) => setNewWidth(e.target.value)}
                className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-text">
                {t("newHeight")}
              </label>
              <input
                type="number"
                value={newHeight}
                onChange={(e) => setNewHeight(e.target.value)}
                className="mt-1 w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
              />
            </div>
          </div>
        );
      case "info":
        return (
          <p className="text-sm text-muted">
            Select a file to view detailed information
          </p>
        );
      default:
        return null;
    }
  };

  return (
    <Modal
      title={getToolTitle()}
      onClose={onClose}
      widthClass="w-[540px]"
      footer={
        <div className="flex justify-between">
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg border border-border px-4 py-2 text-sm text-text hover:bg-bg"
          >
            {t("close")}
          </button>
          <button
            type="button"
            onClick={startProcessing}
            disabled={!inputPath || (!outputPath && toolId !== "info") || processing}
            className="rounded-lg bg-accent px-4 py-2 text-sm text-white hover:bg-accent/90 disabled:cursor-not-allowed disabled:opacity-50"
          >
            {processing ? (
              <span className="flex items-center gap-2">
                <Loader2 size={16} className="animate-spin" />
                {t("processing")}
              </span>
            ) : toolId === "info" ? (
              "View Info"
            ) : (
              "Process"
            )}
          </button>
        </div>
      }
    >
      <div className="space-y-4">
        <div>
          <label className="block text-sm font-medium text-text">Input file</label>
          <div className="mt-1 flex gap-2">
            <input
              type="text"
              value={inputPath}
              readOnly
              placeholder={t("selectFile")}
              className="flex-1 rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
            />
            <button
              type="button"
              onClick={chooseInputFile}
              className="rounded-lg border border-border px-3 py-2 text-muted hover:bg-bg hover:text-text"
            >
              <Folder size={18} />
            </button>
          </div>
        </div>

        {toolId !== "info" ? (
          <div>
            <label className="block text-sm font-medium text-text">
              Output file
            </label>
            <div className="mt-1 flex gap-2">
              <input
                type="text"
                value={outputPath}
                onChange={(e) => setOutputPath(e.target.value)}
                placeholder="output.mp4"
                className="flex-1 rounded-lg border border-border bg-bg px-3 py-2 text-sm text-text focus:border-accent focus:outline-none"
              />
              <button
                type="button"
                onClick={chooseOutputFile}
                className="rounded-lg border border-border px-3 py-2 text-muted hover:bg-bg hover:text-text"
              >
                <Folder size={18} />
              </button>
            </div>
          </div>
        ) : null}

        {renderToolForm()}

        {job ? (
          <div className="rounded-lg border border-border bg-surface p-3">
            <div className="flex items-center justify-between">
              <span className="text-sm font-medium text-text">{job.operation}</span>
              {job.status === "completed" ? (
                <CheckCircle size={18} className="text-green-500" />
              ) : job.status === "failed" ? (
                <XCircle size={18} className="text-red-500" />
              ) : (
                <Loader2 size={18} className="animate-spin text-accent" />
              )}
            </div>
            <div className="mt-2 h-2 overflow-hidden rounded-full bg-bg">
              <div
                className="h-full bg-accent transition-all duration-300"
                style={{ width: `${job.progress}%` }}
              />
            </div>
            <p className="mt-1 text-xs text-muted">{job.progress.toFixed(1)}%</p>
            {job.status === "completed" && job.outputPath ? (
              <div className="mt-2 flex gap-2">
                <button
                  type="button"
                  onClick={() => job.outputPath && onOpenFile(job.outputPath)}
                  className="text-xs text-accent hover:underline"
                >
                  {t("openFile")}
                </button>
                <button
                  type="button"
                  onClick={() => job.outputPath && onOpenFolder(job.outputPath)}
                  className="text-xs text-accent hover:underline"
                >
                  {t("openFolder")}
                </button>
              </div>
            ) : null}
          </div>
        ) : null}

        {error ? (
          <div className="rounded-lg border border-red-500/20 bg-red-500/10 px-3 py-2 text-sm text-red-400">
            {error}
          </div>
        ) : null}
      </div>
    </Modal>
  );

  function getToolTitle(): string {
    const titles: Record<string, string> = {
      trim: t("trimVideo"),
      compress: t("compressVideo"),
      convert: t("convertFormat"),
      gif: t("videoToGif"),
      "extract-audio": t("extractAudio"),
      "convert-audio": t("convertAudio"),
      resize: t("changeResolution"),
      "remove-audio": t("removeAudio"),
      info: t("mediaInfo"),
    };
    return titles[toolId] || "Tool";
  }
}
