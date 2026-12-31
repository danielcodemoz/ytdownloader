import { version as buildVersion } from "../../../package.json";
import type { AppUpdateInfo, BinaryVersions } from "../../types";
import { Modal } from "../common/Modal";
import { AppLogo } from "../common/AppLogo";
import { RightsNoticeText } from "../common/RightsNotice";
import { shortToolVersion } from "../../lib/formatting";
import type { MessageKey } from "../../i18n";
import { openUrl } from "@tauri-apps/plugin-opener";

const PORTFOLIO = "https://danielpro.dev";

function openPortfolio(event: React.MouseEvent) {
  event.preventDefault();
  openUrl(PORTFOLIO).catch(() => window.open(PORTFOLIO, "_blank", "noopener"));
}

export interface UpdateState {
  checking: boolean;
  installing: boolean;
  info: AppUpdateInfo | null;
  message: string | null;
  percent: number | null;
}

interface AboutViewProps {
  versions: BinaryVersions | null;
  update: UpdateState;
  onCheckUpdate: () => void;
  onInstallUpdate: () => void;
  onClose: () => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-baseline justify-between gap-4 py-2">
      <span className="text-xs uppercase tracking-wide text-muted">{label}</span>
      <span className="text-right text-sm">{value}</span>
    </div>
  );
}

export function AboutView({
  versions,
  update,
  onCheckUpdate,
  onInstallUpdate,
  onClose,
  t,
}: AboutViewProps) {
  const available = update.info?.available && update.info.version;
  return (
    <Modal title={t("about")} onClose={onClose} asPage>
      <div className="flex flex-col items-center text-center">
        <AppLogo size={48} />
        <h3 className="mt-4 text-lg font-medium">{t("aboutTitle")}</h3>
        <p className="mt-1 text-sm text-muted">{t("aboutBlurb")}</p>
        <p className="mt-2 text-sm">
          {t("developedBy")}{" "}
          <a
            href={PORTFOLIO}
            onClick={openPortfolio}
            className="font-medium text-accent underline-offset-2 hover:underline"
            title="danielpro.dev"
          >
            DanielPro
          </a>
        </p>
      </div>

      <div className="mx-auto mt-6 max-w-md divide-y divide-border rounded-lg border border-border px-4">
        <InfoRow label={t("appVersion")} value={versions?.appVersion ?? buildVersion} />
        <InfoRow
          label="yt-dlp"
          value={shortToolVersion(versions?.ytdlp.version) ?? t("missing")}
        />
        <InfoRow
          label="FFmpeg"
          value={shortToolVersion(versions?.ffmpeg.version) ?? t("missing")}
        />
      </div>

      <div className="mx-auto mt-4 flex max-w-md flex-col items-center gap-2">
        <div className="flex gap-2">
          <button
            type="button"
            onClick={onCheckUpdate}
            disabled={update.checking || update.installing}
            className="rounded-md border border-border px-4 py-2 text-sm disabled:opacity-50"
          >
            {update.checking ? t("checkingUpdates") : t("checkForAppUpdates")}
          </button>
          {available ? (
            <button
              type="button"
              onClick={onInstallUpdate}
              disabled={update.installing}
              className="rounded-md bg-accent px-4 py-2 text-sm font-medium text-white hover:bg-accent-hover disabled:opacity-50"
            >
              {update.installing
                ? update.percent !== null
                  ? `${t("installingUpdate")} ${update.percent}%`
                  : t("installingUpdate")
                : t("installUpdate", { version: update.info?.version ?? "" })}
            </button>
          ) : null}
        </div>
        {update.message ? (
          <p className="text-center text-xs text-muted" role="status">
            {update.message}
          </p>
        ) : null}
        {available && update.info?.notes ? (
          <p className="max-w-md whitespace-pre-line text-center text-xs text-muted">
            {update.info.notes}
          </p>
        ) : null}
      </div>

      <div className="mx-auto mt-6 max-w-md rounded-lg border border-border px-4 py-3 text-left">
        <h4 className="mb-2 text-xs font-semibold uppercase tracking-wide text-muted">
          {t("otherSites")}
        </h4>
        <RightsNoticeText t={t} />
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
