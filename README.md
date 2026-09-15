# ytDownloader

Lightweight Windows desktop app for downloading YouTube videos and playlists.

The UI orchestrates **yt-dlp** and **FFmpeg**. It does not scrape YouTube itself.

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

## Legal

Only download content you are authorized to save and use. Respect copyright and the terms of the source service. ytDownloader is a frontend for yt-dlp, not a circumvention tool.
