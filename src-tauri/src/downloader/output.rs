use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::models::{AppSettings, DownloadTask};
use crate::url_safety::sanitize_filename_component;

#[allow(dead_code)]
pub fn build_output_template(settings: &AppSettings, is_playlist: bool) -> String {
    if is_playlist && settings.create_playlist_folder {
        "%(playlist)s/%(playlist_index)02d - %(title)s [%(id)s].%(ext)s".into()
    } else if is_playlist {
        "%(playlist_index)02d - %(title)s [%(id)s].%(ext)s".into()
    } else {
        "%(title)s [%(id)s].%(ext)s".into()
    }
}

pub fn usable_playlist_title(title: Option<&str>) -> Option<String> {
    let title = title.map(str::trim).filter(|value| {
        !value.is_empty()
            && !value.eq_ignore_ascii_case("na")
            && !value.eq_ignore_ascii_case("n/a")
            && *value != "NA"
    })?;
    let cleaned = sanitize_filename_component(title);
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

pub fn expected_output_dir(settings: &AppSettings, task: &DownloadTask) -> PathBuf {
    let base = PathBuf::from(&settings.download_directory);
    let from_playlist = usable_playlist_title(task.playlist_title.as_deref());
    if let Some(folder) = from_playlist {
        if settings.create_playlist_folder || task.playlist_id.is_some() {
            return base.join(folder);
        }
    }
    base
}

pub fn quality_filename_tag(quality: &str) -> String {
    if quality.eq_ignore_ascii_case("best") {
        "best".into()
    } else {
        format!("{quality}p")
    }
}

pub fn build_output_path(settings: &AppSettings, task: &DownloadTask) -> String {
    let dir = expected_output_dir(settings, task)
        .to_string_lossy()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_string();
    let tag = quality_filename_tag(&task.quality);
    if task.playlist_id.is_some() {
        if let Some(index) = task.playlist_index.filter(|value| *value > 0) {
            return format!("{dir}/{index:02} - %(title)s [%(id)s] [{tag}].%(ext)s");
        }
    }
    format!("{dir}/%(title)s [%(id)s] [{tag}].%(ext)s")
}

pub fn is_intermediate_media_path(path: &str) -> bool {
    let name = Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path);
    let lower = name.to_lowercase();
    if lower.ends_with(".part") || lower.ends_with(".ytdl") || lower.ends_with(".temp") {
        return true;
    }
    if let Some((stem, _)) = name.rsplit_once('.') {
        if let Some((_, id)) = stem.rsplit_once(".f") {
            return !id.is_empty() && id.chars().all(|c| c.is_ascii_digit());
        }
    }
    false
}

pub fn is_final_media_path(path: &str, format: &str) -> bool {
    if path.trim().is_empty() || is_intermediate_media_path(path) {
        return false;
    }
    let lower = path.to_lowercase();
    match format {
        "mp3" => lower.ends_with(".mp3") || lower.ends_with(".m4a"),
        _ => {
            lower.ends_with(".mp4")
                || lower.ends_with(".mkv")
                || lower.ends_with(".webm")
                || lower.ends_with(".mov")
        }
    }
}

pub fn find_downloaded_file(settings: &AppSettings, task: &DownloadTask) -> Option<String> {
    if let Some(path) = task.output_path.as_ref() {
        if Path::new(path).is_file() && is_final_media_path(path, &task.format) {
            return Some(path.clone());
        }
    }
    let dir = expected_output_dir(settings, task);
    let exts: &[&str] = if task.format == "mp3" { &["mp3", "m4a"] } else { &["mp4"] };
    let id = task.video_id.to_lowercase();
    let mut best: Option<(SystemTime, PathBuf)> = None;
    let entries = std::fs::read_dir(&dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(name) => name.to_string(),
            None => continue,
        };
        let lower_name = name.to_lowercase();
        if !exts.iter().any(|ext| lower_name.ends_with(&format!(".{ext}"))) {
            continue;
        }
        if is_intermediate_media_path(&path.to_string_lossy()) {
            continue;
        }
        let matches_id = name.to_lowercase().contains(&id);
        if !matches_id {
            continue;
        }
        let modified = entry
            .metadata()
            .ok()
            .and_then(|meta| meta.modified().ok())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        match &best {
            Some((time, _)) if modified <= *time => {}
            _ => best = Some((modified, path)),
        }
    }
    best.map(|(_, path)| path.to_string_lossy().into_owned())
}


/// Shortest edge in pixels — matches how people label 720p for landscape and portrait.
pub fn delivered_quality_height(width: u32, height: u32) -> u32 {
    width.min(height)
}

pub fn parse_requested_height(quality: &str) -> Option<u32> {
    if quality.eq_ignore_ascii_case("best") {
        return None;
    }
    quality.parse().ok().filter(|h| *h > 0)
}

/// True when the file is materially below the requested ladder step (allows ~10% slack).
pub fn quality_below_requested(requested: u32, width: u32, height: u32) -> bool {
    let delivered = delivered_quality_height(width, height);
    let floor = requested.saturating_mul(9) / 10;
    delivered < floor
}

pub fn quality_mismatch_tag(requested: &str, delivered_height: u32) -> String {
    let requested_tag = quality_filename_tag(requested);
    format!("{requested_tag}→{delivered_height}p")
}

/// Replace a trailing `[720p]` / `[best]` quality tag in the filename with `actual_tag`.
pub fn rename_quality_tag(path: &Path, requested: &str, actual_tag: &str) -> Result<PathBuf, String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Invalid output filename".to_string())?;
    let requested_tag = quality_filename_tag(requested);
    let needle = format!("[{requested_tag}]");
    let replacement = format!("[{actual_tag}]");
    let new_name = if name.contains(&needle) {
        name.replacen(&needle, &replacement, 1)
    } else if let Some((stem, ext)) = name.rsplit_once('.') {
        format!("{stem} {replacement}.{ext}")
    } else {
        format!("{name} {replacement}")
    };
    if new_name == name {
        return Ok(path.to_path_buf());
    }
    let dest = parent.join(&new_name);
    if dest.exists() {
        return Err(format!("Target already exists: {}", dest.display()));
    }
    std::fs::rename(path, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

pub fn quality_fallback_warning(language: &str, requested: &str, width: u32, height: u32) -> String {
    let delivered = delivered_quality_height(width, height);
    let pt = language.to_ascii_lowercase().starts_with("pt");
    if pt {
        format!(
            "Pediste {requested}p, mas o YouTube só entregou {delivered}p ({width}×{height}). Ficheiro renomeado."
        )
    } else {
        format!(
            "You asked for {requested}p, but YouTube only delivered {delivered}p ({width}×{height}). File renamed."
        )
    }
}


#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::models::{AppSettings, DownloadStatus, DownloadTask};

    pub(crate) fn settings(create_folder: bool) -> AppSettings {
        AppSettings {
            theme: "dark".into(),
            language: "en".into(),
            download_directory: r"C:\Users\User\Downloads".into(),
            parallel_downloads: 2,
            skip_existing: true,
            create_playlist_folder: create_folder,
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
            embed_chapters: false,
            sponsorblock_remove: vec![],
            sponsorblock_mark: vec![],
            global_shortcuts_enabled: false,
            shortcut_download_video: "CommandOrControl+Shift+D".into(),
            shortcut_download_audio: "CommandOrControl+Shift+M".into(),
            rights_notice_accepted: false,
        }
    }

    pub(crate) fn task(title: Option<&str>, index: Option<i64>) -> DownloadTask {
        DownloadTask {
            id: "t1".into(),
            video_id: "abc".into(),
            url: "https://www.youtube.com/watch?v=abc".into(),
            title: "Video".into(),
            thumbnail: None,
            duration: None,
            uploader: None,
            quality: "1080".into(),
            format: "mp4".into(),
            status: DownloadStatus::Queued,
            progress: 0.0,
            speed: None,
            eta: None,
            downloaded_bytes: 0,
            total_bytes: None,
            output_path: None,
            error: None,
            technical_details: None,
            started_at: None,
            completed_at: None,
            audio_language: None,
            playlist_id: Some("PLtest".into()),
            playlist_title: title.map(ToString::to_string),
            playlist_index: index,
        }
    }

    #[test]
    fn single_video_template() {
        assert_eq!(
            build_output_template(&settings(true), false),
            "%(title)s [%(id)s].%(ext)s"
        );
    }

    #[test]
    fn playlist_uses_real_name_not_na() {
        let path = build_output_path(&settings(true), &task(Some("Ketha Son 2"), Some(1)));
        assert_eq!(
            path,
            "C:/Users/User/Downloads/Ketha Son 2/01 - %(title)s [%(id)s] [1080p].%(ext)s"
        );
        let na = build_output_path(&settings(true), &task(Some("NA"), Some(1)));
        assert!(!na.contains("/NA/"));
        assert!(na.ends_with("01 - %(title)s [%(id)s] [1080p].%(ext)s"));
    }

    #[test]
    fn output_path_includes_quality_so_reruns_do_not_reuse_lower_files() {
        assert_eq!(quality_filename_tag("720"), "720p");
        assert_eq!(quality_filename_tag("best"), "best");
        let mut item = task(Some("Ketha Son 2"), Some(1));
        item.quality = "720".into();
        let path = build_output_path(&settings(true), &item);
        assert!(path.ends_with("01 - %(title)s [%(id)s] [720p].%(ext)s"));
    }

    #[test]
    fn playlist_items_always_get_their_own_folder() {
        let path = build_output_path(&settings(false), &task(Some("Affinity Course"), Some(2)));
        assert!(path.contains("/Affinity Course/"));
        assert!(path.contains("02 - "));
    }

    #[test]
    fn detects_intermediate_format_files() {
        assert!(is_intermediate_media_path(r"C:\dl\Video.f137.mp4"));
        assert!(is_intermediate_media_path("track.f140.m4a.part"));
        assert!(!is_intermediate_media_path(r"C:\dl\Ketha Son 2\01 - Track [abc].mp3"));
        assert!(is_final_media_path(r"C:\dl\video [abc].mp4", "mp4"));
        assert!(!is_final_media_path(r"C:\dl\video.f401.mp4", "mp4"));
    }

    #[test]
    fn delivered_height_uses_short_edge() {
        assert_eq!(delivered_quality_height(1280, 720), 720);
        assert_eq!(delivered_quality_height(720, 1280), 720);
        assert_eq!(delivered_quality_height(640, 360), 360);
    }

    #[test]
    fn below_requested_allows_small_slack() {
        assert!(!quality_below_requested(720, 1280, 720));
        assert!(quality_below_requested(720, 640, 360));
        assert!(quality_below_requested(1080, 1280, 720));
        assert!(!quality_below_requested(720, 1280, 700)); // within 10%
    }

    #[test]
    fn mismatch_tag_shows_requested_to_actual() {
        assert_eq!(quality_mismatch_tag("720", 360), "720p→360p");
    }

}
