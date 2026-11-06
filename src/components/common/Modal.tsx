import { useEffect, useId, type ReactNode } from "react";
import { X } from "lucide-react";

interface ModalProps {
  title: string;
  onClose: () => void;
  children: ReactNode;
  widthClass?: string;
  bodyClassName?: string;
  footer?: ReactNode;
  /** Render inline as a full page (sidebar views) instead of an overlay. */
  asPage?: boolean;
}

export function Modal({
  title,
  onClose,
  children,
  widthClass = "w-[720px]",
  bodyClassName,
  footer,
  asPage = false,
}: ModalProps) {
  const titleId = useId();
  useEffect(() => {
    if (asPage) return;
    const onKey = (event: KeyboardEvent) => {
      const dialogs = document.querySelectorAll('[role="dialog"][aria-modal="true"]');
      const topDialog = dialogs[dialogs.length - 1];
      if (event.key === "Escape" && topDialog?.getAttribute("aria-labelledby") === titleId) onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose, asPage, titleId]);

  if (asPage) {
    return (
      <section className="flex min-h-0 flex-1 flex-col">
        <header className="border-b border-border px-8 py-5">
          <h2 className="text-xl font-semibold">{title}</h2>
        </header>
        <div className="min-h-0 flex-1 overflow-y-auto px-8 py-5">
          <div className="mx-auto max-w-3xl">{children}</div>
        </div>
        {footer ? (
          <footer className="border-t border-border px-8 py-4">
            <div className="mx-auto max-w-3xl">{footer}</div>
          </footer>
        ) : null}
      </section>
    );
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-6"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        className={`flex max-h-[min(860px,92vh)] max-w-full flex-col overflow-hidden rounded-xl border border-border bg-surface shadow-[var(--shadow)] ${widthClass}`}
      >
        <header className="flex items-center justify-between border-b border-border px-5 py-4">
          <h2 id={titleId} className="text-lg font-medium">
            {title}
          </h2>
          <button
            type="button"
            onClick={onClose}
            className="rounded-md p-1 text-muted hover:bg-surface-2 hover:text-text"
            aria-label="Close"
          >
            <X size={18} />
          </button>
        </header>
        <div
          className={
            bodyClassName ?? "min-h-0 flex-1 overflow-y-auto px-5 py-4"
          }
        >
          {children}
        </div>
        {footer ? (
          <footer className="border-t border-border px-5 py-4">{footer}</footer>
        ) : null}
      </div>
    </div>
  );
}
