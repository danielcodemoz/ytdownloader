# Fetch yt-dlp and FFmpeg binaries for local/production packaging.
# Review licenses before distributing FFmpeg.

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$ytdlpDir = Join-Path $root "src-tauri\resources\binaries\yt-dlp\windows-x64"
$ffmpegDir = Join-Path $root "src-tauri\resources\binaries\ffmpeg\windows-x64"
New-Item -ItemType Directory -Force -Path $ytdlpDir, $ffmpegDir | Out-Null

Write-Host "Downloading yt-dlp..."
curl.exe -L --fail --retry 3 -o (Join-Path $ytdlpDir "yt-dlp.exe") "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe"

$ffmpegUrl = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip"
$zip = Join-Path $env:TEMP "ffmpeg-essentials.zip"
Write-Host "Downloading FFmpeg essentials..."
curl.exe -L --fail --retry 3 -o $zip $ffmpegUrl

$extract = Join-Path $env:TEMP "ffmpeg-essentials"
if (Test-Path $extract) { Remove-Item $extract -Recurse -Force }
Expand-Archive $zip $extract
$ffmpeg = Get-ChildItem $extract -Recurse -Filter ffmpeg.exe | Select-Object -First 1
$ffprobe = Get-ChildItem $extract -Recurse -Filter ffprobe.exe | Select-Object -First 1
if (-not $ffmpeg -or -not $ffprobe) { throw "FFmpeg binaries were not found in the archive." }
Copy-Item $ffmpeg.FullName (Join-Path $ffmpegDir "ffmpeg.exe") -Force
Copy-Item $ffprobe.FullName (Join-Path $ffmpegDir "ffprobe.exe") -Force
Write-Host "Binaries ready."
