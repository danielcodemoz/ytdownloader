import type { ReactNode } from "react";
import type { DiagnosticsInfo } from "../../types";
import { Modal } from "../common/Modal";
import type { MessageKey } from "../../i18n";

interface DiagnosticsViewProps {
  info: DiagnosticsInfo | null;
  onCheckAgain: () => void;
  onOpenFolder: () => void;
  onInstallYtdlp?: () => void;
  installing?: boolean;
  onClose: () => void;
  t: (key: MessageKey) => string;
}

function Status({ ok, t }: { ok: boolean; t: (key: MessageKey) => string }) {
  return (
    <span className={ok ? "text-success" : "text-danger"}>
      {ok ? t("installed") : t("missing")}
    </span>
  );
}

export function DiagnosticsView({
  info,
  onCheckAgain,
  onOpenFolder,
  onInstallYtdlp,
  installing,
  onClose,
  t,
}: DiagnosticsViewProps) {
  return (
    <Modal
      title={t("diagnostics")}
      onClose={onClose}
      widthClass="w-[640px]"
      footer={
        <div className="flex justify-end gap-2">
          {info && !info.ytdlp.installed && onInstallYtdlp ? (
            <button
              type="button"
              className="h-10 rounded-lg bg-text px-4 text-sm text-bg disabled:opacity-50"
              onClick={onInstallYtdlp}
              disabled={installing}
            >
              {installing ? t("analyzing") : t("updateYtdlp")}
            </button>
          ) : null}
          <button
            type="button"
            className="h-10 rounded-lg border border-border px-4 text-sm"
            onClick={onCheckAgain}
          >
            {t("checkAgain")}
          </button>
          <button
            type="button"
            className="h-10 rounded-lg border border-border px-4 text-sm"
            onClick={onOpenFolder}
          >
            {t("openAppFolder")}
          </button>
        </div>
      }
    >
      {!info ? (
        <p className="text-sm text-muted">{t("analyzing")}</p>
      ) : (
        <div className="space-y-3 text-sm">
          <Row
            label="ytDownloader"
            value={`${t("version")} ${info.appVersion}`}
          />
          <Row
            label="yt-dlp"
            value={
              <>
                <Status ok={info.ytdlp.installed} t={t} />
                {info.ytdlp.version ? ` · ${info.ytdlp.version}` : ""}
              </>
            }
          />
          <Row
            label="FFmpeg"
            value={
              <>
                <Status ok={info.ffmpeg.installed} t={t} />
                {info.ffmpeg.version ? ` · ${info.ffmpeg.version}` : ""}
              </>
            }
          />
          <Row
            label="FFprobe"
            value={
              <>
                <Status ok={info.ffprobe.installed} t={t} />
                {info.ffprobe.version ? ` · ${info.ffprobe.version}` : ""}
              </>
            }
          />
          <Row
            label={t("internet")}
            value={
              <span className={info.internet ? "text-success" : "text-danger"}>
                {info.internet ? t("available") : t("unavailable")}
              </span>
            }
          />
          <Row
            label={t("downloadDirectory")}
            value={
              <span
                className={
                  info.downloadDirectoryValid ? "text-success" : "text-danger"
                }
              >
                {info.downloadDirectoryValid ? t("valid") : t("invalid")}
                <div className="mt-1 max-w-sm truncate text-xs text-muted">
                  {info.downloadDirectory}
                </div>
              </span>
            }
          />
          {!(info.ytdlp.installed && info.ffmpeg.installed && info.ffprobe.installed) ? (
            <p className="rounded-md border border-border bg-surface-2 p-3 text-sm">
              {t("missingComponent")}
            </p>
          ) : null}
        </div>
      )}
    </Modal>
  );
}

function Row({
  label,
  value,
}: {
  label: string;
  value: ReactNode;
}) {
  return (
    <div className="flex items-start justify-between gap-4 border-b border-border py-2">
      <span className="text-muted">{label}</span>
      <span className="text-right">{value}</span>
    </div>
  );
}
