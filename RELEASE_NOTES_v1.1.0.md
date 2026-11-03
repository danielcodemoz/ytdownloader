# ytDownloader v1.1.0 Release Notes

## New Features

### 1. In-App Auto-Updates (Tauri Updater Plugin)
- Automatic update checking on app startup
- Manual "Check for updates" button in the About screen
- Download, install, and restart flow with progress indication
- Update endpoint: `https://youtubedownloader.danielpro.dev/updates/latest.json`

### 2. New Home Screen
- Large centered "Paste a link" input box with Ctrl+V shortcut
- Quick multi-link input option (collapsible)
- Download statistics display (files saved and total MB)
- Clean, modern design

### 3. Quick Download Options
- **Audio Only**: Choose between MP3 or M4A format
- **Subtitles**: Manual, auto-generated, or both with language selection
- **Embed Thumbnail**: One-click toggle
- **Embed Chapters/Metadata**: Preserve video chapters
- **SponsorBlock Integration**: 
  - Remove segments: sponsor, intro, outro, self-promo, interaction reminders
  - Or mark them instead of removing

### 4. Global Hotkeys (Optional)
- **Ctrl+Shift+D**: Download video from clipboard with default settings
- **Ctrl+Shift+M**: Download audio-only from clipboard
- Disabled by default, can be enabled and rebound in Settings
- Works even when app is minimized

### 5. Sidebar Navigation
- Replaces top header with left sidebar
- Navigation items: Home, Downloads, History, Schedule, Watch, Tools, Settings, About
- Badge counters for active downloads, schedules, and watched playlists
- Professional dark theme (light mode ready)

### 6. FFmpeg Tools Page
- **Trim/Cut Video**: Extract portion with start/end times (fast copy or re-encode)
- **Compress Video**: Target file size or quality preset
- **Convert Format**: MP4, MKV, or WebM
- **Video to GIF**: Animated GIF creation with FPS and dimensions control
- **Extract Audio**: MP3, M4A, WAV, or Opus
- **Convert Audio**: Between audio formats
- **Change Resolution**: Resize video dimensions
- **Remove Audio**: Strip audio track from video
- **Media Info**: View detailed file information (duration, codec, bitrate, etc.)

All tools:
- Process local files using bundled FFmpeg
- Real-time progress tracking
- Output file selection
- "Open file" and "Open folder" when complete

## Breaking Changes
None. All existing features remain functional.

## Required Setup for Daniel

### 1. Generate Updater Keypair

You need to generate a signing keypair for the auto-updater. Run this **once** on your Windows PC:

```powershell
cd D:\WWW STATIC\ytdownloader
npm run tauri signer generate -- -w $env:USERPROFILE\.tauri\ytdownloader.key
```

This creates:
- Private key: `%USERPROFILE%\.tauri\ytdownloader.key` (NEVER commit this!)
- Public key: Printed to console

Copy the public key and replace `UPDATE_PUBKEY_PLACEHOLDER_REPLACE_BEFORE_PRODUCTION` in `src-tauri/tauri.conf.json`.

### 2. Set Environment Variable

Before building releases, set the private key path:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content $env:USERPROFILE\.tauri\ytdownloader.key -Raw
```

Or permanently in Windows:
1. System Properties → Environment Variables
2. Add user variable: `TAURI_SIGNING_PRIVATE_KEY`
3. Value: content of the `.key` file (entire file, including `-----BEGIN PRIVATE KEY-----` and `-----END PRIVATE KEY-----`)

### 3. Build for Windows

```powershell
cd D:\WWW STATIC\ytdownloader
npm run tauri build
```

This creates:
- Installer: `src-tauri\target\release\bundle\nsis\ytDownloader_1.1.0_x64-setup.exe`
- Updater bundle: `src-tauri\target\release\bundle\nsis\ytDownloader_1.1.0_x64-setup.nsis.zip`
- Signature: `src-tauri\target\release\bundle\nsis\ytDownloader_1.1.0_x64-setup.nsis.zip.sig`

### 4. Create Update Manifest

Create `latest.json` with this structure and upload to `https://youtubedownloader.danielpro.dev/updates/`:

```json
{
  "version": "1.1.0",
  "date": "2026-11-03T20:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "signature": "<CONTENT_OF_.sig_FILE>",
      "url": "https://youtubedownloader.danielpro.dev/updates/ytDownloader_1.1.0_x64-setup.nsis.zip"
    }
  }
}
```

To get the signature:
```powershell
Get-Content "src-tauri\target\release\bundle\nsis\ytDownloader_1.1.0_x64-setup.nsis.zip.sig"
```

### 5. Upload Files

Upload to `youtubedownloader.danielpro.dev/updates/`:
1. `latest.json` - The update manifest
2. `ytDownloader_1.1.0_x64-setup.nsis.zip` - The updater bundle (NOT the .exe installer)

**Note**: Users download the full `.exe` installer from your website. The `.nsis.zip` is only for auto-updates.

## Testing Updates Locally

Before publishing:

1. Build a release with a higher version number (e.g., 1.1.1)
2. Create `latest.json` pointing to it
3. Serve it locally:
   ```powershell
   # In the updates folder
   python -m http.server 8080
   ```
4. Temporarily change `tauri.conf.json` endpoint to `http://localhost:8080/latest.json`
5. Build and test the update flow
6. Revert the endpoint change before publishing

## Security Notes

- **NEVER** commit the private key (`.key` file)
- **NEVER** commit `TAURI_SIGNING_PRIVATE_KEY` to `.env`
- The public key in `tauri.conf.json` is safe to commit
- Keep the private key backed up securely
- If the private key is lost, you'll need to generate a new one and all users will need to manually reinstall

## Global Shortcuts Notes

- Disabled by default to avoid conflicts
- User must enable in Settings → Global Shortcuts
- Windows only (Tauri limitation)
- Works system-wide when app is running (even minimized)

## Folder Structure

```
D:\WWW STATIC\ytdownloader\
├── src/                          # React frontend
│   ├── components/
│   │   ├── home/HomeView.tsx    # New home screen
│   │   ├── layout/Sidebar.tsx   # New sidebar navigation
│   │   └── tools/               # FFmpeg tools
│   ├── i18n/                     # EN & PT translations (updated)
│   └── types/index.ts            # TypeScript types (updated)
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── commands/mod.rs      # API commands (FFmpeg added)
│   │   ├── media/tools.rs       # FFmpeg tools implementation
│   │   ├── tools_manager.rs     # Job queue for tools
│   │   └── models/mod.rs        # Data models (updated)
│   ├── Cargo.toml                # Dependencies (updater + global-shortcut plugins)
│   └── tauri.conf.json           # Config (version 1.1.0, updater endpoint)
└── RELEASE_NOTES_v1.1.0.md      # This file
```

## Development

To run in development mode:
```powershell
npm run tauri dev
```

The auto-updater is disabled in dev mode.

## Troubleshooting

### "Update check failed"
- Verify `latest.json` is accessible at the endpoint
- Check JSON format matches exactly
- Ensure the signature in JSON matches the `.sig` file content

### "Signature verification failed"
- Public key in `tauri.conf.json` must match the private key used to sign
- Check that you set `TAURI_SIGNING_PRIVATE_KEY` before building
- Verify the signature in `latest.json` is complete (no line breaks added)

### Global shortcuts not working
- Check that they're enabled in Settings
- Verify no other app uses the same shortcut
- Restart the app after changing shortcuts
- Windows only feature

### FFmpeg tools failing
- Bundled FFmpeg and ffprobe are included in the build
- Check error message in the tool modal
- Verify input file exists and is readable
- Ensure output folder is writable

## License & Legal

See main README. FFmpeg is bundled under LGPL - review FFmpeg licensing for distribution compliance.
