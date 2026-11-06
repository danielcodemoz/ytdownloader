use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Local;
use tauri::{AppHandle, Emitter};

use crate::binaries::{resolve_ffmpeg, resolve_ffprobe, resolve_ytdlp, to_forward_slashes};
use crate::downloader::format::build_format_selector_with_audio;
use crate::downloader::output::{
    build_output_path, find_downloaded_file, is_final_media_path, is_intermediate_media_path,
    parse_requested_height, quality_below_requested, quality_fallback_warning,
    quality_mismatch_tag, rename_quality_tag,
};
use crate::media::ffmpeg::probe_video;
use crate::downloader::progress::{parse_line, ProgressKind, ProgressMapper};
use crate::downloader::runner::{debug_args_preview, YtDlpRunner};
use crate::errors::{map_ytdlp_error, truncate_log, AppError};
use crate::logging;
use crate::models::{
    AppSettings, DownloadProgressEvent, DownloadStatus, DownloadStatusEvent, DownloadTask,
};
use crate::settings;

pub struct DownloadService;

impl DownloadService {
    pub async fn download_task(
        app: &AppHandle,
        task: &DownloadTask,
        cancel: Arc<AtomicBool>,
        on_pid: impl FnOnce(u32),
    ) -> DownloadTask {
        let _ = on_pid;
        let settings = settings::load_settings(app);
        let mut attempt: u32 = 0;
        let mut last_failed: Option<DownloadTask> = None;
        loop {
            if cancel.load(Ordering::Relaxed) {
                let mut cancelled = task.clone();
                cancelled.status = DownloadStatus::Cancelled;
                cancelled.error = Some("Download was cancelled".into());
                cancelled.completed_at = Some(Local::now().to_rfc3339());
                emit_status(app, &cancelled);
                return cancelled;
            }
            if attempt >= 4 {
                if let Some(failed) = last_failed {
                    emit_status(app, &failed);
                    return failed;
                }
                let mut failed = task.clone();
                failed.status = DownloadStatus::Failed;
                failed.error = Some("The download could not be completed.".into());
                failed.completed_at = Some(Local::now().to_rfc3339());
                emit_status(app, &failed);
                return failed;
            }
            if attempt > 0 {
                let delay = retry_delay_secs(attempt);
                let mut waiting = last_failed.clone().unwrap_or_else(|| task.clone());
                waiting.status = DownloadStatus::Preparing;
                waiting.progress = 0.0;
                emit_status(app, &waiting);
                for _ in 0..delay {
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
                if cancel.load(Ordering::Relaxed) {
                    continue;
                }
            }
            attempt = attempt.saturating_add(1);
            match Self::run(app, task, &settings, &task.quality, cancel.clone()).await {
                Ok(updated) => {
                    if matches!(
                        updated.status,
                        DownloadStatus::Completed
                            | DownloadStatus::Skipped
                            | DownloadStatus::Cancelled
                    ) {
                        return updated;
                    }
                    if updated.status == DownloadStatus::Failed && !is_retryable(&updated) {
                        emit_status(app, &updated);
                        return updated;
                    }
                    last_failed = Some(updated);
                }
                Err(err) => {
                    let mut failed = task.clone();
                    failed.status = DownloadStatus::Failed;
                    failed.error = Some(err.user_message());
                    failed.completed_at = Some(Local::now().to_rfc3339());
                    if !is_retryable(&failed) {
                        emit_status(app, &failed);
                        return failed;
                    }
                    last_failed = Some(failed);
                }
            }
        }
    }

    async fn run(
        app: &AppHandle,
        task: &DownloadTask,
        settings: &AppSettings,
        quality: &str,
        cancel: Arc<AtomicBool>,
    ) -> Result<DownloadTask, AppError> {
        // Second gate after analysis: never hand yt-dlp a blocked or unknown site.
        if !crate::sites::is_supported_url(&task.url) {
            return Err(AppError::InvalidUrl(task.url.clone()));
        }
        let mut updated = task.clone();
        updated.status = DownloadStatus::Downloading;
        updated.progress = 0.0;
        updated.started_at = Some(Local::now().to_rfc3339());
        emit_status(app, &updated);

        let runner = YtDlpRunner::new(resolve_ytdlp(app)?, resolve_ffmpeg(app)?);
        let mut args = runner.common_args(settings);
        args.extend(build_format_selector_with_audio(
            &task.format,
            quality,
            task.audio_language.as_deref(),
            &settings.audio_only_format,
        )?);
        args.push("-o".into());
        args.push(build_output_path(settings, task));
        args.push("-P".into());
        args.push(format!(
            "temp:{}",
            to_forward_slashes(&settings::app_temp_dir(app)?)
        ));
        args.push("--print".into());
        args.push("after_move:FILE::%(filepath)s".into());
        args.push("--print".into());
        args.push("after_video:FILE::%(filepath)s".into());
        args.push("--no-write-info-json".into());
        args.push("--no-write-playlist-metafiles".into());
        args.push("--no-keep-fragments".into());
        if settings.skip_existing {
            args.push("--no-overwrites".into());
        }
        args.extend(extra_download_args(settings, task));
        if task.playlist_id.is_some() {
            if let Ok(archive) = settings::archive_path(app, &task.format, &task.quality) {
                args.push("--download-archive".into());
                args.push(archive.to_string_lossy().into_owned());
            }
        }
        args.push("--concurrent-fragments".into());
        args.push("8".into());
        args.push("--continue".into());
        args.push("--no-playlist".into());
        args.push(task.url.clone());

        if settings.debug_mode {
            logging::log(app, "debug", &format!("yt-dlp {}", debug_args_preview(&args)));
        }

        let mut last_emit = Instant::now() - Duration::from_millis(250);
        let mut skipped = false;
        let mut mapper = ProgressMapper::new(&task.format);
        let mut log_lines: Vec<String> = Vec::new();
        let app_clone = app.clone();
        let task_id = task.id.clone();
        let format = task.format.clone();
        let (code, stderr) = runner
            .run_streaming(args, cancel.clone(), |line| {
                if log_lines.len() >= 40 {
                    log_lines.remove(0);
                }
                log_lines.push(line.to_string());
                if settings.enable_technical_logs || settings.debug_mode {
                    logging::log(&app_clone, "debug", line);
                }
                if let Some(progress) = parse_line(line) {
                    if progress.already_downloaded {
                        skipped = true;
                    }
                    if progress.new_destination {
                        mapper.on_new_file();
                    }
                    if let Some(path) = progress.output_path {
                        if is_final_media_path(&path, &format)
                            && !is_intermediate_media_path(&path)
                        {
                            updated.output_path = Some(path);
                        }
                    }
                    let now = Instant::now();
                    let status = if progress.kind == ProgressKind::Merge {
                        DownloadStatus::Merging
                    } else {
                        DownloadStatus::Downloading
                    };
                    updated.status = status.clone();
                    if progress.kind == ProgressKind::Merge {
                        updated.progress = mapper.on_postprocess();
                    } else if let Some(percent) = progress.percent {
                        updated.progress = mapper.map_percent(percent);
                    }
                    updated.downloaded_bytes = progress.downloaded;
                    updated.total_bytes = progress.total;
                    updated.speed = progress.speed;
                    updated.eta = progress.eta;
                    if now.duration_since(last_emit) >= Duration::from_millis(180)
                        || progress.kind == ProgressKind::Merge
                        || updated.progress >= 99.0
                    {
                        last_emit = now;
                        let _ = app_clone.emit(
                            "download://progress",
                            DownloadProgressEvent {
                                task_id: task_id.clone(),
                                status,
                                progress: updated.progress,
                                downloaded_bytes: updated.downloaded_bytes,
                                total_bytes: updated.total_bytes,
                                speed: updated.speed,
                                eta: updated.eta,
                                filename: progress.filename,
                            },
                        );
                    }
                }
            })
            .await?;

        if cancel.load(Ordering::Relaxed) || code == 130 {
            updated.status = DownloadStatus::Cancelled;
            updated.error = Some("Download was cancelled".into());
            updated.completed_at = Some(Local::now().to_rfc3339());
            emit_status(app, &updated);
            return Ok(updated);
        }

        if let Some(path) = find_downloaded_file(settings, &updated) {
            updated.output_path = Some(path);
        }

        if skipped || stderr.to_lowercase().contains("already been downloaded") {
            updated.status = DownloadStatus::Skipped;
            updated.progress = 100.0;
            updated.error = None;
            updated.completed_at = Some(Local::now().to_rfc3339());
            emit_status(app, &updated);
            return Ok(updated);
        }

        if updated.output_path.as_ref().is_some_and(|path| {
            std::path::Path::new(path).is_file() && is_final_media_path(path, &task.format)
        }) {
            apply_quality_verification(app, settings, task, &mut updated).await;
            updated.status = DownloadStatus::Completed;
            updated.progress = 100.0;
            updated.completed_at = Some(Local::now().to_rfc3339());
            emit_status(app, &updated);
            if let Ok(temp) = settings::app_temp_dir(app) {
                crate::downloader::runner::temp_clean(&temp);
            }
            return Ok(updated);
        }

        if code != 0 {
            updated.status = DownloadStatus::Failed;
            updated.error = Some(map_ytdlp_error(&stderr, false));
            let mut details = stderr.clone();
            if !log_lines.is_empty() {
                details.push_str("\n--- output ---\n");
                details.push_str(&log_lines.join("\n"));
            }
            updated.technical_details = Some(truncate_log(&details, 8000));
            updated.completed_at = Some(Local::now().to_rfc3339());
            return Ok(updated);
        }

        if let Some(path) = find_downloaded_file(settings, &updated) {
            updated.output_path = Some(path);
        }
        apply_quality_verification(app, settings, task, &mut updated).await;
        updated.status = DownloadStatus::Completed;
        updated.progress = 100.0;
        updated.completed_at = Some(Local::now().to_rfc3339());
        emit_status(app, &updated);
        if let Ok(temp) = settings::app_temp_dir(app) {
            crate::downloader::runner::temp_clean(&temp);
        }
        Ok(updated)
    }
}

async fn apply_quality_verification(
    app: &AppHandle,
    settings: &AppSettings,
    task: &DownloadTask,
    updated: &mut DownloadTask,
) {
    if task.format == "mp3" {
        updated.error = None;
        return;
    }
    let Some(requested) = parse_requested_height(&task.quality) else {
        updated.error = None;
        return;
    };
    let Some(path_str) = updated.output_path.clone() else {
        updated.error = None;
        return;
    };
    let path = std::path::Path::new(&path_str);
    if !path.is_file() {
        updated.error = None;
        return;
    }
    let Ok(ffprobe) = resolve_ffprobe(app) else {
        updated.error = None;
        return;
    };
    let Some(probe) = probe_video(path, &ffprobe).await else {
        updated.error = None;
        return;
    };
    if !quality_below_requested(requested, probe.width, probe.height) {
        // Still rewrite the tag to the true delivered height when it matches
        // (keeps filenames honest if yt-dlp wrote a different ladder step above).
        updated.error = None;
        return;
    }
    let actual_tag = quality_mismatch_tag(&task.quality, delivered_height(probe.width, probe.height));
    match rename_quality_tag(path, &task.quality, &actual_tag) {
        Ok(new_path) => {
            updated.output_path = Some(new_path.to_string_lossy().into_owned());
        }
        Err(err) => {
            logging::log(app, "warn", &format!("quality rename failed: {err}"));
        }
    }
    updated.error = Some(quality_fallback_warning(
        &settings.language,
        &task.quality,
        probe.width,
        probe.height,
    ));
}

fn delivered_height(width: u32, height: u32) -> u32 {
    crate::downloader::output::delivered_quality_height(width, height)
}

fn is_retryable(task: &DownloadTask) -> bool {
    let error = task.error.as_deref().unwrap_or("").to_lowercase();
    let details = task
        .technical_details
        .as_deref()
        .unwrap_or("")
        .to_lowercase();
    let combined = format!("{error}\n{details}");
    if combined.contains("private video")
        || combined.contains("video unavailable")
        || combined.contains("age-restricted")
        || combined.contains("channel membership")
        || combined.contains("members-only")
        || combined.contains("login required")
        || combined.contains("sign in to confirm")
        || combined.contains("this video has been removed")
        || combined.contains("account associated with this video has been terminated")
        || combined.contains("ffmpeg is missing")
        || combined.contains("is missing or unavailable")
        || combined.contains("download was cancelled")
        || combined.contains("unsupported format")
    {
        return false;
    }
    true
}

fn retry_delay_secs(attempt: u32) -> u64 {
    let shift = attempt.saturating_sub(1).min(4);
    (4u64.saturating_mul(1u64 << shift)).min(60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_backoff_caps_at_one_minute() {
        assert_eq!(retry_delay_secs(1), 4);
        assert_eq!(retry_delay_secs(2), 8);
        assert_eq!(retry_delay_secs(3), 16);
        assert_eq!(retry_delay_secs(5), 60);
        assert_eq!(retry_delay_secs(20), 60);
    }

    #[test]
    fn permanent_failures_are_not_retried() {
        let mut task = DownloadTask {
            id: "t1".into(),
            video_id: "vid".into(),
            url: "https://www.youtube.com/watch?v=vid".into(),
            title: "Video".into(),
            thumbnail: None,
            duration: None,
            uploader: None,
            quality: "1080".into(),
            format: "mp4".into(),
            status: DownloadStatus::Failed,
            progress: 0.0,
            speed: None,
            eta: None,
            downloaded_bytes: 0,
            total_bytes: None,
            output_path: None,
            output_dir: None,
            error: Some("Private video".into()),
            technical_details: None,
            started_at: None,
            completed_at: None,
            audio_language: None,
            playlist_id: None,
            playlist_title: None,
            playlist_index: None,
        };
        assert!(!is_retryable(&task));
        task.error = Some("HTTP 403".into());
        assert!(is_retryable(&task));
    }
}

pub fn emit_status(app: &AppHandle, task: &DownloadTask) {
    let _ = app.emit(
        "download://status",
        DownloadStatusEvent {
            task_id: task.id.clone(),
            status: task.status.clone(),
            error: task.error.clone(),
            technical_details: task.technical_details.clone(),
            output_path: task.output_path.clone(),
            progress: task.progress,
        },
    );
}


const SPONSORBLOCK_CATEGORIES: &[&str] = &[
    "sponsor",
    "intro",
    "outro",
    "selfpromo",
    "preview",
    "filler",
    "interaction",
    "music_offtopic",
];

fn sponsorblock_list(values: &[String]) -> Option<String> {
    let picked: Vec<&str> = values
        .iter()
        .map(|value| value.trim())
        .filter(|value| SPONSORBLOCK_CATEGORIES.contains(value))
        .collect();
    (!picked.is_empty()).then(|| picked.join(","))
}

/// Thumbnail, subtitles, chapters and SponsorBlock flags for one download.
/// Pure so it can be unit-tested without yt-dlp.
pub(crate) fn extra_download_args(settings: &AppSettings, task: &DownloadTask) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    let audio = task.format == "mp3";
    let youtube = crate::sites::is_youtube(&task.url);
    if settings.embed_metadata {
        args.push("--embed-metadata".into());
    }
    if settings.embed_thumbnail {
        args.push("--embed-thumbnail".into());
        if audio {
            args.push("--convert-thumbnails".into());
            args.push("jpg".into());
        }
    }
    if settings.embed_chapters {
        args.push("--embed-chapters".into());
    }
    if !audio {
        let lang = if settings.subtitle_language.trim().is_empty() {
            "en".to_string()
        } else {
            settings.subtitle_language.trim().to_string()
        };
        match settings.subtitles.as_str() {
            "auto" => {
                args.push("--write-auto-subs".into());
                args.push("--sub-langs".into());
                args.push(lang);
            }
            "language" => {
                args.push("--write-subs".into());
                if settings.write_auto_subtitles {
                    args.push("--write-auto-subs".into());
                }
                args.push("--sub-langs".into());
                args.push(lang);
            }
            "all" => {
                args.push("--write-subs".into());
                args.push("--sub-langs".into());
                args.push("all,-live_chat".into());
            }
            _ => {}
        }
        if settings.embed_subtitles && settings.subtitles != "off" {
            args.push("--embed-subs".into());
        }
    }
    if youtube {
        if let Some(list) = sponsorblock_list(&settings.sponsorblock_remove) {
            args.push("--sponsorblock-remove".into());
            args.push(list);
        }
        if let Some(list) = sponsorblock_list(&settings.sponsorblock_mark) {
            args.push("--sponsorblock-mark".into());
            args.push(list);
        }
    }
    args
}

#[cfg(test)]
mod extra_args_tests {
    use super::extra_download_args;
    use crate::downloader::output::tests::{settings, task};

    #[test]
    fn adds_chapters_thumbnail_and_sponsorblock_for_youtube() {
        let mut s = settings(false);
        s.embed_chapters = true;
        s.embed_thumbnail = true;
        s.sponsorblock_remove = vec!["sponsor".into(), "intro".into(), "bogus".into()];
        let t = task(Some("x"), None);
        let args = extra_download_args(&s, &t);
        assert!(args.contains(&"--embed-chapters".to_string()));
        assert!(args.contains(&"--embed-thumbnail".to_string()));
        let pos = args.iter().position(|a| a == "--sponsorblock-remove").unwrap();
        assert_eq!(args[pos + 1], "sponsor,intro");
    }

    #[test]
    fn sponsorblock_is_youtube_only_and_subs_follow_settings() {
        let mut s = settings(false);
        s.sponsorblock_remove = vec!["sponsor".into()];
        s.subtitles = "language".into();
        s.subtitle_language = "pt".into();
        s.write_auto_subtitles = true;
        s.embed_subtitles = true;
        let mut t = task(Some("x"), None);
        t.url = "https://vimeo.com/1".into();
        let args = extra_download_args(&s, &t);
        assert!(!args.iter().any(|a| a.starts_with("--sponsorblock")));
        assert!(args.contains(&"--write-subs".to_string()));
        assert!(args.contains(&"--write-auto-subs".to_string()));
        assert!(args.contains(&"pt".to_string()));
        assert!(args.contains(&"--embed-subs".to_string()));
    }

    #[test]
    fn audio_only_skips_subtitles() {
        let mut s = settings(false);
        s.subtitles = "auto".into();
        let mut t = task(Some("x"), None);
        t.format = "mp3".into();
        let args = extra_download_args(&s, &t);
        assert!(!args.iter().any(|a| a.contains("subs")));
    }
}
