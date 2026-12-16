use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::errors::AppError;
use crate::models::AppSettings;

pub fn settings_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|err| AppError::Message(err.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("settings.json"))
}

pub fn default_download_dir(app: &AppHandle) -> String {
    app.path()
        .download_dir()
        .or_else(|_| app.path().home_dir().map(|home| home.join("Downloads")))
        .unwrap_or_else(|_| PathBuf::from("Downloads"))
        .to_string_lossy()
        .into_owned()
}

pub fn default_settings(app: &AppHandle) -> AppSettings {
    AppSettings {
        theme: "dark".into(),
        language: "en".into(),
        download_directory: default_download_dir(app),
        parallel_downloads: 2,
        skip_existing: true,
        create_playlist_folder: true,
        default_format: "mp4".into(),
        default_quality: "1080".into(),
        embed_metadata: true,
        embed_thumbnail: false,
        subtitles: "off".into(),
        subtitle_language: "en".into(),
        embed_subtitles: false,
        auth_mode: "none".into(),
        browser: "chrome".into(),
        enable_technical_logs: false,
        debug_mode: false,
        audio_only_format: "mp3".into(),
        write_auto_subtitles: false,
        embed_chapters: true,
        sponsorblock_remove: vec![],
        sponsorblock_mark: vec![],
        global_shortcuts_enabled: false,
        shortcut_download_video: "CommandOrControl+Shift+D".into(),
        shortcut_download_audio: "CommandOrControl+Shift+M".into(),
        rights_notice_accepted: false,
        card_glow: true,
        card_glow_width: "thick".into(),
        launch_at_startup: false,
    }
}

pub fn load_settings(app: &AppHandle) -> AppSettings {
    let Ok(path) = settings_path(app) else {
        return default_settings(app);
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return default_settings(app);
    };
    let mut settings = default_settings(app);
    if let Ok(saved) = serde_json::from_str::<AppSettings>(&raw) {
        settings = saved;
    }
    if settings.parallel_downloads < 1 {
        settings.parallel_downloads = 1;
    }
    if settings.parallel_downloads > 2 {
        settings.parallel_downloads = 2;
    }
    if settings.download_directory.trim().is_empty() {
        settings.download_directory = default_download_dir(app);
    }
    normalize_new_fields(&mut settings);
    settings
}

/// Settings saved by v1.0 lack the v1.1 fields; give them sane values.
pub fn normalize_new_fields(settings: &mut AppSettings) {
    if !matches!(settings.card_glow_width.as_str(), "thin" | "medium" | "thick") {
        settings.card_glow_width = "thick".into();
    }
    if settings.audio_only_format != "mp3" && settings.audio_only_format != "m4a" {
        settings.audio_only_format = "mp3".into();
    }
    if settings.shortcut_download_video.trim().is_empty() {
        settings.shortcut_download_video = "CommandOrControl+Shift+D".into();
    }
    if settings.shortcut_download_audio.trim().is_empty() {
        settings.shortcut_download_audio = "CommandOrControl+Shift+M".into();
    }
}

pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), AppError> {
    let path = settings_path(app)?;
    let json = serde_json::to_string_pretty(settings)?;
    std::fs::write(path, json)?;
    Ok(())
}

pub fn app_temp_dir(app: &AppHandle) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|err| AppError::Message(err.to_string()))?
        .join("temp");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn archive_path(app: &AppHandle, format: &str, quality: &str) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|err| AppError::Message(err.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    let mut tag: String = quality
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect();
    if tag.is_empty() {
        tag = "best".into();
    }
    let name = match format {
        "mp3" => format!("download-archive-mp3-{tag}.txt"),
        _ => format!("download-archive-mp4-{tag}.txt"),
    };
    Ok(dir.join(name))
}

#[cfg(test)]
mod glow_settings_tests {
    use crate::models::AppSettings;

    #[test]
    fn old_settings_default_card_glow_on_thick() {
        let json = r#"{"theme":"dark","language":"en","downloadDirectory":"D","parallelDownloads":2,"skipExisting":true,"createPlaylistFolder":true,"defaultFormat":"mp4","defaultQuality":"1080","embedMetadata":true,"embedThumbnail":false,"subtitles":"off","subtitleLanguage":"en","embedSubtitles":false,"authMode":"none","browser":"chrome","enableTechnicalLogs":false,"debugMode":false}"#;
        let s: AppSettings = serde_json::from_str(json).unwrap();
        assert!(s.card_glow);
        assert_eq!(s.card_glow_width, "thick");
    }

    #[test]
    fn saved_medium_is_kept_and_invalid_width_uses_thick() {
        let mut settings = crate::downloader::output::tests::settings(true);
        super::normalize_new_fields(&mut settings);
        assert_eq!(settings.card_glow_width, "medium");
        settings.card_glow_width = String::new();
        super::normalize_new_fields(&mut settings);
        assert_eq!(settings.card_glow_width, "thick");
    }
}
