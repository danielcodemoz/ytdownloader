//! Optional system-wide shortcuts (off by default): download the link that is
//! on the clipboard as video or as audio, without opening the window.

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::commands::AppState;
use crate::downloader::metadata::MetadataService;
use crate::models::{AppSettings, StartDownloadsRequest};

pub fn apply(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();
    if !settings.global_shortcuts_enabled {
        return Ok(());
    }
    let pairs = [
        (settings.shortcut_download_video.trim().to_string(), false),
        (settings.shortcut_download_audio.trim().to_string(), true),
    ];
    if !pairs[0].0.is_empty() && pairs[0].0.eq_ignore_ascii_case(&pairs[1].0) {
        return Err("The two shortcuts must be different.".into());
    }
    for (accelerator, audio) in pairs {
        if accelerator.is_empty() {
            continue;
        }
        shortcuts
            .on_shortcut(accelerator.as_str(), move |app, _shortcut, event| {
                if event.state == ShortcutState::Pressed {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        download_clipboard(app, audio).await;
                    });
                }
            })
            .map_err(|error| {
                format!("Could not use the shortcut {accelerator} (another app may own it): {error}")
            })?;
    }
    Ok(())
}

async fn download_clipboard(app: AppHandle, audio: bool) {
    let text = arboard::Clipboard::new()
        .ok()
        .and_then(|mut clipboard| clipboard.get_text().ok())
        .unwrap_or_default();
    let Some(url) = crate::sites::extract_supported_urls(&text).into_iter().next() else {
        crate::show_notification(&app, "ytDownloader", "Copy a video link first, then press the shortcut.");
        return;
    };
    let settings = crate::settings::load_settings(&app);
    if !crate::sites::is_youtube(&url) && !settings.rights_notice_accepted {
        crate::show_notification(
            &app,
            "ytDownloader",
            "Open ytDownloader once and accept the notice about other sites first.",
        );
        return;
    }
    let result = match MetadataService::analyze(&app, vec![url], Vec::new()).await {
        Ok(result) => result,
        Err(error) => {
            crate::show_notification(&app, "ytDownloader", &error.user_message());
            return;
        }
    };
    let videos: Vec<_> = result.videos.into_iter().filter(|v| v.available).collect();
    if videos.is_empty() {
        let reason = result
            .warnings
            .first()
            .cloned()
            .unwrap_or_else(|| "No video found at that link.".into());
        crate::show_notification(&app, "ytDownloader", &reason);
        return;
    }
    let first_title = videos[0].title.clone();
    let count = videos.len();
    let format = if audio { "mp3".to_string() } else { "mp4".to_string() };
    let quality = if audio { "best".to_string() } else { settings.default_quality.clone() };
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let queued = state.manager.enqueue(StartDownloadsRequest {
        videos,
        format,
        quality,
        output_directory: None,
    });
    let _ = app.emit("downloads://queued", queued.len());
    let kind = if audio { "audio" } else { "video" };
    let body = if count > 1 {
        format!("Downloading {count} items as {kind}.")
    } else {
        format!("Downloading as {kind}: {first_title}")
    };
    crate::show_notification(&app, "ytDownloader", &body);
}
