import type { DownloadTask } from "../../types";
import { usePointerReorder } from "../../hooks/usePointerReorder";
import { QueueItem } from "./QueueItem";
import type { MessageKey } from "../../i18n";

interface QueueListProps {
  tasks: DownloadTask[];
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
  onCancel: (id: string) => void;
  onRetry: (id: string) => void;
  onRemove: (id: string) => void;
  onRetryFailed: () => void;
  onCancelAll: () => void;
  onClearCompleted: () => void;
  onOpenFile: (path: string) => void;
  onOpenFolder: (path: string) => void;
  onPause: (id: string) => void;
  onResume: (id: string) => void;
  onReorder: (ids: string[]) => void;
}

export function QueueList({
  tasks,
  t,
  onCancel,
  onRetry,
  onRemove,
  onRetryFailed,
  onCancelAll,
  onClearCompleted,
  onOpenFile,
  onOpenFolder,
  onPause,
  onResume,
  onReorder,
}: QueueListProps) {
  const { dragId, startDrag } = usePointerReorder(
    tasks.map((task) => task.id),
    onReorder,
  );
  const completed = tasks.filter((task) => task.status === "completed" || task.status === "skipped").length;
  const failed = tasks.filter((task) => task.status === "failed").length;
  const active = tasks.some(
    (task) =>
      task.status === "queued" ||
      task.status === "preparing" ||
      task.status === "downloading" ||
      task.status === "merging",
  );

  return (
    <section className="mx-auto flex min-h-0 w-full max-w-4xl flex-1 flex-col overflow-hidden px-6 py-5">
      <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border bg-surface p-3">
        <p className="text-sm text-muted">
          {t("summaryCompleted", { completed })}
          {failed ? ` · ${t("summaryFailed", { failed })}` : ""}
        </p>
        <div className="flex flex-wrap gap-2 text-xs">
          {failed > 0 ? (
            <button className="rounded-md border border-border px-2 py-1" onClick={onRetryFailed}>
              {t("retryFailed")}
            </button>
          ) : null}
          {active ? (
            <button className="rounded-md border border-border px-2 py-1" onClick={onCancelAll}>
              {t("cancelAll")}
            </button>
          ) : null}
          <button className="rounded-md border border-border px-2 py-1" onClick={onClearCompleted}>
            {t("clearCompleted")}
          </button>
        </div>
      </div>
      <div className="flex-1 space-y-2 overflow-y-auto pr-1">
        {tasks.map((task) => (
          <QueueItem
            key={task.id}
            task={task}
            t={t}
            onCancel={onCancel}
            onRetry={onRetry}
            onRemove={onRemove}
            onOpenFile={onOpenFile}
            onOpenFolder={onOpenFolder}
            onPause={onPause}
            onResume={onResume}
            dragging={dragId === task.id}
            onHandlePointerDown={(event) => startDrag(task.id, event)}
          />
        ))}
      </div>
    </section>
  );
}
