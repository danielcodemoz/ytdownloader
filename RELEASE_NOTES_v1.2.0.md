# ytDownloader 1.2.0

Not published. Do not upload an installer or `updates/latest.json` for this version until the Windows deep-link check below has been done on a real machine.

## What's new
- **Open a link from the browser.** `ytdownloader://add?url=<percent-encoded page URL>` focuses ytDownloader and puts the address in the paste box. A download does not start until you press Analyze and confirm.
- **One window.** If the app is already running, the link goes to that window.
- **Same site list.** Only public http(s) links on the supported sites are accepted. Other addresses, blocked sites (paid courses and DRM services), and over-long or malformed links are refused with a message.
- The NSIS installer registers the `ytdownloader://` scheme. A dev build registers it on startup.
- **Watched playlists keep their first folder.** The destination is saved when a playlist is watched or first queued, so later videos reuse it after a playlist rename or download-directory change. Existing watch lists migrate automatically. Each playlist can be paused, resumed or stopped with confirmation; a global pause keeps all checks on standby. Pause flags and destinations survive restarts. Downloads already queued continue.
- **Stronger paste-card glow.** New or unset preferences use the wider thick border and halo. Red, Instagram and blue palettes cycle every three seconds with a smooth crossfade, regardless of the detected site. Reduced motion uses static red. Saved thin/medium preferences are kept.
- **Clear the paste box.** A small × clears all entered links and returns focus to the box.
- **Recent tool jobs.** Status chips, icons and progress make jobs easier to follow. The × clears finished jobs; running and queued jobs remain active, with an explanatory message. Cancel and Open Folder remain available.
- **Export Media Info to TXT.** A native save dialog exports the full input path and aligned duration, resolution, video/audio codecs, frame rate, sample rate, channels, bitrate, container and size fields in PT/EN.
- **Branded PDF reports.** History exports use “ytDownloader Videos Report”, a compact vector download mark matching the app logo, and a matching default filename.
- **More breathing room.** Download actions, History export, Watch controls, Settings save and Recent Jobs have consistent insets and gaps, including at 860×560.

## Notes
- Settings from 1.1.0 are kept.
- Watch data now uses an object containing `paused` and `items`; the old array format is accepted and migrated. Paused checks do not consume unseen videos. A running check merges into current saved state so pause/stop changes and other playlists are preserved.
- The updater is unchanged. This file is notes only; it is not a release.

See README → "Deep link" for the Windows test commands.
