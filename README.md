# ytDownloader

Professional Windows desktop app for downloading YouTube videos and playlists, with built-in video/audio processing tools.

The UI orchestrates **yt-dlp** and **FFmpeg**. It does not scrape YouTube itself.

## Features (v1.1.0)

### YouTube Downloads
- Multi-link analysis and playlist support
- Quality selection with ffprobe verification
- Audio language track selection
- Parallel download queue with pause/resume/cancel/retry
- Playlist folders and skip existing files
- Browser authentication for private content

### Quick Download Options
- Audio-only downloads (MP3/M4A)
- Subtitle support (manual, auto-generated, embed or separate)
- Thumbnail and chapter/metadata embedding
- SponsorBlock integration (remove or mark segments)

### Advanced Features
- **Auto-Updates**: In-app update checking and installation
- **Global Hotkeys**: Download from clipboard (Ctrl+Shift+D for video, Ctrl+Shift+M for audio) - optional
- **Schedule Downloads**: Queue videos to download at a specific time
- **Watch Playlists**: Auto-detect and download new videos from followed playlists
- **Clipboard Detection**: Automatically detects YouTube URLs copied to clipboard

### FFmpeg Video Tools
Process local video and audio files with built-in tools:
- Trim/Cut video (fast copy or re-encode)
- Compress video (size target or quality preset)
- Convert formats (MP4, MKV, WebM)
- Create animated GIFs
- Extract/convert audio (MP3, M4A, WAV, Opus)
- Resize videos
- Remove audio tracks
- View detailed media information

### Other Features
- Download history with PDF export
- Dark/Light theme (system-aware)
- English and Portuguese localization
- Diagnostics and technical logs
- System tray with notifications

## Requirements for development

- Node.js 20+
- Rust (stable)
- WebView2 (Windows 10/11)
- yt-dlp and FFmpeg binaries (see below)

End users of a packaged build do not need Node, Rust, or Python.

## Setup

```bash
npm install
```

Place binaries or point to existing tools:

1. Copy `.env.example` to `.env` and set `YT_DLP_PATH`, `FFMPEG_PATH`, `FFPROBE_PATH`, **or**
2. Run `scripts/fetch-binaries.ps1` to download yt-dlp and FFmpeg into `src-tauri/resources/binaries/`.

This machine already has FFmpeg via WinGet; `.env` can point at that install.

## Run

```bash
npm run tauri dev
```

## Test

```bash
npm test
cd src-tauri && cargo test
```

## Build (Windows)

```bash
npm run tauri build
```

Production packaging expects yt-dlp and FFmpeg under `src-tauri/resources/binaries/`. Review FFmpeg licensing before distributing a build.

### First-Time Build Setup

For auto-update support, generate a signing keypair once:

```powershell
npm run tauri signer generate -- -w $env:USERPROFILE\.tauri\ytdownloader.key
```

Set the private key as an environment variable before building:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content $env:USERPROFILE\.tauri\ytdownloader.key -Raw
```

See `RELEASE_NOTES_v1.1.0.md` for complete build and release instructions.

## Legal

Only download content you are authorized to save and use. Respect copyright and the terms of the source service. ytDownloader is a frontend for yt-dlp, not a circumvention tool.
