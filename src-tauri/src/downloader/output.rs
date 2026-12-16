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

/// Folder name for a playlist or channel item. Falls back to the playlist id
/// when YouTube did not give a usable title, so those files never mix with
/// single videos in the download root.
pub fn playlist_folder_name(task: &DownloadTask) -> Option<String> {
    if let Some(title) = usable_playlist_title(task.playlist_title.as_deref()) {
        return Some(title);
    }
    let id = task.playlist_id.as_deref()?.trim();
    if id.is_empty() {
        return None;
    }
    let cleaned = sanitize_filename_component(id);
    if cleaned.is_empty() { None } else { Some(cleaned) }
}

pub fn expected_output_dir(settings: &AppSettings, task: &DownloadTask) -> PathBuf {
    if let Some(dir) = task.output_dir.as_deref().filter(|dir| !dir.trim().is_empty()) {
        return PathBuf::from(dir);
    }
    let base = PathBuf::from(&settings.download_directory);
    if task.playlist_id.is_some() || settings.create_playlist_folder {
        if let Some(folder) = playlist_folder_name(task) {
            return base.join(folder);
        }
    }
    base
}

/// Where one queued video is written.
/// A watched channel/playlist keeps its pinned folder.
/// A chosen schedule folder is the root: singles go there, and each playlist
/// gets its own subfolder. Otherwise the settings download directory is used.
pub fn task_output_directory(
    settings: &AppSettings,
    task: &DownloadTask,
    watched_dir: Option<&str>,
    override_dir: Option<&str>,
) -> PathBuf {
    if let Some(dir) = watched_dir.map(str::trim).filter(|dir| !dir.is_empty()) {
        return PathBuf::from(dir);
    }
    if let Some(dir) = override_dir.map(str::trim).filter(|dir| !dir.is_empty()) {
        let base = PathBuf::from(dir);
        if task.playlist_id.is_some() {
            if let Some(folder) = playlist_folder_name(task) {
                return base.join(folder);
            }
        }
        return base;
    }
    let mut bare = task.clone();
    bare.output_dir = None;
    expected_output_dir(settings, &bare)
}

pub fn quality_filename_tag(quality: &str) -> String {
    if quality.eq_ignore_ascii_case("best") {
        "best".into()
    } else {
        format!("{quality}p")
    }
}

fn is_emoji_or_symbol(c: char) -> bool {
    let u = c as u32;
    matches!(u,
        0x1F000..=0x1FAFF   // emoji, pictographs, flags, symbols
        | 0x2600..=0x27BF   // misc symbols, dingbats
        | 0x2B00..=0x2BFF   // arrows/stars
        | 0xFE00..=0xFE0F   // variation selectors
        | 0xE0000..=0xE007F // tag characters
        | 0x200D            // zero width joiner
        | 0x20E3            // keycap
    )
}

fn is_bidi_or_invisible(c: char) -> bool {
    matches!(c as u32,
        0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2069 | 0xFEFF | 0x061C | 0x00AD
    )
}

/// Turn a video title into a safe Windows file name stem. Removes bidi
/// controls, emoji, control and forbidden characters, collapses spaces and
/// caps length. Returns `<site>-<id>` when nothing useful is left.
pub fn safe_media_basename(title: &str, site: &str, id: &str) -> String {
    let forbidden = ['/', '\\', ':', '*', '?', '"', '<', '>', '|', '%', '#'];
    let mut out = String::new();
    let mut last_space = true;
    for c in title.chars() {
        if is_bidi_or_invisible(c) || is_emoji_or_symbol(c) {
            continue;
        }
        let c = if c.is_control() || forbidden.contains(&c) || c.is_whitespace() { ' ' } else { c };
        if c == ' ' {
            if !last_space { out.push(' '); }
            last_space = true;
        } else {
            out.push(c);
            last_space = false;
        }
    }
    let mut out: String = out.chars().take(120).collect();
    out = out.trim_matches(|c: char| c == ' ' || c == '.' || c == '-' || c == '_').to_string();
    let meaningful = out.chars().any(|c| c.is_alphanumeric());
    if !meaningful {
        let site = site.trim().to_lowercase().replace(' ', "-");
        let site = if site.is_empty() { "video".to_string() } else { site };
        let id: String = id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
        return if id.is_empty() { site } else { format!("{site}-{id}") };
    }
    const RESERVED: [&str; 22] = ["CON","PRN","AUX","NUL","COM1","COM2","COM3","COM4","COM5","COM6","COM7","COM8","COM9","LPT1","LPT2","LPT3","LPT4","LPT5","LPT6","LPT7","LPT8","LPT9"];
    if RESERVED.iter().any(|r| r.eq_ignore_ascii_case(&out)) {
        out.push('_');
    }
    out
}

fn task_basename(task: &DownloadTask) -> String {
    let site = crate::sites::detect_site(&task.url)
        .map(|s| s.label().to_string())
        .unwrap_or_else(|| "video".into());
    safe_media_basename(&task.title, &site, &task.video_id)
}

pub fn build_output_path(settings: &AppSettings, task: &DownloadTask) -> String {
    let dir = expected_output_dir(settings, task)
        .to_string_lossy()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_string();
    let tag = quality_filename_tag(&task.quality);
    // Literal text in a yt-dlp template: `%` is already stripped by the sanitizer.
    let name = task_basename(task);
    if task.playlist_id.is_some() {
        if let Some(index) = task.playlist_index.filter(|value| *value > 0) {
            return format!("{dir}/{index:02} - {name} [%(id)s] [{tag}].%(ext)s");
        }
    }
    format!("{dir}/{name} [%(id)s] [{tag}].%(ext)s")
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
        card_glow: true,
        card_glow_width: "medium".into(),
        launch_at_startup: false,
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
            output_dir: None,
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
            "C:/Users/User/Downloads/Ketha Son 2/01 - Video [%(id)s] [1080p].%(ext)s"
        );
        let na = build_output_path(&settings(true), &task(Some("NA"), Some(1)));
        assert!(!na.contains("/NA/"));
        assert!(na.ends_with("01 - Video [%(id)s] [1080p].%(ext)s"));
    }

    #[test]
    fn output_path_includes_quality_so_reruns_do_not_reuse_lower_files() {
        assert_eq!(quality_filename_tag("720"), "720p");
        assert_eq!(quality_filename_tag("best"), "best");
        let mut item = task(Some("Ketha Son 2"), Some(1));
        item.quality = "720".into();
        let path = build_output_path(&settings(true), &item);
        assert!(path.ends_with("01 - Video [%(id)s] [720p].%(ext)s"));
    }

    #[test]
    fn mixed_single_and_playlists_keep_separate_folders() {
        let prefs = settings(true);
        let mut single = task(None, None);
        single.playlist_id = None;
        single.playlist_title = None;
        single.playlist_index = None;
        let mut first = task(Some("Course A"), Some(1));
        first.playlist_id = Some("PLa".into());
        let mut second = task(Some("Course B"), Some(4));
        second.playlist_id = Some("PLb".into());
        second.video_id = "other".into();
        let single_dir = expected_output_dir(&prefs, &single);
        let first_dir = expected_output_dir(&prefs, &first);
        let second_dir = expected_output_dir(&prefs, &second);
        let root = PathBuf::from(r"C:\Users\User\Downloads");
        assert_eq!(single_dir, root);
        assert_eq!(first_dir, root.join("Course A"));
        assert_eq!(second_dir, root.join("Course B"));
        assert_ne!(first_dir, second_dir);
        assert!(!build_output_path(&prefs, &single).contains("Course"));
        let mut untitled = task(Some("NA"), Some(2));
        untitled.playlist_id = Some("PLbare".into());
        let bare = expected_output_dir(&prefs, &untitled);
        assert_ne!(bare, single_dir);
        assert!(bare.ends_with("PLbare"));
        let chosen = task_output_directory(
            &prefs,
            &first,
            None,
            Some(r"D:\Scheduled"),
        );
        assert_eq!(chosen, PathBuf::from(r"D:\Scheduled").join("Course A"));
        let pinned = task_output_directory(
            &prefs,
            &first,
            Some(r"D:\Channel"),
            Some(r"D:\Scheduled"),
        );
        assert_eq!(pinned, PathBuf::from(r"D:\Channel"));
        let single_chosen = task_output_directory(&prefs, &single, None, Some(r"D:\Scheduled"));
        assert_eq!(single_chosen, PathBuf::from(r"D:\Scheduled"));
    }

    #[test]
    fn playlist_items_always_get_their_own_folder() {
        let path = build_output_path(&settings(false), &task(Some("Affinity Course"), Some(2)));
        assert!(path.contains("/Affinity Course/"));
        assert!(path.contains("02 - "));
    }

    #[test]
    fn pinned_watch_destination_survives_title_and_settings_changes() {
        let mut item = task(Some("Renamed title"), Some(3));
        item.output_dir = Some("/original/downloads/First title".into());
        let mut changed = settings(false);
        changed.download_directory = "/new/downloads".into();
        assert_eq!(expected_output_dir(&changed, &item), PathBuf::from("/original/downloads/First title"));
        assert!(build_output_path(&changed, &item).starts_with("/original/downloads/First title/03 - "));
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


    #[test]
    fn sanitizer_arabic_and_emoji_title() {
        let title = "\u{202B}مرحبا بالعالم 🔥🔥\u{202C} - ✨ 😍";
        let out = safe_media_basename(title, "X", "2096946028205490176");
        assert_eq!(out, "مرحبا بالعالم");
        assert!(!out.chars().any(|c| (c as u32) >= 0x1F000));
    }

    #[test]
    fn sanitizer_only_emoji_or_empty_falls_back() {
        assert_eq!(safe_media_basename("   -   🔥 \u{200F}", "X", "2096946028205490176"), "x-2096946028205490176");
        assert_eq!(safe_media_basename("", "TikTok", "123"), "tiktok-123");
        assert_eq!(safe_media_basename("", "", ""), "video");
    }

    #[test]
    fn sanitizer_forbidden_chars_and_length() {
        assert_eq!(safe_media_basename("a<b>c:d\"e/f\\g|h?i*j%k", "X", "1"), "a b c d e f g h i j k");
        assert_eq!(safe_media_basename("  Hello   World.  ", "X", "1"), "Hello World");
        assert_eq!(safe_media_basename("CON", "X", "1"), "CON_");
        assert_eq!(safe_media_basename(&"a".repeat(500), "X", "1").chars().count(), 120);
    }

    #[test]
    fn x_task_output_path_is_clean() {
        let mut item = task(None, None);
        item.playlist_id = None;
        item.url = "https://x.com/user/status/2096946028205490176".into();
        item.video_id = "2096946028205490176".into();
        item.quality = "720".into();
        item.title = "\u{202B}🔥🔥\u{202C}  -  😍".into();
        let path = build_output_path(&settings(false), &item);
        assert!(path.ends_with("/x-2096946028205490176 [%(id)s] [720p].%(ext)s"), "{path}");
    }
}
