# ytDownloader

Lightweight Windows desktop downloader built with Tauri v2, React and Rust, with bundled yt-dlp and FFmpeg. Developed by [danielpro.dev](https://danielpro.dev).

Website and installers: https://youtubedownloader.danielpro.dev

## Features (v1.2.1)

### Downloads
- **One paste box:** paste a link (Ctrl+V), press Enter, pick videos, download. Shift+Enter adds more links.
- **Sites:** YouTube (videos, Shorts, playlists, search), plus **public** posts on Vimeo, TikTok, X/Twitter, Instagram (posts/reels) and Facebook. The site is detected automatically and shown as a small badge.
- **Video** (MP4, up to 4K) or **audio only** (MP3 or M4A/AAC).
- Queue with pause, resume, retry, reorder, two parallel downloads and history.
- Playlist watch and scheduled downloads.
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
- The app silently checks `https://youtubedownloader.danielpro.dev/updates/latest.json` on startup and shows a small banner when a new version is out. About → **Check for updates** checks by hand and installs.
- Any failure (offline, the key is not set yet, a bad manifest) only shows a message and never blocks the app.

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

The updater only installs files signed with your key. **Never commit the private key.** `*.key` is in `.gitignore`.

1. **Generate the keypair (once).**
   ```powershell
   npm run tauri signer generate -- -w $env:USERPROFILE\.tauri\ytdownloader.key
   ```
   Pick a password and keep it in your password manager. This creates `ytdownloader.key` (private) and `ytdownloader.key.pub` (public).
2. **Put the public key in the app.** In `src-tauri/tauri.conf.json`, replace `UPDATE_PUBKEY_PLACEHOLDER_REPLACE_BEFORE_PRODUCTION` in `plugins.updater.pubkey` with the full content of `ytdownloader.key.pub`, then commit it. The public key is safe to share.
3. **Build signed** (in a PowerShell session):
   ```powershell
   $env:TAURI_SIGNING_PRIVATE_KEY = Get-Content $env:USERPROFILE\.tauri\ytdownloader.key -Raw
   $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = Read-Host "Key password"
   npm run tauri build
   ```
   Because `bundle.createUpdaterArtifacts` is on, `tauri build` stops if the private key is not set. For a quick unsigned test build, run:
   ```powershell
   npm run tauri build -- --config '{\"bundle\":{\"createUpdaterArtifacts\":false}}'
   ```
   The signed output goes to `src-tauri/target/release/bundle/nsis/` as `ytDownloader_1.2.1_x64-setup.exe` and `ytDownloader_1.2.1_x64-setup.exe.sig`.
4. **Publish.**
   - Upload the installer to `/download/` on the site.
   - Fill `updates/latest.json` (the template is in the site repo): set `version`, `notes` and `pub_date`, set `platforms.windows-x86_64.url` to the installer URL, and set `platforms.windows-x86_64.signature` to the **text inside** the `.sig` file.
   - Upload it to `/updates/latest.json`.
5. **Point the site's download button** at the new version. That is one change in the site's `version.json`.

If the key is lost, installed copies can no longer auto-update. Users would have to install a new build by hand, so back the key up.

## Legal

Only download content you made or are authorized to save and use. Respect copyright and each site's terms. ytDownloader is a front end for yt-dlp, not a circumvention tool: it does not bypass DRM, paywalls or private-account restrictions.

Third-party notices: see `THIRD_PARTY_NOTICES.md`.
