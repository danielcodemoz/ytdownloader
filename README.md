# ytDownloader

Lightweight Windows desktop downloader built with Tauri v2, React and Rust, with bundled yt-dlp and FFmpeg. Developed by [danielpro.dev](https://danielpro.dev).

Website and installers: https://youtubedownloader.danielpro.dev

## Features (v1.3.2)

### Downloads
- **One paste box:** paste a link (Ctrl+V), press Enter, pick videos, download. Shift+Enter adds more links.
- **Sites:** YouTube (videos, Shorts, playlists, search), plus **public** posts on Vimeo, TikTok, X/Twitter, Instagram (posts/reels) and Facebook. The site is detected automatically and shown as a small badge.
- **Video** (MP4, up to 4K) or **audio only** (MP3 or M4A/AAC).
- Queue with pause, resume, retry, reorder, two parallel downloads and history.
- Playlist and channel watch, and scheduled downloads. Paste one or more links, pick a date and time, and optionally a folder. The app stays in the system tray, can start with Windows, and keeps the schedule on disk so a restart does not drop it. A channel or playlist check runs after launch and every 20 minutes; new videos go to the chosen folder and videos already downloaded are skipped.
- Playlist videos and single videos can download together. Each playlist is saved in its own folder. Singles stay in the download folder (or the folder chosen for that schedule).
- Right-click a downloaded or failed video to copy or open the original link.
- In-app updates from GitHub Releases, with the website manifest as a fallback.
- **Browser deep link:** `ytdownloader://add?url=<percent-encoded page URL>` (used by the MediaPulse extension). The link is checked against the supported-site list, the window comes to the front, and the address is placed in the paste box. A download does not start until you press Analyze and confirm. A second launch sends the link to the app that is already open.

### Options (collapsed on Home, also in Settings, all saved)
- Subtitles: off, auto, one language (optionally with auto-generated), or all, either embedded or saved as separate files.
- Embedded thumbnail, chapters and metadata.
- SponsorBlock (YouTube only): remove or mark sponsor, intro, outro, self-promotion and interaction segments.

### Blocked on purpose
- Paid-course platforms (Hotmart, Udemy, Kiwify, Coursera, Skillshare, Domestika, Teachable, Thinkific, Kajabi) and DRM streaming services (Netflix, Disney+, Prime Video, Max, Hulu, Spotify).
- Private posts and posts that need a login show a clear error. Browser cookies (Settings → Authentication) are optional and **off by default**. Use them only for your own account.
- The first time you use a site other than YouTube, a rights notice appears. The same text is in Settings and About.

### Global shortcuts (off by default)
- **Ctrl+Shift+D** downloads the copied link as video, and **Ctrl+Shift+M** downloads it as audio only. Both shortcuts can be changed in Settings.
- A notification confirms each queued download.

### FFmpeg tools (local files)
- The tools are trim/cut, compress (quality or target size), convert video, video to GIF, extract audio, convert audio, change resolution, remove audio, and media info.
- Live progress, cancel (a partial output file is deleted), choice of output file (default: next to the original), and open file/folder.
- Arguments are built safely: no shell, absolute paths only, an allowlist of output extensions, and the input is never overwritten.

### App updates
- On startup, and from About → **Check for updates**, the app asks GitHub Releases first (`https://github.com/danielcodemoz/ytdownloader/releases/latest/download/latest-v2.json`) and then `https://youtubedownloader.danielpro.dev/updates/latest-v2.json`.
- **Install update** downloads the signed installer and restarts the app. A failed check never blocks the app.

## Development

Requirements: Node.js 20+, Rust stable, WebView2 (Windows 10/11), and the yt-dlp and FFmpeg binaries.

```bash
npm install
```

Binaries: copy `.env.example` to `.env` and set `YT_DLP_PATH`, `FFMPEG_PATH` and `FFPROBE_PATH`, **or** run `scripts/fetch-binaries.ps1` to download them into `src-tauri/resources/binaries/`.

```bash
npm run tauri dev       # run
npm test                # frontend tests (vitest)
npm run build           # TypeScript check + Vite build
cd src-tauri && cargo test && cargo check
```

### Deep link (`ytdownloader://`)

The scheme is declared in `src-tauri/tauri.conf.json` (`plugins.deep-link.desktop.schemes`). The NSIS installer registers it for the current user. The same setting is what the WiX/MSI bundler reads if that target is enabled later. Debug builds also register the scheme at startup so you can test without installing.

The page URL must be percent-encoded. Only `http` and `https` links on the supported-site list are accepted (the same hosts as `src-tauri/src/sites.rs`). Other schemes, lookalike hosts, paid-course sites, over-long URLs and links with a username or password are refused with a message. The app does not run the URL as a command.

On Windows, with the app running from `npm run tauri dev` or from an installed build:

```powershell
start ytdownloader://add?url=https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3DdQw4w9WgXcQ
```

The Home box shows `https://www.youtube.com/watch?v=dQw4w9WgXcQ` and nothing downloads. Run the command again while the window is open: the same window is focused and the link is not duplicated. This is refused:

```powershell
start ytdownloader://add?url=https%3A%2F%2Fexample.com%2Fvideo
```

## Release (Windows) with auto-update

Version 1.3.2 starts a new signing identity. Users of 1.3.1 or earlier must install once from the website or DanielPro App Center. Never serve v2 signatures via the legacy latest.json path.

1. Run Release on the reviewed commit. It tests the app and uploads a Windows setup artifact for detached signing. The runner has no private signing material.
2. Verify SHA-256 against the build log and sign that exact EXE locally with Tauri signer. Verify the signature against the public key in src-tauri/tauri.conf.json before publishing.
3. Stage the EXE on a prerelease tagged v<version>. Attach the matching .exe.sig and latest-v2.json with version, notes, pub_date and platforms.windows-x86_64 containing signature and the immutable HTTPS release asset URL.
4. Publish the same EXE and signed manifest under /updates/latest-v2.json on the website using the website package URL. Check the downloaded bytes and signature, then promote the GitHub release to latest. Keep a copy of the last compatible legacy latest.json on each release.
5. Check both endpoints and update the App Center catalogue with the verified hash and byte count. Never replace a released binary in place.

## Legal

Only download content you made or are authorized to save and use. Respect copyright and each site's terms. ytDownloader is a front end for yt-dlp, not a circumvention tool: it does not bypass DRM, paywalls or private-account restrictions.

Third-party notices: see `THIRD_PARTY_NOTICES.md`.
