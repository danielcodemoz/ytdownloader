use serde_json::Value;
use tauri::{AppHandle, Emitter};

use crate::binaries::{resolve_ffmpeg, resolve_ytdlp};
use crate::downloader::runner::{extract_json, extract_json_lines, YtDlpRunner};
use crate::errors::{map_ytdlp_error, AppError};
use crate::models::{
    AnalyzeProgressEvent, AnalyzeResult, AudioProbeResult, AudioTrack, PlaylistSummary, VideoItem,
};
use crate::settings;
use crate::url_safety::{
    canonical_youtube_url, extract_video_id_str, is_allowed_youtube_url, is_playlist_url,
    watch_videos_ids, yt_search_url,
};

pub struct MetadataService;

impl MetadataService {
    pub async fn analyze(
        app: &AppHandle,
        urls: Vec<String>,
        queries: Vec<String>,
    ) -> Result<AnalyzeResult, AppError> {
        let settings = settings::load_settings(app);
        let runner = YtDlpRunner::new(resolve_ytdlp(app)?, resolve_ffmpeg(app)?);
        let mut videos = Vec::new();
        let mut playlists = Vec::new();
        let mut invalid_urls = Vec::new();
        let mut warnings = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut video_urls = Vec::new();
        let mut playlist_urls = Vec::new();

        let mut generated_indexes: std::collections::HashMap<String, i64> =
            std::collections::HashMap::new();
        let mut seen_playlists = std::collections::HashSet::new();
        let mut other_urls: Vec<String> = Vec::new();
        for url in urls {
            if crate::sites::is_blocked_url(&url) {
                warnings.push(BLOCKED_SITE_MESSAGE.into());
                invalid_urls.push(url);
                continue;
            }
            if !is_allowed_youtube_url(&url) {
                if crate::sites::is_supported_url(&url) {
                    let trimmed = url.trim().to_string();
                    if !other_urls.contains(&trimmed) {
                        other_urls.push(trimmed);
                    }
                } else {
                    invalid_urls.push(url);
                }
                continue;
            }
            let url = canonical_youtube_url(&url);
            let generated = watch_videos_ids(&url);
            if !generated.is_empty() {
                for (index, id) in generated.into_iter().enumerate() {
                    generated_indexes.entry(id.clone()).or_insert((index + 1) as i64);
                    video_urls.push(format!("https://www.youtube.com/watch?v={id}"));
                }
                continue;
            }
            if is_playlist_url(&url) {
                if seen_playlists.insert(url.clone()) {
                    playlist_urls.push(url);
                }
            } else {
                video_urls.push(url);
            }
        }

        let total = video_urls.len() + playlist_urls.len() + other_urls.len() + queries.len();
        let _ = app.emit(
            "analyze://progress",
            AnalyzeProgressEvent {
                current: 1,
                total: total.max(1),
                message: "Analyzing videos...".into(),
            },
        );

        if !video_urls.is_empty() {
            let client = reqwest::Client::builder()
                .user_agent("ytDownloader/1.0")
                .timeout(std::time::Duration::from_secs(6))
                .build()
                .ok();
            let mut leftover = Vec::new();
            let mut unresolved: std::collections::HashSet<String> =
                video_urls.iter().cloned().collect();
            if let Some(client) = client {
                let mut set = tokio::task::JoinSet::new();
                for url in video_urls.clone() {
                    let client = client.clone();
                    set.spawn(async move { (url.clone(), oembed_video(&client, &url).await) });
                }
                while let Some(joined) = set.join_next().await {
                    match joined {
                        Ok((url, Some(item))) => {
                            unresolved.remove(&url);
                            if seen.insert(item.id.clone()) {
                                videos.push(item);
                            }
                        }
                        Ok((url, None)) => {
                            unresolved.remove(&url);
                            leftover.push(url);
                        }
                        Err(_) => {}
                    }
                }
            }
            leftover.extend(unresolved);

            if !leftover.is_empty() {
                match Self::analyze_videos_batch(&runner, &settings, &leftover).await {
                    Ok(items) => {
                        for item in items {
                            if seen.insert(item.id.clone()) {
                                videos.push(item);
                            }
                        }
                    }
                    Err(err) => warnings.push(err.user_message()),
                }
                for url in leftover {
                    if let Some(id) = extract_video_id_str(&url) {
                        if seen.insert(id.clone()) {
                            videos.push(stub_video(&id, generated_indexes.get(&id).copied()));
                        }
                    }
                }
            }
        }

        if !generated_indexes.is_empty() {
            for video in videos.iter_mut() {
                if let Some(index) = generated_indexes.get(&video.id) {
                    if video.playlist_id.is_none() {
                        video.playlist_id = Some("watch_videos".into());
                        video.playlist_title = Some("Playlist".into());
                        video.playlist_index = Some(*index);
                    }
                }
            }
            for (id, index) in &generated_indexes {
                if seen.insert(id.clone()) {
                    videos.push(stub_video(id, Some(*index)));
                }
            }
            videos.sort_by_key(|video| video.playlist_index.unwrap_or(i64::MAX));
            playlists.push(PlaylistSummary {
                id: "watch_videos".into(),
                title: "Playlist".into(),
                video_count: generated_indexes.len(),
            });
        }

        for (index, url) in playlist_urls.into_iter().enumerate() {
            let _ = app.emit(
                "analyze://progress",
                AnalyzeProgressEvent {
                    current: video_urls.len() + index + 1,
                    total: total.max(1),
                    message: "Analyzing videos...".into(),
                },
            );
            match Self::analyze_one(&runner, &settings, &url).await {
                Ok((items, playlist)) => {
                    if let Some(playlist) = playlist {
                        playlists.push(playlist);
                    }
                    for item in items {
                        if seen.insert(seen_key(&item.id, item.playlist_id.as_deref())) {
                            videos.push(item);
                        }
                    }
                }
                Err(err) => warnings.push(err.user_message()),
            }
        }

        for url in other_urls {
            match Self::analyze_other(&runner, &settings, &url).await {
                Ok(item) => {
                    if seen.insert(item.id.clone()) {
                        videos.push(item);
                    }
                }
                Err(err) => {
                    let site = crate::sites::detect_site(&url)
                        .map(|site| site.label())
                        .unwrap_or("Link");
                    warnings.push(format!("{site}: {}", err.user_message()));
                }
            }
        }

        for query in queries {
            let term = query.trim();
            if term.is_empty() {
                continue;
            }
            match Self::analyze_search(&runner, &settings, term).await {
                Ok(items) => {
                    for item in items {
                        if seen.insert(item.id.clone()) {
                            videos.push(item);
                        }
                    }
                }
                Err(err) => warnings.push(err.user_message()),
            }
        }

        Ok(AnalyzeResult {
            videos,
            playlists,
            invalid_urls,
            warnings,
        })
    }

    pub async fn probe_audio_languages(
        app: &AppHandle,
        urls: Vec<String>,
    ) -> Result<Vec<AudioProbeResult>, AppError> {
        let settings = settings::load_settings(app);
        let runner = YtDlpRunner::new(resolve_ytdlp(app)?, resolve_ffmpeg(app)?);
        let mut targets = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for url in urls {
            if !is_allowed_youtube_url(&url) {
                continue;
            }
            let url = canonical_youtube_url(&url);
            if is_playlist_url(&url) {
                continue;
            }
            if seen.insert(url.clone()) {
                targets.push(url);
            }
            if targets.len() >= 30 {
                break;
            }
        }
        let mut results = Vec::new();
        for chunk in targets.chunks(4) {
            match Self::analyze_videos_batch(&runner, &settings, chunk).await {
                Ok(items) => {
                    for item in items {
                        results.push(AudioProbeResult {
                            id: item.id,
                            audio_languages: item.audio_languages,
                        });
                    }
                }
                Err(_) => continue,
            }
        }
        Ok(results)
    }

    async fn analyze_one(
        runner: &YtDlpRunner,
        settings: &crate::models::AppSettings,
        url: &str,
    ) -> Result<(Vec<VideoItem>, Option<PlaylistSummary>), AppError> {
        let playlist = is_playlist_url(url);
        let mut extra = vec![
            "--skip-download".into(),
            "--no-write-info-json".into(),
            "--ignore-no-formats-error".into(),
        ];
        if playlist {
            extra.extend([
                "--dump-json".into(),
                "--flat-playlist".into(),
                "--lazy-playlist".into(),
                "--yes-playlist".into(),
                "--ignore-errors".into(),
                "--extractor-args".into(),
                "youtubetab:skip=authcheck".into(),
            ]);
        } else {
            extra.extend(["--dump-single-json".into(), "--no-playlist".into()]);
        }

        let timeout = if playlist { 300 } else { 90 };
        let (stdout, stderr, code) = runner
            .run_analyze_kind(&extra, &[url.to_string()], settings, timeout, playlist)
            .await?;
        if code != 0 && stdout.find('{').is_none() {
            return Err(AppError::Message(map_ytdlp_error(&stderr, false)));
        }
        if playlist {
            let mut objects = extract_json_lines(&stdout);
            if objects.is_empty() {
                if let Ok(json) = extract_json(&stdout) {
                    objects.push(json);
                }
            }
            if objects.is_empty() {
                return Err(AppError::Message(map_ytdlp_error(&stderr, false)));
            }
            return Ok(collect_playlist_objects(&objects, url));
        }
        let json = extract_json(&stdout)?;
        Ok(normalize_json(&json, url))
    }

    /// A single public video on a non-YouTube site (Vimeo, TikTok, X,
    /// Instagram, Facebook). Never expands playlists or profiles.
    async fn analyze_other(
        runner: &YtDlpRunner,
        settings: &crate::models::AppSettings,
        url: &str,
    ) -> Result<VideoItem, AppError> {
        let extra = vec![
            "--skip-download".into(),
            "--no-write-info-json".into(),
            "--ignore-no-formats-error".into(),
            "--dump-single-json".into(),
            "--no-playlist".into(),
        ];
        let (stdout, stderr, code) = runner
            .run_analyze_kind(&extra, &[url.to_string()], settings, 90, false)
            .await?;
        if code != 0 && stdout.find('{').is_none() {
            return Err(AppError::Message(map_ytdlp_error(&stderr, false)));
        }
        let json = extract_json(&stdout)?;
        Ok(other_site_video(&json, url))
    }

    async fn analyze_videos_batch(
        runner: &YtDlpRunner,
        settings: &crate::models::AppSettings,
        urls: &[String],
    ) -> Result<Vec<VideoItem>, AppError> {
        let extra = vec![
            "--skip-download".into(),
            "--dump-json".into(),
            "--no-write-info-json".into(),
            "--ignore-no-formats-error".into(),
            "--ignore-errors".into(),
            "--no-playlist".into(),
        ];
        let timeout = 40 + (8 * urls.len() as u64);
        let (stdout, stderr, code) = runner
            .run_analyze(&extra, urls, settings, timeout)
            .await?;
        let objects = extract_json_lines(&stdout);
        if objects.is_empty() {
            return Err(AppError::Message(map_ytdlp_error(&stderr, false)));
        }
        let mut videos = Vec::new();
        for (index, json) in objects.into_iter().enumerate() {
            let fallback = urls.get(index).map(String::as_str).unwrap_or("");
            let (items, _) = normalize_json(&json, fallback);
            videos.extend(items);
        }
        if videos.is_empty() && code != 0 {
            return Err(AppError::Message(map_ytdlp_error(&stderr, false)));
        }
        Ok(videos)
    }

    async fn analyze_search(
        runner: &YtDlpRunner,
        settings: &crate::models::AppSettings,
        query: &str,
    ) -> Result<Vec<VideoItem>, AppError> {
        let extra = vec![
            "--dump-json".into(),
            "--flat-playlist".into(),
            "--ignore-errors".into(),
            "--playlist-end".into(),
            "10".into(),
        ];
        let target = yt_search_url(query);
        let (stdout, stderr, code) = runner
            .run_analyze(&extra, &[target], settings, 45)
            .await?;
        let objects = extract_json_lines(&stdout);
        if objects.is_empty() {
            return Err(AppError::Message(map_ytdlp_error(&stderr, false)));
        }
        let mut videos = Vec::new();
        for json in objects {
            let (items, _) = normalize_json(&json, "");
            videos.extend(items.into_iter().filter(|item| item.available));
        }
        if videos.is_empty() && code != 0 {
            return Err(AppError::Message(map_ytdlp_error(&stderr, false)));
        }
        Ok(videos)
    }
}

fn stub_video(id: &str, playlist_index: Option<i64>) -> VideoItem {
    let watch = format!("https://www.youtube.com/watch?v={id}");
    VideoItem {
        id: id.to_string(),
        url: watch.clone(),
        title: format!("YouTube video {id}"),
        thumbnail: Some(format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg")),
        duration: None,
        uploader: None,
        webpage_url: watch,
        playlist_id: playlist_index.map(|_| "watch_videos".into()),
        playlist_title: playlist_index.map(|_| "Playlist".into()),
        playlist_index,
        available_qualities: vec![],
        available: true,
        unavailable_reason: None,
        selected: true,
        audio_languages: vec![],
        selected_audio: None,
    }
}

fn collect_playlist_objects(objects: &[Value], fallback_url: &str) -> (Vec<VideoItem>, Option<PlaylistSummary>) {
    let mut videos = Vec::new();
    let mut summary = None;
    for json in objects {
        let kind = json
            .get("_type")
            .and_then(Value::as_str)
            .unwrap_or("video");
        if kind == "playlist" {
            let (items, playlist) = normalize_json(json, fallback_url);
            videos.extend(items);
            if summary.is_none() {
                summary = playlist;
            }
        } else {
            videos.push(video_from_json(json, None, None, None, fallback_url));
        }
    }
    if summary.is_none() {
        if let Some(first) = videos.iter().find(|video| video.playlist_id.is_some()) {
            summary = Some(PlaylistSummary {
                id: first.playlist_id.clone().unwrap_or_default(),
                title: first
                    .playlist_title
                    .clone()
                    .unwrap_or_else(|| "Playlist".into()),
                video_count: videos.len(),
            });
        }
    }
    if let Some(playlist) = summary.as_mut() {
        playlist.video_count = videos.len();
    }
    (videos, summary)
}

async fn oembed_video(client: &reqwest::Client, url: &str) -> Option<VideoItem> {
    let id = extract_video_id_str(url)?;
    let watch = format!("https://www.youtube.com/watch?v={id}");
    let endpoint = format!(
        "https://www.youtube.com/oembed?url={}&format=json",
        urlencoding_lite(&watch)
    );
    let json: Value = client.get(endpoint).send().await.ok()?.json().await.ok()?;
    let title = json.get("title")?.as_str()?.to_string();
    if title.is_empty() {
        return None;
    }
    Some(VideoItem {
        id: id.clone(),
        url: watch.clone(),
        title,
        thumbnail: json
            .get("thumbnail_url")
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .or_else(|| Some(format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg"))),
        duration: None,
        uploader: json
            .get("author_name")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        webpage_url: watch,
        playlist_id: None,
        playlist_title: None,
        playlist_index: None,
        available_qualities: vec![],
        available: true,
        unavailable_reason: None,
        selected: true,
        audio_languages: vec![],
        selected_audio: None,
    })
}

fn urlencoding_lite(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn normalize_json(json: &Value, fallback_url: &str) -> (Vec<VideoItem>, Option<PlaylistSummary>) {
    let kind = json
        .get("_type")
        .and_then(Value::as_str)
        .unwrap_or("video");
    if kind == "playlist" {
        let playlist_id = json
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let playlist_title = playlist_display_title(json);
        let entries = json.get("entries").and_then(Value::as_array);
        let mut videos = Vec::new();
        if let Some(entries) = entries {
            for (index, entry) in entries.iter().enumerate() {
                if entry.is_null() {
                    videos.push(unavailable_item(
                        index,
                        &playlist_id,
                        &playlist_title,
                        fallback_url,
                    ));
                    continue;
                }
                videos.push(video_from_json(
                    entry,
                    Some(&playlist_id),
                    Some(&playlist_title),
                    Some((index + 1) as i64),
                    fallback_url,
                ));
            }
        }
        let summary = PlaylistSummary {
            id: playlist_id,
            title: playlist_title,
            video_count: videos.len(),
        };
        (videos, Some(summary))
    } else {
        (
            vec![video_from_json(json, None, None, None, fallback_url)],
            None,
        )
    }
}

pub const BLOCKED_SITE_MESSAGE: &str =
    "Paid courses and DRM-protected platforms (Hotmart, Udemy, Kiwify and similar) are not supported.";

/// Build a queue item for a non-YouTube link. The pasted link is kept as the
/// download URL so yt-dlp always gets exactly what the user shared.
fn other_site_video(json: &Value, original_url: &str) -> VideoItem {
    let entry = if json.get("_type").and_then(Value::as_str) == Some("playlist") {
        json.get("entries")
            .and_then(Value::as_array)
            .and_then(|entries| entries.iter().find(|entry| !entry.is_null()))
            .unwrap_or(json)
    } else {
        json
    };
    let pick = |key: &str| -> Option<String> {
        entry
            .get(key)
            .or_else(|| json.get(key))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToString::to_string)
    };
    let site = crate::sites::detect_site(original_url);
    let id = pick("id").unwrap_or_else(|| crate::sites::fallback_id(original_url));
    let id = match site {
        Some(site) if !id.starts_with("link-") => format!("{}-{id}", site.label().to_lowercase()),
        _ => id,
    };
    let title = pick("title")
        .or_else(|| pick("description").map(|d| d.chars().take(80).collect()))
        .unwrap_or_else(|| "Untitled".into());
    let webpage = pick("webpage_url")
        .filter(|value| value.starts_with("https://") || value.starts_with("http://"))
        .filter(|value| crate::sites::is_supported_url(value))
        .unwrap_or_else(|| original_url.to_string());
    let thumbnail = pick("thumbnail").filter(|value| value.starts_with("https://"));
    VideoItem {
        id,
        url: original_url.to_string(),
        title,
        thumbnail,
        duration: entry
            .get("duration")
            .or_else(|| json.get("duration"))
            .and_then(Value::as_f64),
        uploader: pick("uploader").or_else(|| pick("channel")).or_else(|| pick("uploader_id")),
        webpage_url: webpage,
        playlist_id: None,
        playlist_title: None,
        playlist_index: None,
        available_qualities: collect_heights(entry),
        available: true,
        unavailable_reason: None,
        selected: true,
        audio_languages: vec![],
        selected_audio: None,
    }
}

fn unavailable_item(
    index: usize,
    playlist_id: &str,
    playlist_title: &str,
    fallback_url: &str,
) -> VideoItem {
    VideoItem {
        id: format!("unavailable-{index}"),
        url: fallback_url.to_string(),
        title: "Video unavailable".into(),
        thumbnail: None,
        duration: None,
        uploader: None,
        webpage_url: fallback_url.to_string(),
        playlist_id: Some(playlist_id.into()),
        playlist_title: Some(playlist_title.into()),
        playlist_index: Some((index + 1) as i64),
        available_qualities: vec![],
        available: false,
        unavailable_reason: Some("Video unavailable".into()),
        selected: false,
        audio_languages: vec![],
        selected_audio: None,
    }
}

fn video_from_json(
    json: &Value,
    playlist_id: Option<&str>,
    playlist_title: Option<&str>,
    playlist_index: Option<i64>,
    fallback_url: &str,
) -> VideoItem {
    let id = json
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let title = json
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("Untitled")
        .to_string();
    let unavailable = title == "[Private video]"
        || title == "[Deleted video]"
        || json.get("availability").and_then(Value::as_str) == Some("unavailable")
        || id.is_empty();
    let webpage = json
        .get("webpage_url")
        .or_else(|| json.get("url"))
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .unwrap_or_else(|| {
            if id.is_empty() {
                fallback_url.to_string()
            } else {
                format!("https://www.youtube.com/watch?v={id}")
            }
        });
    let webpage = if webpage.starts_with("http://") || webpage.starts_with("https://") {
        if webpage.contains("youtube.com") || webpage.contains("youtu.be") {
            webpage
        } else if !id.is_empty() {
            format!("https://www.youtube.com/watch?v={id}")
        } else {
            webpage
        }
    } else if !id.is_empty() {
        format!("https://www.youtube.com/watch?v={id}")
    } else {
        fallback_url.to_string()
    };
    let thumbnail = json
        .get("thumbnail")
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .or_else(|| {
            if id.is_empty() {
                None
            } else {
                Some(format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg"))
            }
        });
    let playlist_id = playlist_id
        .map(ToString::to_string)
        .or_else(|| {
            json.get("playlist_id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToString::to_string)
        });
    let playlist_title = playlist_title
        .map(ToString::to_string)
        .or_else(|| {
            json.get("playlist_title")
                .or_else(|| json.get("playlist"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| crate::downloader::output::usable_playlist_title(Some(value)).is_some())
                .map(ToString::to_string)
        });
    let playlist_index = playlist_index.or_else(|| {
        json.get("playlist_index")
            .and_then(Value::as_i64)
            .filter(|value| *value > 0)
            .or_else(|| {
                json.get("playlist_index")
                    .and_then(Value::as_f64)
                    .map(|value| value as i64)
                    .filter(|value| *value > 0)
            })
    });
    VideoItem {
        id: if id.is_empty() {
            uuid::Uuid::new_v4().to_string()
        } else {
            id
        },
        url: webpage.clone(),
        title,
        thumbnail,
        duration: json.get("duration").and_then(Value::as_f64),
        uploader: json
            .get("uploader")
            .or_else(|| json.get("channel"))
            .and_then(Value::as_str)
            .map(ToString::to_string),
        webpage_url: webpage,
        playlist_id,
        playlist_title,
        playlist_index,
        available_qualities: collect_heights(json),
        available: !unavailable,
        unavailable_reason: unavailable.then(|| "Video unavailable".into()),
        selected: !unavailable,
        audio_languages: collect_audio_languages(json),
        selected_audio: None,
    }
}

fn seen_key(video_id: &str, playlist_id: Option<&str>) -> String {
    match playlist_id {
        Some(playlist) if !playlist.is_empty() => format!("{playlist}::{video_id}"),
        _ => video_id.to_string(),
    }
}

fn playlist_display_title(json: &Value) -> String {
    for key in ["title", "playlist_title", "playlist"] {
        if let Some(value) = json.get(key).and_then(Value::as_str) {
            if crate::downloader::output::usable_playlist_title(Some(value)).is_some() {
                return value.trim().to_string();
            }
        }
    }
    "Playlist".into()
}

fn collect_heights(json: &Value) -> Vec<u32> {
    let Some(formats) = json.get("formats").and_then(Value::as_array) else {
        if let Some(height) = json.get("height").and_then(Value::as_u64) {
            return vec![height as u32];
        }
        return Vec::new();
    };
    let mut heights: Vec<u32> = formats
        .iter()
        .filter_map(|format| format.get("height").and_then(Value::as_u64).map(|h| h as u32))
        .filter(|h| *h > 0)
        .collect();
    heights.sort_unstable();
    heights.dedup();
    heights
}

fn collect_audio_languages(json: &Value) -> Vec<AudioTrack> {
    let Some(formats) = json.get("formats").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut tracks = std::collections::BTreeMap::new();
    for format in formats {
        let acodec = format
            .get("acodec")
            .and_then(Value::as_str)
            .unwrap_or("none");
        if acodec.is_empty() || acodec == "none" {
            continue;
        }
        let Some(code) = format
            .get("language")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|code| !code.is_empty())
        else {
            continue;
        };
        let name = format
            .get("format_note")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|note| !note.is_empty() && !note.eq_ignore_ascii_case(code))
            .map(ToString::to_string)
            .unwrap_or_else(|| language_label(code));
        tracks.entry(code.to_ascii_lowercase()).or_insert(AudioTrack {
            code: code.to_string(),
            name,
        });
    }
    tracks.into_values().collect()
}

fn language_label(code: &str) -> String {
    let base = code
        .split(['-', '_'])
        .next()
        .unwrap_or(code)
        .to_ascii_lowercase();
    match base.as_str() {
        "en" => "English".into(),
        "pt" => "Portuguese".into(),
        "es" => "Spanish".into(),
        "fr" => "French".into(),
        "de" => "German".into(),
        "it" => "Italian".into(),
        "ja" => "Japanese".into(),
        "ko" => "Korean".into(),
        "zh" => "Chinese".into(),
        "ru" => "Russian".into(),
        "ar" => "Arabic".into(),
        "hi" => "Hindi".into(),
        "nl" => "Dutch".into(),
        "pl" => "Polish".into(),
        "tr" => "Turkish".into(),
        _ => code.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn other_site_keeps_original_link_and_prefixes_id() {
        let json = serde_json::json!({
            "id": "76979871",
            "title": "Short film",
            "webpage_url": "https://vimeo.com/76979871",
            "thumbnail": "https://i.vimeocdn.com/x.jpg",
            "uploader": "Studio",
            "duration": 62.0,
            "formats": [{"height": 720}, {"height": 1080}]
        });
        let item = other_site_video(&json, "https://vimeo.com/76979871?share=copy");
        assert_eq!(item.id, "vimeo-76979871");
        assert_eq!(item.url, "https://vimeo.com/76979871?share=copy");
        assert_eq!(item.webpage_url, "https://vimeo.com/76979871");
        assert_eq!(item.title, "Short film");
        assert!(item.available);
        assert!(item.playlist_id.is_none());
    }

    #[test]
    fn playlist_keeps_unavailable_entries_and_counts() {
        let data = json!({
            "_type": "playlist",
            "id": "PLtest",
            "title": "Python Programming Course",
            "entries": [
                {"id": "aaa11111111", "title": "Intro", "duration": 12, "uploader": "Ch"},
                null,
                {"id": "bbb22222222", "title": "[Private video]"}
            ]
        });
        let (videos, playlist) = normalize_json(&data, "https://www.youtube.com/playlist?list=PLtest");
        assert_eq!(videos.len(), 3);
        assert!(videos[0].available);
        assert!(!videos[1].available);
        assert!(!videos[2].available);
        assert_eq!(playlist.unwrap().video_count, 3);
    }

    #[test]
    fn playlist_uses_real_title_instead_of_na() {
        let data = json!({
            "_type": "playlist",
            "id": "PLtest",
            "title": "NA",
            "playlist_title": "Ketha Son 2",
            "entries": [{"id": "aaa11111111", "title": "Track 1"}]
        });
        let (videos, playlist) = normalize_json(&data, "https://www.youtube.com/playlist?list=PLtest");
        assert_eq!(playlist.unwrap().title, "Ketha Son 2");
        assert_eq!(videos[0].playlist_title.as_deref(), Some("Ketha Son 2"));
    }

    #[test]
    fn dump_json_lines_keep_every_playlist_entry() {
        let objects = vec![
            json!({
                "_type": "url",
                "id": "aaa11111111",
                "title": "One",
                "url": "aaa11111111",
                "playlist_id": "PLtest",
                "playlist_title": "Course",
                "playlist_index": 1
            }),
            json!({
                "_type": "url",
                "id": "bbb22222222",
                "title": "Two",
                "url": "https://www.youtube.com/watch?v=bbb22222222",
                "playlist_id": "PLtest",
                "playlist_title": "Course",
                "playlist_index": 2
            }),
        ];
        let (videos, playlist) = collect_playlist_objects(
            &objects,
            "https://www.youtube.com/playlist?list=PLtest",
        );
        assert_eq!(videos.len(), 2);
        assert_eq!(videos[0].url, "https://www.youtube.com/watch?v=aaa11111111");
        assert_eq!(videos[1].playlist_index, Some(2));
        assert_eq!(playlist.unwrap().video_count, 2);
    }

    #[test]
    fn playlist_seen_key_keeps_the_same_video_in_two_playlists() {
        assert_eq!(seen_key("vid", None), "vid");
        assert_ne!(seen_key("vid", Some("PLa")), seen_key("vid", Some("PLb")));
    }

    #[test]
    fn stub_video_keeps_watch_videos_order() {
        let item = stub_video("aaa11111111", Some(3));
        assert_eq!(item.playlist_index, Some(3));
        assert!(item.available);
        assert!(item.url.contains("aaa11111111"));
    }

    #[test]
    fn single_video_reads_heights() {
        let data = json!({
            "id": "vid1",
            "title": "Demo",
            "webpage_url": "https://www.youtube.com/watch?v=vid1",
            "formats": [{"height": 720}, {"height": 1080}, {"height": 1080}]
        });
        let (videos, playlist) = normalize_json(&data, "https://www.youtube.com/watch?v=vid1");
        assert!(playlist.is_none());
        assert_eq!(videos[0].available_qualities, vec![720, 1080]);
    }

    #[test]
    fn collects_distinct_audio_languages() {
        let data = json!({
            "id": "vid1",
            "title": "Demo",
            "webpage_url": "https://www.youtube.com/watch?v=vid1",
            "formats": [
                {"acodec": "opus", "language": "en", "format_note": "English original"},
                {"acodec": "opus", "language": "pt", "format_note": "Portuguese"},
                {"acodec": "none", "language": "en", "height": 1080},
                {"acodec": "opus", "language": "en"}
            ]
        });
        let (videos, _) = normalize_json(&data, "https://www.youtube.com/watch?v=vid1");
        assert_eq!(videos[0].audio_languages.len(), 2);
        assert!(videos[0].audio_languages.iter().any(|t| t.code == "en"));
        assert!(videos[0].audio_languages.iter().any(|t| t.code == "pt"));
    }
}
