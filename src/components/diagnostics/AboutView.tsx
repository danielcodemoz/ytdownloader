import type { BinaryVersions } from "../../types";
import { Modal } from "../common/Modal";
import { AppLogo } from "../common/AppLogo";
import { shortToolVersion } from "../../lib/formatting";
import type { MessageKey } from "../../i18n";

interface AboutViewProps {
  versions: BinaryVersions | null;
  onClose: () => void;
  t: (key: MessageKey) => string;
}

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-baseline justify-between gap-4 py-2">
      <span className="text-xs uppercase tracking-wide text-muted">{label}</span>
      <span className="text-right text-sm">{value}</span>
    </div>
  );
}

export function AboutView({ versions, onClose, t }: AboutViewProps) {
  return (
    <Modal title={t("about")} onClose={onClose} widthClass="w-[440px]">
      <div className="flex flex-col items-center text-center">
        <AppLogo size={48} />
        <h3 className="mt-4 text-lg font-medium">{t("aboutTitle")}</h3>
        <p className="mt-1 text-sm text-muted">{t("aboutBlurb")}</p>
        <p className="mt-2 text-sm">{t("developedBy")}</p>
      </div>

      <div className="mt-6 divide-y divide-border rounded-lg border border-border px-4">
        <InfoRow label={t("appVersion")} value={versions?.appVersion ?? "1.0.0"} />
        <InfoRow
          label="yt-dlp"
          value={shortToolVersion(versions?.ytdlp.version) ?? t("missing")}
        />
        <InfoRow
          label="FFmpeg"
          value={shortToolVersion(versions?.ffmpeg.version) ?? t("missing")}
        />
      </div>

      <p className="mt-6 text-center text-xs leading-5 text-muted">
        {t("legalNote")}
      </p>
      <p className="mt-3 text-center text-xs text-muted">
        {t("thirdParty")}: {t("thirdPartyFile")}
      </p>
    </Modal>
  );
}
