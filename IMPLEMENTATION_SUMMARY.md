# Implementation summary (v1.1.0, branch `cursor/pro-ux-upgrade-6a91`)

| Area | Where |
|---|---|
| Site allowlist / blocklist (Rust) | `src-tauri/src/sites.rs` (used by clipboard, analysis and a second check before download) |
| Site detection / badge (UI) | `src/lib/sites.ts`, `src/components/common/SiteBadge.tsx` |
| Non-YouTube analysis | `downloader/metadata.rs` → `analyze_other`, `other_site_video` |
| Clear errors (private, login, DRM, unsupported) | `errors/mod.rs` |
| Audio MP3/M4A, subtitles, thumbnail, chapters, SponsorBlock | `downloader/format.rs`, `downloader/download.rs::extra_download_args`, `components/common/DownloadOptions.tsx` |
| Rights notice (first use, Settings, About) | `components/common/RightsNotice.tsx`, `settings.rights_notice_accepted` |
| Global shortcuts | `src-tauri/src/hotkeys.rs` (re-applied on save), `components/settings/ShortcutInput.tsx` |
| FFmpeg tools with progress and cancel | `media/tools.rs` (args, paths, `-progress` parsing), `tools_manager.rs` (jobs, `tools://job` events), `components/tools/*` |
| Updater | `commands::app_check_update` / `app_install_update`, `tauri.conf.json` (`plugins.updater`, `createUpdaterArtifacts`) |
| Download stats | `commands::get_download_stats` (completed history files still on disk) |
| Sidebar pages | `components/layout/Sidebar.tsx`, `Modal asPage` for Settings/About |

Tests: `npm test` (vitest) and `cargo test` (yt-dlp args, sites, tool args/paths/progress, errors).

Not done or limits:
- The updater needs Daniel's signing key and pubkey before it can install anything. Until then, About shows "not set up yet".
- SponsorBlock is YouTube only.
- Instagram/Facebook often need a login even for "public" posts. The app then shows the login-required message.
- Shortcuts are global system hotkeys. If another app already uses the combination, Settings shows the error.
