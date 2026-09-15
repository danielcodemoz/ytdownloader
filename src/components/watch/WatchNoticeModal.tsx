import type { WatchNotice } from "../../types";
import { Modal } from "../common/Modal";
import type { MessageKey } from "../../i18n";

interface WatchNoticeModalProps {
  notice: WatchNotice;
  onDownload: () => void;
  onClose: () => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

export function WatchNoticeModal({
  notice,
  onDownload,
  onClose,
  t,
}: WatchNoticeModalProps) {
  return (
    <Modal
      title={t("newVideosTitle")}
      onClose={onClose}
      widthClass="w-[480px]"
      footer={
        <div className="flex justify-end gap-2">
          <button
            type="button"
            className="rounded-md border border-border px-3 py-2 text-sm"
            onClick={onClose}
          >
            {t("later")}
          </button>
          {notice.autoQueued ? null : (
            <button
              type="button"
              className="rounded-md bg-text px-3 py-2 text-sm text-bg"
              onClick={onDownload}
            >
              {t("downloadNew")}
            </button>
          )}
        </div>
      }
    >
      <p className="text-sm">
        {t(notice.autoQueued ? "newVideosAuto" : "newVideosBody", {
          n: notice.videos.length,
          title: notice.playlist.title,
        })}
      </p>
      <ul className="mt-4 max-h-56 space-y-2 overflow-y-auto">
        {notice.videos.slice(0, 12).map((video) => (
          <li key={video.id} className="truncate text-sm text-muted">
            {video.title}
          </li>
        ))}
      </ul>
    </Modal>
  );
}
