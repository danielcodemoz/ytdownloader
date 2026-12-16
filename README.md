# ytDownloader

Lightweight Windows desktop downloader built with Tauri v2, React and Rust, with bundled yt-dlp and FFmpeg. Developed by [danielpro.dev](https://danielpro.dev).

Website and installers: https://youtubedownloader.danielpro.dev

## Features (v1.3.0)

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
- On startup, and from About → **Check for updates**, the app asks GitHub Releases first (`https://github.com/danielcodemoz/ytdownloader/releases/latest/download/latest.json`) and then `https://youtubedownloader.danielpro.dev/updates/latest.json`.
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

The updater only installs files signed with the minisign key pair. **Never commit the private key.** `*.key` and `*.key.pub` are in `.gitignore`. The public key already in `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`) is safe to commit. Do not generate a new key in CI or in the repository.

### Secret Daniel must add

On GitHub: **Settings → Secrets and variables → Actions** for `danielcodemoz/ytdownloader`.

| Secret | What to paste |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | The entire private key file (`%USERPROFILE%\.tauri\ytdownloader.key`), including the comment lines. This must be the key that matches the pubkey already in `tauri.conf.json`. |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | The password chosen when that key was created. |

If that private key is not on disk, the committed pubkey cannot sign updates. Generate a new pair **on your PC**, then replace only the pubkey:

```powershell
npm run tauri signer generate -- -w $env:USERPROFILE\.tauri\ytdownloader.key
```

Copy the contents of `ytdownloader.key.pub` into `plugins.updater.pubkey`, commit that public key, and store the private key and password as the secrets above. Installed copies of older builds will not accept the new signature until the user installs one build by hand.

### Publish a release

The Windows NSIS build stays on your PC (bundled yt-dlp, FFmpeg, and any Authenticode certificate). The updater signature is separate from Authenticode.

1. Build with the key loaded:
   ```powershell
   $env:TAURI_SIGNING_PRIVATE_KEY = Get-Content $env:USERPROFILE\.tauri\ytdownloader.key -Raw
   $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = Read-Host "Key password"
   npm run tauri build
   ```
   `bundle.createUpdaterArtifacts` makes `tauri build` stop when the private key is missing. For an unsigned test build:
   ```powershell
   npm run tauri build -- --config '{\"bundle\":{\"createUpdaterArtifacts\":false}}'
   ```
2. From `src-tauri/target/release/bundle/nsis/`, take the installer, its `.sig` file, and `latest.json`. For v1.3.0 those names are `ytDownloader_1.3.0_x64-setup.exe` and `ytDownloader_1.3.0_x64-setup.exe.sig`.
3. Open `latest.json` and set `platforms.windows-x86_64.url` to the GitHub asset URL you are about to create, for example `https://github.com/danielcodemoz/ytdownloader/releases/download/v1.3.0/ytDownloader_1.3.0_x64-setup.exe`. `signature` must be the full text of the `.sig` file. `version` must be higher than the build users already have.
4. Create a **published** GitHub Release tagged `v1.3.0` (a draft is not served as `releases/latest`). Upload the installer, the `.sig` file, and `latest.json`. The in-app updater reads `https://github.com/danielcodemoz/ytdownloader/releases/latest/download/latest.json`.
5. Optional: also copy `latest.json` to `updates/latest.json` on the website, with `url` pointing at either the GitHub asset or `/download/ytDownloader_1.3.0_x64-setup.exe`. The app tries GitHub first and the website second.
6. Point the website download button at the new installer in `version.json` only after that file is actually uploaded.

`.github/workflows/release.yml` does the same publish when you push a `v*` tag, if the two secrets exist. It opens a **draft** release. Publish the draft for the updater to see it. The workflow is not a substitute for Authenticode signing.

If the private key is lost, installed copies can no longer auto-update. Users would have to install a new build by hand, so back the key up.

## Legal

Only download content you made or are authorized to save and use. Respect copyright and each site's terms. ytDownloader is a front end for yt-dlp, not a circumvention tool: it does not bypass DRM, paywalls or private-account restrictions.

Third-party notices: see `THIRD_PARTY_NOTICES.md`.
