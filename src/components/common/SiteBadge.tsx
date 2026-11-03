import { SITE_LABELS, type SiteId } from "../../lib/sites";

export function SiteBadge({ site }: { site: SiteId }) {
  return (
    <span className="inline-flex items-center gap-1 rounded-full border border-border bg-surface-2 px-2 py-0.5 text-[11px] font-medium text-muted">
      <span className="h-1.5 w-1.5 rounded-full bg-accent" aria-hidden />
      {SITE_LABELS[site]}
    </span>
  );
}
