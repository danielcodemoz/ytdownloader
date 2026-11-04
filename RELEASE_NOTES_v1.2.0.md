# ytDownloader 1.2.0

Not published. Do not upload an installer or `updates/latest.json` for this version until the Windows deep-link check below has been done on a real machine.

## What's new
- **Open a link from the browser.** `ytdownloader://add?url=<percent-encoded page URL>` focuses ytDownloader and puts the address in the paste box. A download does not start until you press Analyze and confirm.
- **One window.** If the app is already running, the link goes to that window.
- **Same site list.** Only public http(s) links on the supported sites are accepted. Other addresses, blocked sites (paid courses and DRM services), and over-long or malformed links are refused with a message.
- The NSIS installer registers the `ytdownloader://` scheme. A dev build registers it on startup.

## Notes
- Settings from 1.1.0 are kept.
- The updater is unchanged. This file is notes only; it is not a release.

See README → "Deep link" for the Windows test commands.
