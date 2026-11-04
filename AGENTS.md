# AGENTS.md — ytdownloader

<!-- codex-setup -->
## Codex environment
- **Stack:** Tauri v2 (React/TS + Vite frontend, Rust backend)
- **Setup:** `npm ci && (cd src-tauri && cargo fetch)`
- **Check/test/build:** npm test (vitest); npm run build (tsc + vite); cd src-tauri && cargo check
- **Env vars:** `YT_DLP_PATH`, `FFMPEG_PATH`, `FFPROBE_PATH` (dummy values only in Codex)
- **Notes:** Windows NSIS build/signing is done on Daniel's PC, not in Codex. Never commit *.key.

## Daniel's rules for Codex / AI agents
- Work on a branch and open a PR. Never push to `main`.
- Never commit `.env`, secrets, signing keys (`*.key`), or `uploads/` / `public/uploads`.
- Never copy GPL code (e.g. OmniGet) — ideas only.
- Keep UI text PT/EN as already done in the repo; keep the existing visual style.
- Every site footer references **danielpro.dev**.
- Support modals: Lemon Squeezy stays hidden until activated; M-Pesa only as a QR code.
- Codex does **not** deploy. Deploys are done separately after review.
- Small, focused PRs with a clear description; include screenshots for UI changes.
