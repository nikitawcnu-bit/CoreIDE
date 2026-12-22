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

## Round 2 (20 subagents)
- Goal: radical quality pass across IDE, CorePair, mobile, Android, site, docs, CI.
- Rule: only assigned owner edits a code file; others write reports in docs/agent-reports/.

## 2026-12-22 - Security audit (subagent)
- Wrote security audit report: `docs/agent-reports/security.md` (RU).
- Covered: Supabase keys/config, auth (local+Supabase), pairing/agents, CORS, WS, Android.
- Key findings: pairing/agents endpoints have no auth (critical), CORS permissive by default with unsafe fallback, WS unauthenticated, Android cleartext+allowBackup+unencrypted token storage, local mode stores plaintext passwords in memory.
- No code changes, no git commands.
## 2026-12-22 - CorePair/MCP protocol plan (subagent)
- Added `docs/agent-reports/protocol.md` (RU): draft v0.1 CorePair/MCP protocol plan.
- Covers: current baseline (from `corepair-server` code), transports (HTTP JSON-RPC MCP / WS events / REST), event envelope + catalog, MCP tools (current + planned), pairing state machine/flow, agent model/lifecycle/heartbeat, security (authN/authZ/threats/rate limits/audit), rollout phases and open questions.
- No code files changed, no git commands.

## 2026-12-22 - Release/QA checklist (subagent)
- Создан `docs/agent-reports/release.md` (RU): релизный/QA чеклист для Windows/Linux/Android, CorePair server, mobile web `/mobile`, Supabase (local vs supabase auth), smoke-тесты API/MCP/pairing и критерии go/no-go.
- Кодовые файлы не менялись; git не трогался.

## 2026-12-22 - README owner pass (subagent)
- Пересобрал `README.md` как сильную главную страницу репозитория (RU, кроме названий).
- Добавлены/усилены блоки: продукт, статус, ключевые возможности, быстрый старт, CorePair (endpoints/env), Supabase, Android/Mobile Web, релизы, roadmap, документация, структура репозитория.
- Содержание выровнено по текущему состоянию репозитория (desktop prototype + CorePair MVP/скелет + mobile web + Android companion).
- Ограничение соблюдено: изменения только в `README.md` и запись в `docs/TEAM_NOTES.md`; git не трогал.

## 2026-12-22 - Roadmap subagent
- Создан приоритизированный roadmap сильного MVP: `docs/agent-reports/roadmap.md`.
- Фокус приоритетов: P0 (зелёная сборка/CI + smoke-path редактора + защита от потери данных) -> P1 (workspace/проводник, редактор, runner команд, UX-полировка, packaging) -> P2 (CorePair end-to-end demo, mobile/android стабилизация) -> P3 (LSP/PTY/git/production agent runtime).
- Зафиксировано определение MVP: локальный desktop-редактор для реального небольшого проекта (открыть папку -> редактировать/сохранить -> запустить команду -> получить вывод), без блокировки на облаке/агентах.
- Код не менялся; git не трогался.

## 2026-12-22 - Android companion plan (subagent)
- Added docs/agent-reports/android-plan.md (RU): staged roadmap for CorePair Android companion.
- Covered current state (Compose/DataStore/OkHttp+Moshi, existing screens/API usage), gaps, security/session/pairing/agents/MCP/diagnostics phases, API alignment notes, testing and release criteria.
- No code files changed.

## 2026-12-22 - CI workflows reliability pass (subagent, workflows owner)

- .github/workflows/release.yml: least-privilege permissions (contents: read top-level, write only on release job), added CARGO_INCREMENTAL=0, set -euo pipefail / $ErrorActionPreference='Stop', explicit rust-cache workspace + save-if (main/tags), per-artifact SHA256 checksums, checksum upload with artifacts, release bundle assembly step + combined SHA256SUMS.txt, release publishes checksums, kept desktop-success gate with optional Android (continue-on-error).
- .github/workflows/android.yml: added cache-dependency-path for Gradle cache, JAVA_TOOL_OPTIONS, set -euo pipefail, --console=plain, gradle/actions/setup-gradle summary on failure, deterministic APK copy + SHA256 checksum, artifact upload includes checksum, consistent artifact naming (CoreIDE-android-debug-apk).
- .github/workflows/pages.yml: stronger docs verification (index.html exists and non-empty), set -euo pipefail, prints docs tree and size before configure/upload/deploy.
- Scope: only .github/workflows/{release,android,pages}.yml + this note. No git commands.
## 2026-12-22 - Architecture sync (subagent, OWNER: docs/ARCHITECTURE.md)
- Обновлён docs/ARCHITECTURE.md под фактическое состояние репозитория и текущее видение продукта.
- Зафиксировано как есть: desktop = один Rust-бинарник coreide (src/main.rs + src/theme.rs), src/ui/ и crates/ пока пустые (резерв под декомпозицию); editor/explorer/search/palette/settings уже реализованы в main.rs.
- Зафиксировано по CorePair: отдельный crate corepair-server (axum/tokio), in-memory state, auth modes local / supabase proxy, маршруты /health|/version|/info|/mobile|/ws|/mcp + /api/v1/auth/* + pairing/agents endpoints, MCP JSON-RPC (2024-11-05) с tools (ping, get_server_info, server_status, list_agents, get_agent, create_pair_code, get_pair_status, 
evoke_agent).
- Зафиксировано по клиентам: mobile web отдаётся сервером (/mobile), Android companion = отдельный Gradle/Kotlin+Compose проект (data/ui слои, Retrofit/DataStore), роль компаньона (не IDE).
- Уточнены границы ответственности, ограничения MVP (in-memory, WS stub, desktop без сетевого CorePair/MCP клиента) и практичный план эволюции.
- Git не трогал. Другие файлы кода не менял.

## 2026-12-22 - Theme pass (subagent, src/theme.rs owner)
- Improved Material You-like tonal mapping from seed: tuned primary/secondary/tertiary, added on_secondary, stronger container contrast, and seed-tinted neutral surfaces (dark/light).
- Improved contrast/readability: brighter on_surface_variant in dark, stronger outline/outline_variant separation, better disabled content alpha, tuned status colors for dark/light.
- Improved Liquid Glass tokens: clearer glass border/highlight/shadow, better panel hover/active separation, slightly stronger scrim/shadow, added surface_tint.
- Added state token: state_selected (+ StateKind::Selected) and focus_ring() helper; state overlays tuned for visibility.
- Added helpers/types (additive API): StatusKind, on_status(), status_container(), contrast_ratio(), contrasting_on() now picks by contrast ratio.
- Kept existing public fields/method signatures used by main.rs (from_seed/core fields preserved). cargo check (root) passes.

## 2026-12-22 - Auth/Supabase plan (subagent)
- Added `docs/agent-reports/auth.md` with a grounded implementation plan for Supabase accounts.
- Covered: current state (corepair-server auth proxy/local mode, mobile web, Android, desktop placeholder), target architecture, Postgres tables (`profiles`, `user_devices`, `pairing_codes`, `agent_sessions`, optional `user_settings/audit_events`), RLS policies, token model (Supabase access/refresh + agent tokens), and phased rollout per component.
- No code files changed. No git commands run.

## 2026-12-22 - Perf audit (subagent)
- Добавлен отчёт `docs/agent-reports/perf.md` (RU): аудит производительности IDE (eframe), corepair-server, web/mobile web, Android, CI.
- Ключевые P1: IDE полный rehighlight на каждый keystroke + sync file I/O в UI-потоке; server глобальный `RwLock` и write-lock на read-path (`list_agents/get_agent/stats`).
- Ключевые P2: mobile web авто-refresh агентов каждые 5с без паузы при скрытой вкладке; Android release без minify/shrink и без явных OkHttp timeout/backoff; дублирование Android build в CI.
- Код не менялся, git не трогался.
## 2026-12-22 - CorePair server pass (subagent, owner: corepair-server/src/*)

- API/auth/pairing hardening:
  - Centralized Bearer token parsing in routes/util.rs and reused in auth + pairing routes.
  - Normalized/trimmed auth inputs (email/password/refresh token handling) and kept Supabase/local behavior consistent.
  - Pairing routes now validate/normalize device_name/platform/user_code/device_code and return consistent ApiError mappings.
  - Agent heartbeat now bounds status/client_version/capabilities payload sizes.
- MCP improvements:
  - create_pair_code now applies same validation/limits as HTTP pairing endpoint (name/platform length + platform charset, caps bounds).
  - get_pair_status returns clearer mapped error messages for known pairing errors.
  - Kept tool catalog/methods stable; improved argument cleanup for tool calls.
- Errors/structure:
  - Expanded ApiError::from_code coverage (invalid_device_code/user_code/agent_token/authorization/refresh_token).
  - Supabase error mapping now uses ApiError constructor consistently.
  - Added defensive normalization/cleanup helpers in state for pairing/heartbeat inputs.
  - Supabase HTTP client now uses a 15s timeout.
  - CORS allowlist parsing logs invalid entries and fallback behavior.
- Validation:
  - cargo check passes in corepair-server (dev profile).

## 2026-12-22 - Android companion pass (subagent, OWNER: android/*)
- Data/API: aligned Android models with CorePair server responses (health, pair poll, agent metadata fields like client_version/capabilities); added OkHttp timeouts and safer JSON error parsing.
- Integration: added CorePair REST calls used by app flow: GET /health and POST /api/v1/pair/poll (plus existing auth/config/agents/pair device-code endpoints).
- State/UI: AppViewModel now loads health+config together, validates auth inputs, persists last pair device/user code, supports pairing status polling and pairing session clear; Compose screens show health details, pairing status, and lightweight auto-check while pairing is pending.
- UX polish: status pill reflects pairing/connection state; agents/status screens show richer server/agent diagnostics; manifest cleartext dev setting retained for local HTTP.
- Docs: updated android/README.md (features, API list, structure/run notes).
- Scope: only android/* and docs/TEAM_NOTES.md updated. No git commands.

## 2026-12-22 - Accessibility audit (subagent, a11y)
- Created `docs/agent-reports/a11y.md` (RU) with static accessibility audit for website (`docs/index.html`), mobile web (`corepair-server/static/mobile.html`), Android companion (`android/`), and desktop egui app (`src/main.rs`, `src/theme.rs`).
- Key findings: website has good baseline (lang/skip-link/focus-visible/landmarks/reduced-motion) but `.reveal` hides content by default if JS fails and footer has mojibake; mobile web lacks semantic tabs/focus-visible for buttons/field-error associations and has mojibake strings; Android needs live-region/error-field semantics and IME/password UX tweaks; desktop has likely AccessKit/screen-reader limitations and a Tab keyboard trap in editor (`lock_focus` + Tab inserts spaces).
- No code files changed; no git commands run.

## 2026-12-22 - Copy/branding audit (subagent)
- Создан отчёт docs/agent-reports/copy.md (README, сайт, UI).
- Главные находки: канонический репозиторий расходится (Arescoreadmin vs nikitawcnu-bit в истории/ссылках), сайт docs/index.html в текущем состоянии обрезан (есть только hero+features, битые якоря nav/CTA на #preview/#corepair/#mobile/#download, нет footer/закрывающих тегов), UI приложения англоязычный при русских README/сайте/BRAND.
- Рекомендации P0: восстановить целостность лендинга и унифицировать канонический GitHub URL/релизы; P1: зафиксировать языковую стратегию и заменить stub/placeholder тексты в UI на продуктовые.
- Код/кодовые файлы не менялись; git не трогался.
## 2026-12-22 - Landing page (docs/index.html) radical refresh (subagent)

- Rebuilt `docs/index.html` from scratch (clean UTF-8, no mojibake) with a Liquid Glass landing focused on clarity, performance, and mobile usability.
- Structure/CTA: clear hero value prop + primary CTAs (Download release / Source / Quick start), feature grid, IDE preview, CorePair section, Mobile+Android section, Supabase/account section, download/build block, docs links, final CTA footer.
- Messaging aligned to current product: CoreIDE (Rust + eframe/egui, local-first desktop IDE), CorePair (pairing/API/MCP/mobile panel), Android companion (Kotlin + Compose), Supabase auth mode (local or Supabase).
- Performance/accessibility: no scripts, no external fonts/CDN, no emoji; inline SVG only; reduced blur/overlays vs previous page; `content-visibility` on sections; `prefers-reduced-motion` and `prefers-reduced-transparency` fallbacks; skip link, focus-visible, semantic landmarks/headings.
- Mobile: responsive grids collapse to single column, sticky nav wraps, touch-friendly buttons, readable code blocks with horizontal scroll.
- Verification: confirmed no literal `\uXXXX` sequences, no emoji/surrogates, no external icon fonts/CDN links; checked key section anchors render in file.

## 2026-12-22 - OWNER (PRODUCT_SPEC.md, COREPAIR.md)

- Актуализировал `docs/PRODUCT_SPEC.md`: усилены границы продукта, принципы (честный статус), критерии приёмки MVP, Definition of Done, риски/меры, сценарий восстановления, метрики качества.
- Уточнил фактическое состояние репозитория (desktop/CorePair/mobile web/Android/docs) и разделение уровней зрелости (`реализовано` / `каркас-MVP` / `план`).
- Актуализировал `docs/COREPAIR.md` под текущее состояние `corepair-server/`: добавлены `/info`, `/api/v1/pair/poll`, agent get/delete/heartbeat, CORS env (`COREPAIR_CORS_ORIGINS`), 404 fallback, graceful shutdown.
- Уточнён MCP-контур: актуальные методы/инструменты (`server_status`, `get_agent`, `get_pair_status`, `revoke_agent`), примеры вызовов, контрактные ожидания для клиентов.
- Усилены требования безопасности: ограничения local-режима, запрет `service_role` в клиентах, CORS/TLS/rate limit/audit/policy как обязательные шаги до production.
- Ограничение соблюдено: git не трогал, изменения только в `docs/PRODUCT_SPEC.md`, `docs/COREPAIR.md`, `docs/TEAM_NOTES.md`.

## 2026-12-22 - OWNER (src/main.rs)

- UX/perf pass in src/main.rs only (no git actions): command palette now clamps selection, supports prev-tab/open-folder actions, clears state on close, and runs unknown queries as commands.
- Find UX improved: focus-on-open, Enter/Shift+Enter navigation, match count state, and match cache invalidation on tab switch/open/close to avoid stale jumps; query edits no longer steal editor focus.
- Editor/perf: byte-based line/column counting, gutter width adapts to line count, replaced per-frame large-file rescan with single line-count pass, status bar shows active file + save/cursor/lang/spacing in one place.
- Small quality fixes: explorer empty-state/log message for folder open, extra commands (open folder/next/prev), removed unused method, normalized Stroke::new(1.0_f32, ...) in main.rs to clear future-compat warnings.
- Verification: cargo check passes (exit 0); remaining warnings are pre-existing in src/theme.rs.
## 2026-04-04 - Mobile web panel radical UI/UX pass (subagent)

- Owner file edited: `corepair-server/static/mobile.html` (full rewrite, single-file, no external deps).
- Fixed: removed mojibake/broken Cyrillic strings; clean UTF-8 Russian UI text throughout.
- UI/UX: Liquid Glass visual system (layered blur surfaces, highlights, soft borders, depth, gradient background/orbs), mobile-first layout, sticky nav, safe-area insets, large tap targets, clear typography.
- States: explicit badges for server/auth/pair/MCP (online/checking/error/ready), loading button states, empty states, toast notifications, aria-live status boxes.
- Connection: server URL input with save + connect flow, same-origin default, Enter-to-connect, latency shown in /health result, quick "Open /health" link.
- Account (Supabase/local): shows auth mode from `/api/v1/auth/config`, clear login/register/profile/logout actions, session card with token preview, handles "registration without token / confirm email" case, Enter-to-login.
- Pairing: device name/platform defaults from UA, create code, big code display, copy with fallback, expiry/interval chips, manual confirm, "insert last code", MCP create_pair_code result is surfaced into pairing UI.
- Agents: refreshed list rendering, readable status badges, auto-refresh toggle (5s), clear empty/error states.
- MCP: tools/list + ping + tools/call, per-tool args (JSON) toggle, output panel with clear action, safe JSON parsing errors.
- Constraints respected: no external icon fonts/emoji (inline SVG only), no git commands, only mobile.html edited (+ this note).
- Quick sanity check (local): endpoints/IDs present, no duplicate IDs, no mojibake markers, no external font/icon refs, no emoji.
