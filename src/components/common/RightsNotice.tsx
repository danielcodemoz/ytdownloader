import { Modal } from "./Modal";
import type { MessageKey } from "../../i18n";

interface RightsNoticeProps {
  onAccept: () => void;
  onClose: () => void;
  t: (key: MessageKey) => string;
}

export function RightsNoticeText({ t }: { t: (key: MessageKey) => string }) {
  return (
    <div className="space-y-2 text-sm leading-6">
      <p>{t("rightsBody1")}</p>
      <p>{t("rightsBody2")}</p>
      <p className="text-muted">{t("rightsBody3")}</p>
    </div>
  );
}

/** Shown the first time a non-YouTube link is used. */
export function RightsNotice({ onAccept, onClose, t }: RightsNoticeProps) {
  return (
    <Modal
      title={t("rightsTitle")}
      onClose={onClose}
      widthClass="w-[480px]"
      footer={
        <div className="flex justify-end gap-2">
          <button
            type="button"
            onClick={onClose}
            className="rounded-md border border-border px-4 py-2 text-sm"
          >
            {t("cancel")}
          </button>
          <button
            type="button"
            onClick={onAccept}
            className="rounded-md bg-accent px-4 py-2 text-sm font-medium text-white hover:bg-accent-hover"
          >
            {t("rightsAccept")}
          </button>
        </div>
      }
    >
      <RightsNoticeText t={t} />
    </Modal>
  );
}
