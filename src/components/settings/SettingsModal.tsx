import type { ReactNode } from "react";
import { Folder } from "lucide-react";
import type {
  AppSettings,
  BinaryVersions,
  BrowserChoice,
} from "../../types";
import { Modal } from "../common/Modal";
import { Select, Switch } from "../common/Controls";
import { shortToolVersion } from "../../lib/formatting";
import type { MessageKey } from "../../i18n";
import { DownloadOptions } from "../common/DownloadOptions";
import { RightsNoticeText } from "../common/RightsNotice";
import { ShortcutInput } from "./ShortcutInput";

interface SettingsModalProps {
  settings: AppSettings;
  versions: BinaryVersions | null;
  onChange: (settings: AppSettings) => void;
  onSave: () => void;
  onBrowse: () => void;
  onCheckUpdate: () => void;
  onUpdateYtdlp: () => void;
  onClearCache: () => void;
  onOpenAppFolder: () => void;
  onOpenDiagnostics: () => void;
  onClose: () => void;
  status: string | null;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

function Row({
  label,
  children,
}: {
  label: string;
  children: ReactNode;
}) {
  return (
    <div className="flex items-center justify-between gap-4 border-b border-border py-3 last:border-b-0">
      <span className="text-sm">{label}</span>
      <div className="shrink-0">{children}</div>
    </div>
  );
}

export function SettingsModal({
  settings,
  versions,
  onChange,
  onSave,
  onBrowse,
  onCheckUpdate,
  onUpdateYtdlp,
  onClearCache,
  onOpenAppFolder,
  onOpenDiagnostics,
  onClose,
  status,
  t,
}: SettingsModalProps) {
  const patch = (partial: Partial<AppSettings>) =>
    onChange({ ...settings, ...partial });

  return (
    <Modal
      title={t("settings")}
      onClose={onClose}
      asPage
      footer={
        <div className="flex flex-wrap items-center justify-between gap-4 rounded-lg border border-border bg-surface-2 p-3">
          <span className="text-sm text-muted" role="status">{status ?? ""}</span>
          <button
            type="button"
            onClick={onSave}
            className="h-10 min-w-28 rounded-lg bg-accent px-6 text-sm font-medium text-white hover:bg-accent-hover"
          >
            {t("save")}
          </button>
        </div>
      }
    >
      <section>
        <h3 className="mb-1 text-xs font-semibold tracking-wide text-muted uppercase">
          {t("general")}
        </h3>
        <Row label={t("theme")}>
          <Select
            label={t("theme")}
            value={settings.theme}
            onChange={(value) =>
              patch({ theme: value as AppSettings["theme"] })
            }
          >
            <option value="dark">{t("themeDark")}</option>
            <option value="light">{t("themeLight")}</option>
            <option value="system">{t("themeSystem")}</option>
          </Select>
        </Row>
        <Row label={t("cardGlow")}>
          <Switch
            label={t("cardGlow")}
            checked={settings.cardGlow ?? true}
            onChange={(checked) => patch({ cardGlow: checked })}
          />
        </Row>
        {(settings.cardGlow ?? true) && (
          <Row label={t("cardGlowWidth")}>
            <Select
              label={t("cardGlowWidth")}
              value={settings.cardGlowWidth ?? "thick"}
              onChange={(value) => patch({ cardGlowWidth: value as AppSettings["cardGlowWidth"] })}
            >
              <option value="thin">{t("glowThin")}</option>
              <option value="medium">{t("glowMedium")}</option>
              <option value="thick">{t("glowThick")}</option>
            </Select>
          </Row>
        )}
        <Row label={t("language")}>
          <Select
            label={t("language")}
            value={settings.language}
            onChange={(value) =>
              patch({ language: value as AppSettings["language"] })
            }
          >
            <option value="en">{t("languageEn")}</option>
            <option value="pt">{t("languagePt")}</option>
          </Select>
        </Row>
      </section>

      <section className="mt-5">
        <h3 className="mb-1 text-xs font-semibold tracking-wide text-muted uppercase">
          {t("downloadSettings")}
        </h3>
        <Row label={t("downloadLocation")}>
          <div className="flex items-center gap-2">
            <input
              readOnly
              value={settings.downloadDirectory}
              className="h-9 w-64 truncate rounded-md border border-border bg-surface-2 px-2 text-xs"
            />
            <button
              type="button"
              onClick={onBrowse}
              className="rounded-md border border-border p-2"
              aria-label={t("browse")}
            >
              <Folder size={14} />
            </button>
          </div>
        </Row>
        <Row label={`${t("parallelDownloads")} (${settings.parallelDownloads})`}>
          <input
            type="range"
            min={1}
            max={2}
            value={settings.parallelDownloads}
            onChange={(event) =>
              patch({ parallelDownloads: Number(event.target.value) })
            }
            aria-label={t("parallelDownloads")}
          />
        </Row>
        <Row label={t("skipExisting")}>
          <Switch
            label={t("skipExisting")}
            checked={settings.skipExisting}
            onChange={(checked) => patch({ skipExisting: checked })}
          />
        </Row>
        <Row label={t("launchAtStartup")}>
          <Switch
            label={t("launchAtStartup")}
            checked={settings.launchAtStartup}
            onChange={(checked) => patch({ launchAtStartup: checked })}
          />
        </Row>
        <p className="-mt-2 mb-3 text-xs text-muted">{t("launchAtStartupHint")}</p>
        <Row label={t("createPlaylistFolder")}>
          <Switch
            label={t("createPlaylistFolder")}
            checked={settings.createPlaylistFolder}
            onChange={(checked) => patch({ createPlaylistFolder: checked })}
          />
        </Row>
        <Row label={t("defaultFormat")}>
          <Select
            label={t("defaultFormat")}
            value={settings.defaultFormat}
            onChange={(value) =>
              patch({ defaultFormat: value as AppSettings["defaultFormat"] })
            }
          >
            <option value="mp4">{t("mp4")}</option>
            <option value="mp3">{t("mp3")}</option>
          </Select>
        </Row>
        <Row label={t("defaultQuality")}>
          <Select
            label={t("defaultQuality")}
            value={settings.defaultQuality}
            onChange={(value) =>
              patch({ defaultQuality: value as AppSettings["defaultQuality"] })
            }
          >
            <option value="best">{t("qualityBest")}</option>
            <option value="2160">{t("quality2160")}</option>
            <option value="1440">{t("quality1440")}</option>
            <option value="1080">{t("quality1080")}</option>
            <option value="720">{t("quality720")}</option>
            <option value="480">{t("quality480")}</option>
            <option value="360">{t("quality360")}</option>
          </Select>
        </Row>
      </section>

      <section className="mt-5">
        <h3 className="mb-1 text-xs font-semibold tracking-wide text-muted uppercase">
          {t("media")}
        </h3>
        <Row label={t("mergeFormat")}>
          <span className="text-sm text-muted">MP4</span>
        </Row>
        <Row label={t("embedMetadata")}>
          <Switch
            label={t("embedMetadata")}
            checked={settings.embedMetadata}
            onChange={(checked) => patch({ embedMetadata: checked })}
          />
        </Row>
        <DownloadOptions settings={settings} onChange={patch} t={t} />
      </section>

      <section className="mt-5">
        <h3 className="mb-1 text-xs font-semibold tracking-wide text-muted uppercase">
          {t("authentication")}
        </h3>
        <Row label={t("authentication")}>
          <Select
            label={t("authentication")}
            value={settings.authMode}
            onChange={(value) =>
              patch({ authMode: value as AppSettings["authMode"] })
            }
          >
            <option value="none">{t("authNone")}</option>
            <option value="browser">{t("authBrowser")}</option>
          </Select>
        </Row>
        {settings.authMode === "browser" ? (
          <Row label={t("browser")}>
            <Select
              label={t("browser")}
              value={settings.browser}
              onChange={(value) => patch({ browser: value as BrowserChoice })}
            >
              <option value="chrome">Chrome</option>
              <option value="edge">Edge</option>
              <option value="firefox">Firefox</option>
              <option value="brave">Brave</option>
              <option value="chromium">Chromium</option>
              <option value="opera">Opera</option>
              <option value="vivaldi">Vivaldi</option>
            </Select>
          </Row>
        ) : null}
        <p className="py-3 text-xs text-muted">{t("authWarning")}</p>
      </section>

      <section className="mt-5">
        <h3 className="mb-1 text-xs font-semibold tracking-wide text-muted uppercase">
          {t("globalShortcuts")}
        </h3>
        <Row label={t("shortcutsEnabled")}>
          <Switch
            label={t("globalShortcuts")}
            checked={settings.globalShortcutsEnabled}
            onChange={(checked) => patch({ globalShortcutsEnabled: checked })}
          />
        </Row>
        <Row label={t("shortcutDownloadVideo")}>
          <ShortcutInput
            label={t("shortcutDownloadVideo")}
            value={settings.shortcutDownloadVideo}
            recordLabel={t("rebindShortcut")}
            pressLabel={t("pressKeys")}
            onChange={(value) => patch({ shortcutDownloadVideo: value })}
          />
        </Row>
        <Row label={t("shortcutDownloadAudio")}>
          <ShortcutInput
            label={t("shortcutDownloadAudio")}
            value={settings.shortcutDownloadAudio}
            recordLabel={t("rebindShortcut")}
            pressLabel={t("pressKeys")}
            onChange={(value) => patch({ shortcutDownloadAudio: value })}
          />
        </Row>
        <p className="py-3 text-xs text-muted">{t("shortcutsHint")}</p>
      </section>

      <section className="mt-5">
        <h3 className="mb-1 text-xs font-semibold tracking-wide text-muted uppercase">
          {t("otherSites")}
        </h3>
        <div className="py-3">
          <RightsNoticeText t={t} />
          <p className="mt-3 text-xs text-muted">
            {settings.rightsNoticeAccepted ? t("rightsAccepted") : t("rightsNotYet")}
          </p>
        </div>
      </section>

      <section className="mt-5">
        <h3 className="mb-1 text-xs font-semibold tracking-wide text-muted uppercase">
          {t("advanced")}
        </h3>
        <Row label={t("ytdlpVersion")}>
          <span className="text-sm text-muted">
            {shortToolVersion(versions?.ytdlp.version) ?? t("missing")}
          </span>
        </Row>
        <Row label={t("ffmpegVersion")}>
          <span className="text-sm text-muted">
            {shortToolVersion(versions?.ffmpeg.version) ?? t("missing")}
          </span>
        </Row>
        <div className="flex flex-wrap gap-2 py-3">
          <button
            type="button"
            className="rounded-md border border-border px-3 py-1.5 text-xs"
            onClick={onCheckUpdate}
          >
            {t("checkForUpdates")}
          </button>
          <button
            type="button"
            className="rounded-md border border-border px-3 py-1.5 text-xs"
            onClick={onUpdateYtdlp}
          >
            {t("updateYtdlp")}
          </button>
          <button
            type="button"
            className="rounded-md border border-border px-3 py-1.5 text-xs"
            onClick={onClearCache}
          >
            {t("clearCache")}
          </button>
          <button
            type="button"
            className="rounded-md border border-border px-3 py-1.5 text-xs"
            onClick={onOpenAppFolder}
          >
            {t("openAppFolder")}
          </button>
          <button
            type="button"
            className="rounded-md border border-border px-3 py-1.5 text-xs"
            onClick={onOpenDiagnostics}
          >
            {t("diagnostics")}
          </button>
        </div>
        <Row label={t("enableTechnicalLogs")}>
          <Switch
            label={t("enableTechnicalLogs")}
            checked={settings.enableTechnicalLogs}
            onChange={(checked) => patch({ enableTechnicalLogs: checked })}
          />
        </Row>
        <Row label={t("debugMode")}>
          <Switch
            label={t("debugMode")}
            checked={settings.debugMode}
            onChange={(checked) => patch({ debugMode: checked })}
          />
        </Row>
      </section>

      <p className="mt-5 text-xs leading-5 text-muted">{t("legalNote")}</p>
    </Modal>
  );
}
