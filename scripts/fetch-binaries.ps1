# Fetch yt-dlp and FFmpeg binaries for local/production packaging.
# Review licenses before distributing FFmpeg.

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$ytdlpDir = Join-Path $root "src-tauri\resources\binaries\yt-dlp\windows-x64"
$ffmpegDir = Join-Path $root "src-tauri\resources\binaries\ffmpeg\windows-x64"
New-Item -ItemType Directory -Force -Path $ytdlpDir, $ffmpegDir | Out-Null

Write-Host "Downloading yt-dlp..."
curl.exe -L --fail --retry 3 -o (Join-Path $ytdlpDir "yt-dlp.exe") "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe"

# FFmpeg: BtbN GPL *shared* build from GitHub (fast mirror, ~190 MB unpacked
# instead of ~440 MB for the static "full" build). GPL is required because the
# tools use libx264, libmp3lame, libvpx-vp9 and libvorbis. ffmpeg.exe/ffprobe.exe
# load the DLLs from their own folder, so everything is copied side by side.
$ffmpegUrl = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-n8.1-latest-win64-gpl-shared-8.1.zip"
$zip = Join-Path $env:TEMP "ffmpeg-btbn-shared.zip"
Write-Host "Downloading FFmpeg (BtbN GPL shared, GitHub)..."
curl.exe -L --fail --retry 3 -o $zip $ffmpegUrl

$extract = Join-Path $env:TEMP "ffmpeg-btbn-shared"
if (Test-Path $extract) { Remove-Item $extract -Recurse -Force }
Expand-Archive $zip $extract
$bin = Get-ChildItem $extract -Recurse -Directory -Filter bin | Select-Object -First 1
if (-not $bin -or -not (Test-Path (Join-Path $bin.FullName "ffmpeg.exe"))) { throw "FFmpeg binaries were not found in the archive." }
Get-ChildItem $ffmpegDir -File | Remove-Item -Force
Copy-Item (Join-Path $bin.FullName "ffmpeg.exe"), (Join-Path $bin.FullName "ffprobe.exe") $ffmpegDir -Force
Copy-Item (Join-Path $bin.FullName "*.dll") $ffmpegDir -Force
$license = Get-ChildItem $extract -Recurse -Filter LICENSE.txt | Select-Object -First 1
if ($license) { Copy-Item $license.FullName (Join-Path $ffmpegDir "FFMPEG-LICENSE.txt") -Force }
Write-Host "Binaries ready."
