import { useEffect, useRef, useState } from "react";
import { CheckCircle, FileDown, FileVideo, Folder, Loader2, XCircle } from "lucide-react";
import { Modal } from "../common/Modal";
import { Select, Switch } from "../common/Controls";
import type { MessageKey } from "../../i18n";
import { api, onToolJob } from "../../lib/tauri";
import { formatBytes, formatDuration } from "../../lib/formatting";
import type { FFmpegJob, MediaInfo, ToolOptions } from "../../types";
import { folderOf, formatClock, inputExtensions, outputFormats, parseTime, supportsBatch, type ToolKey } from "./toolConfig";
import { ResizePreview, TrimEditor } from "./VideoEditor";
import { formatMediaInfoTxt, mediaInfoRows } from "../../lib/mediaInfo";

interface BatchItem {
  path: string;
  status: "pending" | "running" | "completed" | "failed" | "cancelled";
  progress: number;
  outputPath: string | null;
  error: string | null;
  jobId?: string;
}

const baseName = (path: string) => path.split(/[\\/]/).pop() ?? path;

interface ToolModalProps {
  toolId: ToolKey;
  title: string;
  onClose: () => void;
  onOpenFile: (path: string) => void;
  onOpenFolder: (path: string) => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

function errorText(err: unknown): string {
  return typeof err === "string" ? err : err instanceof Error ? err.message : String(err);
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <label className="flex items-center justify-between gap-4 py-2 text-sm">
      <span>{label}</span>
      <span className="shrink-0">{children}</span>
    </label>
  );
}

const inputClass = "h-9 w-28 rounded-md border border-border bg-surface-2 px-2 text-sm";

export function ToolModal({ toolId, title, onClose, onOpenFile, onOpenFolder, t }: ToolModalProps) {
  const [inputPath, setInputPath] = useState("");
  const [outputPath, setOutputPath] = useState("");
  const [info, setInfo] = useState<MediaInfo | null>(null);
  const [job, setJob] = useState<FFmpegJob | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [format, setFormat] = useState("");
  const [start, setStart] = useState("0");
  const [end, setEnd] = useState("");
  const [fastCopy, setFastCopy] = useState(true);
  const [sizeMode, setSizeMode] = useState<"quality" | "size">("quality");
  const [quality, setQuality] = useState("medium");
  const [targetSize, setTargetSize] = useState("25");
  const [fps, setFps] = useState("12");
  const [gifWidth, setGifWidth] = useState("480");
  const [gifDuration, setGifDuration] = useState("5");
  const [width, setWidth] = useState("1280");
  const [height, setHeight] = useState("-2");

  const [batch, setBatch] = useState<BatchItem[]>([]);
  const batchCancel = useRef(false);
  const batchMode = batch.length > 1;
  const batchRunning = batch.some((item) => item.status === "running");
  const formats = outputFormats(toolId, inputPath);
  const running = job?.status === "running" || job?.status === "queued" || batchRunning;
  const isVideo = info ? Boolean(info.width && info.height) : /\.(mp4|mkv|webm|mov|m4v|avi)$/i.test(inputPath);

  useEffect(() => {
    if (!formats.includes(format)) setFormat(formats[0] ?? "");
  }, [formats.join(","), format]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void onToolJob((next) => {
      setJob((current) => (current && current.id === next.id ? next : current));
      setBatch((items) =>
        items.map((item) =>
          item.jobId === next.id
            ? {
                ...item,
                progress: next.progress,
                outputPath: next.outputPath,
                error: next.error,
                status: next.status === "queued" ? "running" : next.status,
              }
            : item,
        ),
      );
    }).then((fn) => {
      unlisten = fn;
    });
    return () => unlisten?.();
  }, []);

  const chooseInput = async () => {
    setError(null);
    try {
      const filters = [{ name: t("mediaFiles"), extensions: inputExtensions(toolId) }];
      let path: string | null;
      if (supportsBatch(toolId)) {
        const paths = await api.chooseFiles({ title: t("selectFiles"), filters });
        if (!paths.length) return;
        setBatch(
          paths.length > 1
            ? paths.map((item) => ({ path: item, status: "pending", progress: 0, outputPath: null, error: null }))
            : [],
        );
        path = paths[0];
      } else {
        path = await api.chooseFile({ title: t("selectFile"), filters });
      }
      if (!path) return;
      setInputPath(path);
      setOutputPath("");
      setJob(null);
      setInfo(null);
      try {
        const probed = await api.ffmpegGetMediaInfo(path);
        setInfo(probed);
        if (probed.duration && toolId === "trim") setEnd(String(Math.floor(probed.duration)));
      } catch (err) {
        if (toolId === "info") setError(errorText(err));
      }
    } catch (err) {
      setError(errorText(err));
    }
  };

  const chooseOutput = async () => {
    try {
      const path = await api.saveFile({
        title: t("saveOutputAs"),
        defaultPath: outputPath || (inputPath ? inputPath.replace(/\.[^./\\]+$/, `.${format}`) : `output.${format}`),
        filters: [{ name: format.toUpperCase(), extensions: [format] }],
      });
      if (path) setOutputPath(path);
    } catch (err) {
      setError(errorText(err));
    }
  };

  const buildOptions = (): ToolOptions | string => {
    const options: ToolOptions = {};
    if (toolId === "trim") {
      const s = parseTime(start);
      const e = parseTime(end);
      if (s === null) return t("badTime");
      if (end.trim() && e === null) return t("badTime");
      options.start = s;
      options.end = e;
      options.fastCopy = fastCopy;
    } else if (toolId === "compress") {
      if (sizeMode === "size") {
        const mb = Number(targetSize);
        if (!(mb > 0)) return t("badNumber");
        options.targetSizeMb = mb;
      } else {
        options.quality = quality;
      }
    } else if (toolId === "gif") {
      const s = parseTime(start);
      const d = Number(gifDuration);
      if (s === null || !(d > 0)) return t("badTime");
      options.start = s;
      options.duration = d;
      options.fps = Math.round(Number(fps)) || 12;
      options.width = Math.round(Number(gifWidth)) || 480;
    } else if (toolId === "resize") {
      options.width = Math.round(Number(width));
      options.height = Math.round(Number(height));
      if (Number.isNaN(options.width) || Number.isNaN(options.height)) return t("badNumber");
    }
    return options;
  };

  // Runs the next pending batch file once the current one is done.
  useEffect(() => {
    if (!batchMode || batchRunning || batchCancel.current) return;
    const next = batch.findIndex((item) => item.status === "pending");
    if (next < 0 || !batch.some((item) => item.status !== "pending")) return;
    void runBatchItem(next);
  }, [batch]);

  const runBatchItem = async (index: number) => {
    const options = buildOptions();
    if (typeof options === "string") return;
    const path = batch[index].path;
    setBatch((items) => items.map((item, i) => (i === index ? { ...item, status: "running" } : item)));
    try {
      const started = await api.toolsStartJob({ tool: toolId as Exclude<ToolKey, "info">, inputPath: path, outputPath: "", format, options });
      setBatch((items) => items.map((item, i) => (i === index ? { ...item, jobId: started.id } : item)));
    } catch (err) {
      setBatch((items) => items.map((item, i) => (i === index ? { ...item, status: "failed", error: errorText(err) } : item)));
    }
  };

  const cancelBatch = () => {
    batchCancel.current = true;
    const current = batch.find((item) => item.status === "running");
    if (current?.jobId) void api.toolsCancelJob(current.jobId);
    setBatch((items) => items.map((item) => (item.status === "pending" ? { ...item, status: "cancelled" } : item)));
  };

  const start_ = async () => {
    if (toolId === "info") return;
    setError(null);
    const options = buildOptions();
    if (typeof options === "string") {
      setError(options);
      return;
    }
    if (batchMode) {
      batchCancel.current = false;
      setBatch((items) => items.map((item) => ({ ...item, status: "pending", progress: 0, outputPath: null, error: null, jobId: undefined })));
      await runBatchItem(0);
      return;
    }
    try {
      const started = await api.toolsStartJob({
        tool: toolId,
        inputPath,
        outputPath,
        format,
        options,
      });
      setJob(started);
    } catch (err) {
      setError(errorText(err));
    }
  };

  const outputFolder = job?.outputPath ? folderOf(job.outputPath) : null;

  const exportInfo = async () => {
    if (!info) return;
    setError(null);
    try {
      await api.saveFile({
        title: t("exportTxt"),
        defaultPath: `${inputPath.replace(/\.[^./\\]+$/, "")}-info.txt`,
        filters: [{ name: "TXT", extensions: ["txt"] }],
        textContents: formatMediaInfoTxt(info, inputPath, t),
      });
    } catch (err) {
      setError(errorText(err));
    }
  };

  return (
    <Modal
      title={title}
      onClose={onClose}
      widthClass="w-[560px]"
      footer={
        toolId === "info" ? (
          <div className="flex flex-wrap justify-end gap-3">
            <button type="button" onClick={() => void exportInfo()} disabled={!info} className="inline-flex items-center gap-2 rounded-md border border-border px-4 py-2 text-sm disabled:opacity-50">
              <FileDown size={16} /> {t("exportTxt")}
            </button>
            <button type="button" onClick={onClose} className="rounded-md border border-border px-4 py-2 text-sm">
              {t("close")}
            </button>
          </div>
        ) : (
          <div className="flex justify-end gap-2">
            {running && (job || batchMode) ? (
              <button
                type="button"
                onClick={() => (batchMode ? cancelBatch() : job && void api.toolsCancelJob(job.id))}
                className="rounded-md border border-border px-4 py-2 text-sm"
              >
                {t("cancel")}
              </button>
            ) : (
              <button type="button" onClick={onClose} className="rounded-md border border-border px-4 py-2 text-sm">
                {t("close")}
              </button>
            )}
            <button
              type="button"
              onClick={() => void start_()}
              disabled={!inputPath || running}
              className="rounded-md bg-accent px-5 py-2 text-sm font-medium text-white hover:bg-accent-hover disabled:opacity-50"
            >
              {running ? t("processing") : t("startTool")}
            </button>
          </div>
        )
      }
    >
      <div className="space-y-4">
        <div>
          <div className="mb-1 text-xs font-semibold uppercase tracking-wide text-muted">{t("inputFile")}</div>
          <button
            type="button"
            onClick={() => void chooseInput()}
            disabled={running}
            className="flex w-full items-center gap-3 rounded-lg border border-dashed border-border bg-surface-2 px-3 py-3 text-left text-sm hover:border-muted disabled:opacity-50"
          >
            <FileVideo size={18} className="shrink-0 text-muted" />
            <span className="truncate">
              {batchMode ? t("filesSelected", { count: batch.length }) : inputPath || (supportsBatch(toolId) ? t("selectFiles") : t("selectFile"))}
            </span>
          </button>
          {info && !batchMode ? (
            <p className="mt-1 text-xs text-muted">
              {[
                info.duration ? formatDuration(info.duration) : null,
                info.width && info.height ? `${info.width}×${info.height}` : null,
                info.codec,
                info.audioCodec,
                info.size ? formatBytes(info.size) : null,
              ]
                .filter(Boolean)
                .join(" · ")}
            </p>
          ) : null}
        </div>

        {toolId === "info" && info ? (
          <dl className="grid grid-cols-[minmax(7rem,auto)_minmax(0,1fr)] gap-x-5 gap-y-3 rounded-lg border border-border bg-surface-2 p-4 text-sm">
            {mediaInfoRows(info, inputPath, t).map(([label, value]) => (
              <div key={label} className="contents">
                <dt className="text-muted">{label}</dt>
                <dd className="min-w-0 break-words [overflow-wrap:anywhere]">{value}</dd>
              </div>
            ))}
          </dl>
        ) : null}

        {toolId !== "info" ? (
          <div className="rounded-lg border border-border px-4 py-1">
            {toolId === "trim" && inputPath && isVideo ? (
              <div className="py-3">
                <TrimEditor
                  path={inputPath}
                  knownDuration={info?.duration}
                  start={parseTime(start) ?? 0}
                  end={parseTime(end) ?? info?.duration ?? 0}
                  onChange={(s, e) => {
                    setStart(formatClock(s));
                    setEnd(formatClock(e));
                  }}
                  labels={{ setStart: t("setStartHere"), setEnd: t("setEndHere"), play: t("playPreview"), selection: t("selection") }}
                />
              </div>
            ) : null}
            {toolId === "resize" && inputPath && !batchMode ? (
              <div className="py-3">
                <ResizePreview
                  path={inputPath}
                  srcWidth={info?.width}
                  srcHeight={info?.height}
                  width={width}
                  height={height}
                  onChange={(w, h) => {
                    setWidth(w);
                    setHeight(h);
                  }}
                  customLabel={t("customSize")}
                />
              </div>
            ) : null}
            {toolId === "trim" ? (
              <>
                <Field label={t("startTime")}>
                  <input className={inputClass} value={start} onChange={(e) => setStart(e.target.value)} placeholder="0:00" />
                </Field>
                <Field label={t("endTime")}>
                  <input className={inputClass} value={end} onChange={(e) => setEnd(e.target.value)} placeholder="1:30" />
                </Field>
                <Field label={t("fastCopy")}>
                  <Switch label={t("fastCopy")} checked={fastCopy} onChange={setFastCopy} />
                </Field>
              </>
            ) : null}
            {toolId === "compress" ? (
              <>
                <Field label={t("compressBy")}>
                  <Select label={t("compressBy")} value={sizeMode} onChange={(v) => setSizeMode(v as "quality" | "size")}>
                    <option value="quality">{t("qualityPreset")}</option>
                    <option value="size">{t("targetSize")}</option>
                  </Select>
                </Field>
                {sizeMode === "quality" ? (
                  <Field label={t("qualityPreset")}>
                    <Select label={t("qualityPreset")} value={quality} onChange={setQuality}>
                      <option value="high">{t("presetHigh")}</option>
                      <option value="medium">{t("presetMedium")}</option>
                      <option value="low">{t("presetLow")}</option>
                    </Select>
                  </Field>
                ) : (
                  <Field label={t("targetSize")}>
                    <input className={inputClass} inputMode="decimal" value={targetSize} onChange={(e) => setTargetSize(e.target.value)} />
                  </Field>
                )}
              </>
            ) : null}
            {toolId === "gif" ? (
              <>
                <Field label={t("startTime")}>
                  <input className={inputClass} value={start} onChange={(e) => setStart(e.target.value)} />
                </Field>
                <Field label={t("gifDuration")}>
                  <input className={inputClass} inputMode="decimal" value={gifDuration} onChange={(e) => setGifDuration(e.target.value)} />
                </Field>
                <Field label={t("fps")}>
                  <input className={inputClass} inputMode="numeric" value={fps} onChange={(e) => setFps(e.target.value)} />
                </Field>
                <Field label={t("width")}>
                  <input className={inputClass} inputMode="numeric" value={gifWidth} onChange={(e) => setGifWidth(e.target.value)} />
                </Field>
              </>
            ) : null}
            {toolId === "resize" ? (
              <>
                <Field label={t("newWidth")}>
                  <input className={inputClass} inputMode="numeric" value={width} onChange={(e) => setWidth(e.target.value)} />
                </Field>
                <Field label={t("newHeight")}>
                  <input className={inputClass} inputMode="numeric" value={height} onChange={(e) => setHeight(e.target.value)} />
                </Field>
                <p className="pb-2 text-xs text-muted">{t("resizeHint")}</p>
              </>
            ) : null}
            {formats.length > 1 ? (
              <Field label={t("outputFormat")}>
                <Select label={t("outputFormat")} value={format} onChange={(v) => { setFormat(v); setOutputPath(""); }}>
                  {formats.map((item) => (
                    <option key={item} value={item}>
                      {item.toUpperCase()}
                    </option>
                  ))}
                </Select>
              </Field>
            ) : null}
            {batchMode ? (
              <p className="py-2 text-xs text-muted">{t("batchBesideInput")}</p>
            ) : (
            <div className="flex items-center justify-between gap-3 py-2 text-sm">
              <span className="shrink-0">{t("outputFile")}</span>
              <button
                type="button"
                onClick={() => void chooseOutput()}
                disabled={!inputPath || running}
                className="flex min-w-0 items-center gap-2 rounded-md border border-border px-3 py-1.5 text-xs disabled:opacity-50"
              >
                <Folder size={14} className="shrink-0" />
                <span className="truncate">{outputPath || t("besideInput")}</span>
              </button>
            </div>
            )}
          </div>
        ) : null}

        {batchMode ? (
          <div className="rounded-lg border border-border px-3 py-2" role="status">
            <ul className="max-h-48 space-y-1.5 overflow-y-auto">
              {batch.map((item) => (
                <li key={item.path} className="flex items-center gap-2 text-xs">
                  {item.status === "running" ? <Loader2 size={14} className="shrink-0 animate-spin" /> : null}
                  {item.status === "completed" ? <CheckCircle size={14} className="shrink-0 text-success" /> : null}
                  {item.status === "failed" || item.status === "cancelled" ? <XCircle size={14} className="shrink-0 text-danger" /> : null}
                  {item.status === "pending" ? <span className="h-3.5 w-3.5 shrink-0 rounded-full border border-border" /> : null}
                  <span className="min-w-0 flex-1 truncate" title={item.error ?? item.path}>{baseName(item.path)}</span>
                  {item.status === "running" ? <span className="tabular-nums text-muted">{Math.round(item.progress)}%</span> : null}
                  {item.status === "completed" && item.outputPath ? (
                    <button type="button" className="text-accent hover:underline" onClick={() => onOpenFile(item.outputPath!)}>
                      {t("openOutput")}
                    </button>
                  ) : null}
                </li>
              ))}
            </ul>
            {!batchRunning && batch.some((item) => item.status !== "pending") ? (
              <div className="mt-2 flex items-center justify-between border-t border-border pt-2 text-xs">
                <span>
                  {t("batchSummary", {
                    done: batch.filter((item) => item.status === "completed").length,
                    total: batch.length,
                    failed: batch.filter((item) => item.status === "failed").length,
                  })}
                </span>
                {batch.find((item) => item.outputPath) ? (
                  <button type="button" className="text-accent hover:underline" onClick={() => onOpenFolder(batch.find((item) => item.outputPath)!.outputPath!)}>
                    {t("openFolder")}
                  </button>
                ) : null}
              </div>
            ) : null}
          </div>
        ) : null}

        {job && !batchMode ? (
          <div className="rounded-lg border border-border px-4 py-3" role="status">
            <div className="flex items-center gap-2 text-sm">
              {running ? <Loader2 size={16} className="animate-spin" /> : null}
              {job.status === "completed" ? <CheckCircle size={16} className="text-success" /> : null}
              {job.status === "failed" || job.status === "cancelled" ? <XCircle size={16} className="text-danger" /> : null}
              <span>
                {running
                  ? `${t("processing")} ${Math.round(job.progress)}%`
                  : job.status === "completed"
                    ? t("jobCompleted")
                    : job.status === "cancelled"
                      ? t("jobCancelled")
                      : t("jobFailed")}
              </span>
            </div>
            {running ? (
              <div className="mt-2 h-1.5 overflow-hidden rounded-full bg-surface-2">
                <div className="h-full bg-accent transition-[width]" style={{ width: `${Math.max(2, job.progress)}%` }} />
              </div>
            ) : null}
            {job.error ? <p className="mt-2 text-xs text-muted">{job.error}</p> : null}
            {job.status === "completed" && job.outputPath ? (
              <div className="mt-3 flex flex-wrap gap-2">
                <button type="button" onClick={() => onOpenFile(job.outputPath!)} className="rounded-md border border-border px-3 py-1.5 text-xs">
                  {t("openOutput")}
                </button>
                {outputFolder ? (
                  <button type="button" onClick={() => onOpenFolder(job.outputPath!)} className="rounded-md border border-border px-3 py-1.5 text-xs">
                    {t("openFolder")}
                  </button>
                ) : null}
                <span className="w-full truncate text-xs text-muted">{job.outputPath}</span>
              </div>
            ) : null}
          </div>
        ) : null}

        {error ? (
          <p role="alert" className="rounded-lg border border-danger/30 bg-danger/10 px-3 py-2 text-sm">
            {error}
          </p>
        ) : null}
      </div>
    </Modal>
  );
}
