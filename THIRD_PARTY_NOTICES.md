# Third-party notices

ytDownloader bundles or depends on third-party software. This file is a starting point for attribution. Confirm the exact licenses of any binaries you distribute.

## yt-dlp

- Project: https://github.com/yt-dlp/yt-dlp
- License: Unlicense
- Role: Video extraction and download engine

## FFmpeg / FFprobe

- Project: https://ffmpeg.org/
- License: LGPL or GPL, depending on the build
- Role: Stream merging and optional audio extraction
- Shipped build: BtbN FFmpeg-Builds `ffmpeg-n8.1-latest-win64-gpl-shared-8.1` (https://github.com/BtbN/FFmpeg-Builds). It is **GPL-3.0** (includes libx264, libmp3lame, libvpx, libvorbis, which the Tools use). The DLLs ship next to ffmpeg.exe/ffprobe.exe with `FFMPEG-LICENSE.txt`; corresponding source: https://github.com/FFmpeg/FFmpeg and the build scripts at the BtbN repo.

## Tauri

- Project: https://tauri.app/
- License: Apache-2.0 / MIT
- Role: Desktop application shell

## React

- Project: https://react.dev/
- License: MIT
- Role: User interface

## Vite

- Project: https://vite.dev/
- License: MIT
- Role: Frontend toolchain

## Tailwind CSS

- Project: https://tailwindcss.com/
- License: MIT
- Role: Styling

## Lucide

- Project: https://lucide.dev/
- License: ISC
- Role: Icons

## Other Rust / npm dependencies

See `src-tauri/Cargo.lock` and `package-lock.json` for the complete graph. Each crate and package retains its own license.
