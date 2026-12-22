# CoreIDE Team Notes

Shared coordination file for subagents.

## Tasks
- Improve CoreIDE (design, performance, UX)
- Improve CorePair server/mobile
- Improve Android app
- Improve website/docs/CI

## Status
- Coordinator: started

## Mobile web (corepair-server/static/mobile.html)
- Updated mobile panel UI/UX: liquid-glass layout, tabbed navigation, server URL setting (saved in localStorage), health/version summary, auth flow, pairing code + manual confirm, agents list with auto-refresh, MCP tools list/call.
- Uses existing endpoints only: `/health`, `/version`, `/api/v1/auth/*`, `/api/v1/pair/device-code`, `/api/v1/pair/confirm`, `/api/v1/agents`, `/mcp`.
- Note (server limitation, not changed in Rust): custom server URL works only when CORS allows it (same-origin by default is OK because page is served by CorePair server). If cross-origin mobile access is needed, add CORS headers in server.
- Note: no API for agent delete/revoke, pair-code status polling, or persistent session storage on server; UI reflects current in-memory server behavior.

## 2026-12-22 (subagent)
- Rebuilt README.md as the main GitHub landing page (RU, clear structure).
- Added sections: overview, status, features, mockup, quick start, CorePair, mobile/Android, Supabase env, roadmap, license.
- Kept claims aligned with current repo state (desktop prototype + CorePair stub + Android skeleton).
## CI/Workflows update (subagent)
- release.yml: added concurrency, timeouts, rust-cache, locked release build, Linux pkg-config install, binary existence checks, artifact retention/if-no-files-found, dynamic release name from tag, prerelease auto-detect, fail_on_unmatched_files=false, and publish gated to tag refs (manual dispatch still builds artifacts).
- android.yml: added permissions, concurrency, timeout, setup-java gradle cache, quieter SDK license acceptance, APK output verification, artifact retention.
- pages.yml: added timeout and docs content verification step before configure/upload/deploy; kept existing triggers and pages concurrency.
- Scope: workflow files only (+ this note). No git actions performed.

## Visual system update (theme.rs)
- Reworked src/theme.rs: Material You-like tonal roles from seed (primary/secondary/tertiary, containers, inverse/scrim/shadow).
- Added liquid-glass tokens: glass/glass_panel(+hover/+active), highlight/shadow/border, and GlassStyle presets.
- Added surface level enum + helpers, state-layer colors, status containers (ok/warn/error + on/container).
- Added UI tokens: spacing/radius/typography/elevation/motion constants; color helpers (mix/with_alpha/apply_state/contrasting_on).
- Preserved existing MaterialTheme::from_seed API and existing fields for main.rs compatibility.

## 2026-04-04 - Android companion (CorePair)

- Improved `android/` Compose app structure and UI (Material 3 dark theme, liquid-glass style panels/gradient background, status pill).
- Added navigation with screens: Connect (server URL + config check), Account (register/login/profile/logout), Pairing (pair code + copy), Agents (list/refresh), Status (runtime/server/session diagnostics).
- Added `AppViewModel` + DataStore-backed session/config flow; kept API integration with existing CorePair endpoints.
- Manifest fix: enabled `android:usesCleartextTraffic` for local HTTP server usage (emulator/LAN dev).
- Updated `android/README.md` (clean ASCII) with structure/run/build notes.
- Structural check: Gradle config/manifest/resources present; no Gradle wrapper jar/scripts in repo (README documents system Gradle / wrapper option).
## QA check (subagent)

- Read TEAM_NOTES.md and ran `cargo check` in repo root and `corepair-server/`.
- Root (`core-ide`): compiles OK (`cargo check -q` exit code 0).
- `corepair-server/`: initially failed to compile due to desync.
  - Fixed minimal desync in `corepair-server/src/routes/mcp.rs`: `create_device_code(...)` signature now takes 4 args (`client_version`, `capabilities`); MCP handler was still passing 2. Passed `None, None` minimally.
  - At check time, other agent changes had already adjusted `health`/state/model shapes (e.g. `HealthResponse` fields, `AgentDevice` fields), so no extra code fixes were needed there.
- After fix: `corepair-server` compiles OK (`cargo check -q` exit code 0).
- Remaining non-blocking warnings/desync (not fixed, to avoid conflicts): several added routes/models/helpers are unused/not wired (`/info` handler exists but not routed; pairing poll/agent heartbeat/revoke handlers and some state methods are currently dead code). Other agents may be wiring these.
- No git commands run.

## 2026-12-22 (Docs sync)
- Updated docs/PRODUCT_SPEC.md: aligned with current vision (CoreIDE desktop, CorePair server, mobile web, Android companion, Supabase accounts, MCP/agents), clarified MVP and roadmap.
- Updated docs/ARCHITECTURE.md: added implementation snapshot, module boundaries, CorePair auth modes, MCP contour, mobile web/Android roles.
- Updated docs/COREPAIR.md: unified Russian doc, documented actual endpoints/modes, mobile web + Android companion flows, Supabase setup and security notes.
## CorePair server backend (subagent)
- Improved `corepair-server` API/MCP: added `/info`, pair status polling (`/api/v1/pair/poll`), agent get/delete/heartbeat endpoints, richer health response.
- Added MCP tools: `server_status`, `get_agent`, `get_pair_status`, `revoke_agent`; improved tool schemas and tool error payloads.
- Improved state/auth flow: local logout revokes session token, device-code flow supports poll/confirm status, agent tokens + heartbeat + online/offline tracking, basic validation/cleanup.
- Improved server runtime: configurable CORS origins (`COREPAIR_CORS_ORIGINS`), better tracing defaults, graceful shutdown signal handling, 404 fallback.
- Verified: `cargo check` passes in `corepair-server` (warnings cleaned).
- Updated: `corepair-server/README.md`, `corepair-server/.env.example`.

## 2026-12-22 - Main IDE pass (subagent)
- Reworked src/main.rs for faster UI/render path and better UX.
- Performance: style is applied only when theme/font seed changes (no per-frame style rebuild); kept syntax highlight + line-number caches; added lazy/debounced explorer refresh and capped log size.
- UX/editor: added Ctrl+P command palette, Ctrl+F find bar (next/prev + match count), Ctrl+W close tab, Ctrl+Shift+S save-as, Ctrl+Tab/Ctrl+Shift+Tab tab switch, Tab inserts spaces, quick actions, improved status/header hints.
- Layout: cleaner top bar, tabs (+ button), sidebar explorer actions (up/open folder/open file), improved bottom panel (problems/output activity log), account/settings polish, recent-files cleanup.
- Kept functionality: open/save/tabs/syntax highlight/autodetect/language picker/settings persistence.
- Validation: cargo check fails due to pre-existing src/theme.rs compile error (UiTokens::RADIUS.pill = 999 out of range for u8, line 488). No src/theme.rs edits made (forbidden by task).
## QA check follow-up (subagent)

- Re-checked root after concurrent agent edits: `core-ide` started failing to compile (`src/main.rs` mismatched/unclosed delimiter around editor/CentralPanel block).
- Minimal fix in `src/main.rs`: restored missing CentralPanel `.show(...)` closure before the command palette overlay / persist_settings section (removed structural desync from partial edit). No refactor.
- Re-ran checks: root `cargo check -q` exit code 0; `corepair-server` `cargo check -q` exit code 0.
- Note: main.rs was actively changing during QA; fix was kept minimal to restore compile.

## Website (subagent)
- Полностью пересобран docs/index.html в стиле Liquid Glass (hero, features, CoreIDE preview, CorePair/mobile, account, download/releases, docs links, footer).
- Удалены внешние зависимости (шрифты Google), только системные шрифты; иконки — inline SVG, без эмодзи/иконочных шрифтов.
- Улучшена мобильная адаптация, читаемость, focus-visible, skip-link; эффекты облегчены (blur умеренный, без тяжёлых анимаций), добавлен content-visibility для секций.
- Проверено: UTF-8, нет литеральных \uXXXX, ссылки на GitHub/Releases приведены к origin (nikitawcnu-bit/CoreIDE).
