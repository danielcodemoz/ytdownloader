use std::time::Duration;

use tauri::{AppHandle, Emitter};

use crate::sites::extract_supported_urls;

pub fn spawn_clipboard_watcher(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut last = String::new();
        loop {
            tokio::time::sleep(Duration::from_millis(700)).await;
            let Some(text) = read_clipboard() else {
                continue;
            };
            if text.is_empty() || text == last {
                continue;
            }
            last = text.clone();
            let urls = extract_supported_urls(&text);
            if !urls.is_empty() {
                let _ = app.emit("clipboard://urls", urls);
            }
        }
    });
}

fn read_clipboard() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

pub fn write_clipboard(text: &str) -> Result<(), String> {
    let mut clipboard = arboard::Clipboard::new().map_err(|error| error.to_string())?;
    clipboard
        .set_text(text.to_string())
        .map_err(|error| error.to_string())?;
    // X11 drops the clipboard when this handle is destroyed. Windows copies immediately.
    #[cfg(not(windows))]
    std::thread::sleep(std::time::Duration::from_millis(80));
    Ok(())
}
