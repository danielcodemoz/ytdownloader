import type { AppSettings } from "../../types";
import type { MessageKey } from "../../i18n";
import { Select, Switch } from "./Controls";

const SPONSOR_CATEGORIES = [
  ["sponsor", "sponsorblockSponsor"],
  ["intro", "sponsorblockIntro"],
  ["outro", "sponsorblockOutro"],
  ["selfpromo", "sponsorblockSelfpromo"],
  ["interaction", "sponsorblockInteraction"],
] as const;

interface DownloadOptionsProps {
  settings: AppSettings;
  onChange: (partial: Partial<AppSettings>) => void;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

function Line({ label, hint, children }: { label: string; hint?: string; children: React.ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-4 border-b border-border py-2.5 last:border-b-0">
      <div className="min-w-0">
        <div className="text-sm">{label}</div>
        {hint ? <div className="text-xs text-muted">{hint}</div> : null}
      </div>
      <div className="shrink-0">{children}</div>
    </div>
  );
}

/** Subtitles, thumbnail, chapters and SponsorBlock: shared by Home and Settings. */
export function DownloadOptions({ settings, onChange, t }: DownloadOptionsProps) {
  const sponsorMode: "off" | "remove" | "mark" = settings.sponsorblockRemove.length
    ? "remove"
    : settings.sponsorblockMark.length
      ? "mark"
      : "off";
  const sponsorList =
    sponsorMode === "remove" ? settings.sponsorblockRemove : settings.sponsorblockMark;

  const setSponsorMode = (mode: string) => {
    const current = sponsorList.length ? sponsorList : ["sponsor"];
    onChange({
      sponsorblockRemove: mode === "remove" ? current : [],
      sponsorblockMark: mode === "mark" ? current : [],
    });
  };

  const toggleCategory = (category: string) => {
    const next = sponsorList.includes(category)
      ? sponsorList.filter((item) => item !== category)
      : [...sponsorList, category];
    onChange(
      sponsorMode === "remove"
        ? { sponsorblockRemove: next }
        : { sponsorblockMark: next },
    );
  };

  return (
    <div>
      <Line label={t("audioOnlyFormat")}>
        <Select
          label={t("audioOnlyFormat")}
          value={settings.audioOnlyFormat === "m4a" ? "m4a" : "mp3"}
          onChange={(value) => onChange({ audioOnlyFormat: value })}
        >
          <option value="mp3">MP3</option>
          <option value="m4a">M4A (AAC)</option>
        </Select>
      </Line>
      <Line label={t("subtitles")}>
        <Select
          label={t("subtitles")}
          value={settings.subtitles}
          onChange={(value) => onChange({ subtitles: value as AppSettings["subtitles"] })}
        >
          <option value="off">{t("subtitlesOff")}</option>
          <option value="auto">{t("subtitlesAuto")}</option>
          <option value="language">{t("subtitlesLanguage")}</option>
          <option value="all">{t("subtitlesAll")}</option>
        </Select>
      </Line>
      {settings.subtitles === "language" ? (
        <>
          <Line label={t("subtitleLanguage")} hint={t("subtitleLanguageHint")}>
            <input
              aria-label={t("subtitleLanguage")}
              value={settings.subtitleLanguage}
              onChange={(event) => onChange({ subtitleLanguage: event.target.value })}
              className="h-9 w-24 rounded-md border border-border bg-surface-2 px-2 text-sm"
            />
          </Line>
          <Line label={t("writeAutoSubtitles")}>
            <Switch
              label={t("writeAutoSubtitles")}
              checked={settings.writeAutoSubtitles}
              onChange={(checked) => onChange({ writeAutoSubtitles: checked })}
            />
          </Line>
        </>
      ) : null}
      {settings.subtitles !== "off" ? (
        <Line label={t("embedSubtitles")} hint={t("embedSubtitlesHint")}>
          <Switch
            label={t("embedSubtitles")}
            checked={settings.embedSubtitles}
            onChange={(checked) => onChange({ embedSubtitles: checked })}
          />
        </Line>
      ) : null}
      <Line label={t("embedThumbnailQuick")}>
        <Switch
          label={t("embedThumbnailQuick")}
          checked={settings.embedThumbnail}
          onChange={(checked) => onChange({ embedThumbnail: checked })}
        />
      </Line>
      <Line label={t("embedChapters")}>
        <Switch
          label={t("embedChapters")}
          checked={settings.embedChapters}
          onChange={(checked) => onChange({ embedChapters: checked, embedMetadata: checked || settings.embedMetadata })}
        />
      </Line>
      <Line label={t("sponsorblock")} hint={t("sponsorblockHint")}>
        <Select label={t("sponsorblock")} value={sponsorMode} onChange={setSponsorMode}>
          <option value="off">{t("subtitlesOff")}</option>
          <option value="remove">{t("sponsorblockRemove")}</option>
          <option value="mark">{t("sponsorblockMark")}</option>
        </Select>
      </Line>
      {sponsorMode !== "off" ? (
        <div className="flex flex-wrap gap-2 py-2.5">
          {SPONSOR_CATEGORIES.map(([id, key]) => {
            const on = sponsorList.includes(id);
            return (
              <button
                key={id}
                type="button"
                aria-pressed={on}
                onClick={() => toggleCategory(id)}
                className={`rounded-full border px-3 py-1 text-xs ${
                  on ? "border-text bg-text text-bg" : "border-border text-muted hover:text-text"
                }`}
              >
                {t(key)}
              </button>
            );
          })}
        </div>
      ) : null}
    </div>
  );
}
