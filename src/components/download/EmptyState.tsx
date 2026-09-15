import { Download } from "lucide-react";
import { Spinner } from "../common/Spinner";
import type { MessageKey } from "../../i18n";

interface EmptyStateProps {
  analyzing: boolean;
  t: (key: MessageKey) => string;
}

export function EmptyState({ analyzing, t }: EmptyStateProps) {
  if (analyzing) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center gap-4 pb-16">
        <Spinner size={32} />
        <p className="text-sm text-muted">{t("analyzing")}</p>
      </div>
    );
  }

  return (
    <div className="flex flex-1 flex-col items-center justify-center pb-16 text-center">
      <div className="mb-6 flex h-24 w-24 items-center justify-center rounded-3xl border border-border bg-surface text-muted">
        <Download size={40} strokeWidth={1.4} />
      </div>
      <h2 className="text-xl font-medium">{t("emptyTitle")}</h2>
      <p className="mt-2 max-w-md text-sm text-muted">{t("emptySubtitle")}</p>
    </div>
  );
}
