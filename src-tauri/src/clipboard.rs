use std::time::Duration;

use tauri::{AppHandle, Emitter};

use crate::url_safety::extract_youtube_urls;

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
            let urls = extract_youtube_urls(&text);
            if !urls.is_empty() {
                let _ = app.emit("clipboard://urls", urls);
            }
        }
    });
}

fn read_clipboard() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}
