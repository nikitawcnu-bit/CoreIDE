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

## Round 3 (target: 100 subagents, waves)
- Goal: make CoreIDE/site/mobile/server feel like a real polished working tool (not AI-ish). 
- Rules: one owner per code file; others write reports to docs/agent-reports/r3-*.md.
- Wave A launched.
- Wave B (reports only) launching.
- Wave C (reports only) launching.
- Wave D (reports only) launching.
- Wave E (reports only) launching.

## 2026-12-24 - Release messaging report (subagent, r3c)
- Added `docs/agent-reports/r3c-release-messaging.md` (RU): guidelines for writing release notes/changelog without hype.
- Covers: principles (facts, user impact, honesty about MVP limits), changelog/release-note templates, tone do/don't table, pre-publish checklist, CoreIDE-specific notes (artifacts, auth modes, in-memory/CORS/cleartext caveats).
- No code changes. No git commands.

## 2026-12-24 - R3B Git integration prep (subagent)
- Added docs/agent-reports/r3b-git-integration.md (RU): minimal read-only Git status/diff UX plan for later and concrete prep checklist for now.
- Scope recommendations: status bar branch/dirty counters, explorer badges, bottom "Source Control" panel with file list + unified diff; no stage/commit/push in first slice.
- Prep now (no code changes): define VCS adapter/model, reserve UI slots (status bar/bottom tab/explorer badge), debounce+timeout refresh policy, normalize paths, keep unsaved vs git-dirty separate.
- No code edits, no git commands run.

## 2026-12-24 - CI/Release/Pages audit (subagent, workflows)

Scope: read-only audit of .github/workflows/{release.yml,android.yml,pages.yml} + related project files. No git commands. No workflow edits.

### release.yml
- Structure mostly OK: top-level contents:read + job-level contents:write for release; desktop matrix (windows/linux) builds with --locked; rust-cache enabled; artifacts uploaded with if-no-files-found:error; android job is continue-on-error and release job gates on desktop success only.
- Practical issue (high): workflow_dispatch builds but does NOT publish a GitHub Release because release job requires `startsWith(github.ref, 'refs/tags/v')`. Manual run is therefore not a publish path.
- Practical issue (high): release file list includes desktop+android+SHA256SUMS with `fail_on_unmatched_files: false`. This hides missing required desktop assets too (not only optional android). Prefer failing on missing required desktop files.
- Practical issue (medium): no PR/push CI workflow for Rust build/test; regressions can land on main until a tag release is attempted.
- Practical issue (medium): android build logic duplicated between release.yml and android.yml with drift (artifact name, checksum filename normalization, JAVA_TOOL_OPTIONS present only in android.yml, setup-java gradle cache + setup-gradle cache redundancy).
- Practical issue (low): Linux deps install libssl-dev but project has no obvious openssl dependency (not harmful); eframe/gtk/xcb/xkb deps look plausible.
- Artifact/checksum wiring: desktop names match Cargo binary `coreide` (windows .exe / linux). Windows sha256 is generated via PowerShell Get-FileHash (format `hash  name`) and Linux via sha256sum; release bundles per-file *.sha256 and combined SHA256SUMS.txt. This is coherent.

### android.yml
- Structure mostly OK: path-filtered push + workflow_dispatch, JDK 17 temurin, Android SDK packages installed, Gradle setup, debug APK built, artifact uploaded.
- Practical issue (high): repo has `android/gradle/wrapper/gradle-wrapper.properties` (Gradle 8.7) but NO `gradlew`, `gradlew.bat`, or `android/gradle/wrapper/gradle-wrapper.jar`. Workflows compensate by installing Gradle 8.7 via `gradle/actions/setup-gradle` and running `gradle` (not wrapper). CI can work, but builds are not wrapper-pinned/reproducible and local/CI drift risk is higher.
- Practical issue (medium): checksum line uses `sha256sum ./CoreIDE-android-debug.apk` (keeps `./` prefix) while release.yml normalizes to bare filename. Inconsistent checksum format across workflows.
- Practical issue (medium): artifact name is `CoreIDE-android-debug-apk` here but release workflow uploads/downloads `CoreIDE-android-debug.apk`; different workflows so no collision, but naming is inconsistent.
- Practical issue (low): no PR trigger; only push paths (android/**, workflow file) + manual dispatch.
- Practical issue (low): `setup-java` has `cache: gradle` and `setup-gradle` also manages Gradle cache (redundant).

### pages.yml
- Structure mostly OK for static docs deploy: permissions (contents:read, pages:write, id-token:write), configure-pages v5, upload-pages-artifact v3 from `docs/`, deploy-pages v4, concurrency cancel-in-progress.
- Practical issue (medium): depends on repo Pages settings using "GitHub Actions" as source; workflow cannot enforce repo setting. If source is "Deploy from branch", deploy behavior/conflicts can occur.
- Practical issue (low): verification checks only `docs/index.html` exists/non-empty; no broken-link/asset sanity check (minor for static site).
- Confirmed: `docs/index.html` and `docs/.nojekyll` exist.

### Cross-cutting practical risks
- Android SDK path is hardcoded to `/usr/local/lib/android/sdk` and sdkmanager path assumes `cmdline-tools/latest/bin`; OK on current ubuntu-latest but brittle if runner image layout changes.
- No signed release APK (debug only) - acceptable if intentional, but should be explicit in release notes/process.
- Recommended minimal fixes: add Gradle wrapper scripts+j ar (or commit generated wrapper), add PR Rust CI, make release workflow_dispatch publish path explicit (or document tag-only), fail on missing required desktop release assets, normalize android artifact/checksum naming across workflows.

## 2026-12-24 - R3 IDE usability report (subagent)

- Added `docs/agent-reports/r3-ide-usability.md` (RU): practical usability improvements for CoreIDE as a working tool, scoped to open folder / edit / save / search / run tasks.
- Grounded in current state (`src/main.rs`, docs): tabs + open/save/folder exist; explorer + command actions present; terminal is placeholder; no project search/replace/tasks runner.
- Proposed prioritized P0/P1/P2 actions and acceptance criteria (atomic save + dirty-close dialog + Save All, file-changed-on-disk handling, find/replace, workspace+CLI open, minimal task runner with problem navigation).
- No code edits, no git commands.

## 2026-12-24 - Site design report (subagent, r3)
- Added docs/agent-reports/r3-site-design.md (RU): calm non-AI product-tool site direction, concrete blocks/copy/structure/visual techniques for CoreIDE landing.
- No code changes. No git commands.
- Wave F (reports only) launching. Target total 100.

## 2026-12-24 - R3 security checklist (subagent)
- Added `docs/agent-reports/r3-security.md` (RU): practical MVP security checklist focused on Supabase keys, tokens/sessions, pairing, CORS (+ transport/Android/Go-No-Go checks).
- Grounded in current code/docs: local-vs-supabase auth mode, `/api/v1/auth/config` behavior, permissive CORS default, pairing/agents endpoints without user-auth binding, `/ws` stub, Android DataStore/cleartext/backup flags.
- No code edits. No git commands.

## 2026-12-24 - QA smoke checklist (subagent, r3-qa-smoke)
- Добавлен `docs/agent-reports/r3-qa-smoke.md` (RU): smoke-набор для ручной проверки IDE / site / server / mobile web / Android.
- Покрыты сценарии: запуск IDE, open/edit/save/find/command palette; рендер/навигация/моб. адаптив лендинга; server health/info/auth-config/pairing/agents/MCP; mobile web `/mobile` UI (connect/auth/pairing/agents/MCP); Android сборка/запуск/connect/auth/pairing/agents и негативные сетевые кейсы.
- Добавлены матрица PASS/FAIL/BLOCKED/N/A, шаблон отчёта прогона и критерии Go/No-Go.
- Код не менялся, git-команды не выполнялись.

## 2026-12-24 - R3B Settings UX/IA (subagent)
- Added docs/agent-reports/r3b-settings-ux.md (RU): proposed settings information architecture for CoreIDE.
- Grounded in current src/main.rs state (sidebar Settings/Account, local settings.json, placeholder account) and existing product/docs constraints.
- Recommendation: move to editor-first dedicated Settings Page with categories + search; keep Sidebar for Explorer; separate Account/CorePair/Sync as domain surface; stage rollout S1-S3.
- No code files changed.

## 2026-04-04 - R3 Brand/Visual (subagent)
- �������� ����� docs/agent-reports/r3-brand-visual.md: ���������� ������� CoreIDE "�������, �� �� AI".
- ������� ��������, �������/������� ����� (�����/�������), ����������� (Inter + JetBrains Mono), ����������/�����, ������ (outline 1.5px), ������� ���������� � do/don't �������.
- ���/��� �� ������; �������� �� ������������ docs/BRAND.md � docs/DESIGN_SYSTEM.md.

## 2026-04-04 - Public roadmap (subagent, r3d)
- Added `docs/agent-reports/r3d-roadmap-public.md` (RU): public-facing roadmap in "Сделано / Делаем / Потом" format.
- Based on current repo state (desktop MVP core, CorePair server/mobile/Android skeleton, docs/CI). No code changes.

## 2026-12-24 - Screenshots/mockups plan (subagent, r3c)
- Added docs/agent-reports/r3c-screenshots-plan.md (RU): honest screenshot/mockup plan for CoreIDE desktop, CorePair mobile web, Android companion.
- Defined rules: real screenshot vs concept mockup vs composition; no fake features/data; label prototype/MVP/concept; hide secrets/tokens.
- Included P0/P1/P2 shot list, capture process, naming/storage convention, and pre-publish checklist. No code changes.
## 2026-12-24 - R3C Landing layout (subagent)
- Added docs/agent-reports/r3c-landing-layout.md (RU): recommended landing structure for CoreIDE as a real developer tool.
- Defined section order, purpose, evidence/proof blocks per section, CTA placement, and anti-AI-fluff rules.
- No code changes. No git commands.
## 2026-04-04 - R3B perf budget (subagent)
- Добавлен документ с performance budget/метриками: docs/agent-reports/r3b-perf-budget.md (RU).
- Покрытие: desktop (CoreIDE/eframe) — startup/input/frame/open-save/memory; web landing (docs/index.html) — LCP/INP/CLS/weight; mobile web (/mobile) — load/feedback/polling; Android companion — startup/jank/memory/network/APK.
- Дополнительно: опорные backend-бюджеты CorePair (health/auth/mcp/agents) и чеклист perf-gate перед релизом.
- Код не менялся; git не использовался.
## 2026-12-24 - Website copy blocks (subagent, r3c)
- Added docs/agent-reports/r3c-website-copy-blocks.md (RU): ready-to-use landing copy blocks (hero variants, value prop, audience, features, how-it-works, CorePair block, CTA variants, FAQ, microcopy) without AI hype.
- Copy aligned with current product state (CoreIDE desktop on Rust, local-first; CorePair optional; mobile web/Android companion as companion surfaces). No overclaims.
- No code files changed.
## 2026-12-24 - R3B Command Palette design (subagent)
- Added report: docs/agent-reports/r3b-command-palette.md (RU).
- Scope: command palette/actions design grounded in current src/main.rs (static actions, Ctrl+P palette, command input) and real CoreIDE workflows.
- Key proposals: single action registry, split Quick Open (Ctrl+P) vs Command Palette (Ctrl+Shift+P), command taxonomy (file/edit/nav/view/corepair/help), context (when) availability, simple ranking + MRU, phased rollout P0-P2.
- No code changes, no git commands.

## 2026-12-24 - README product-page refresh (subagent, OWNER: README.md)
- Rewrote README.md as a product page for the real tool (RU text, EN names): clear value prop, honest status, quick start, components, CorePair/Supabase/Android sections, releases, roadmap, docs links.
- Added explicit preview/mockup links (docs/index.html, docs/mockup.html) and noted no raster screenshots in repo.
- Kept claims aligned with code/docs: desktop eframe/egui app, CorePair MVP (axum, in-memory), mobile web /mobile, Android companion skeleton, optional Supabase auth.
- No git commands. No other files changed except README.md and this TEAM_NOTES append.

## 2026-12-24 - Screenshot checklist (subagent, r3d)
- Added `docs/agent-reports/r3d-screenshot-checklist.md` (RU): checklist for high-quality product screenshots.
- Covers prep, composition, UI/data hygiene, technical params (desktop/web/mobile/android), scenario coverage, pre-publish checks, common mistakes.
- No code files changed.

## 2026-12-24 - Issue templates plan (subagent, r3d)
- Added docs/agent-reports/r3d-issue-templates.md (RU): recommended GitHub Issue Forms for this repo (bug/feature/UX/perf/docs/CI), config.yml policy, labels taxonomy, triage flow, security-report guidance.
- No code files changed. No git commands.

## 2026-12-24 - Terminal/Tasks/Run MVP flow (subagent, report only)
- Added docs/agent-reports/r3b-terminal-tasks.md (RU): minimal MVP flow for run/tasks in desktop IDE (single-task runner, output/status/stop/rerun, no PTY).
- Grounded in current code: BottomTab::Terminal is placeholder, no process spawning; internal command bar is not a shell.
- No code changes, no git commands.

## 2026-12-24 - Docs quickstart (subagent)
- Создан docs/agent-reports/r3c-docs-quickstart.md (RU): практический quickstart для CoreIDE desktop + CorePair server + Mobile Web + Android companion.
- Включены сценарии: локальный запуск без Supabase, проверка /health//info//mobile//mcp, pairing/MCP smoke flow, запуск Android из ndroid/ (URL для эмулятора 10.0.2.2:8787), включение Supabase режима через env vars.
- Зафиксировано ограничение из фактической структуры ndroid/: есть gradle/wrapper/gradle-wrapper.properties, но нет gradlew/gradlew.bat; указан fallback на системный gradle assembleDebug.
- Код не менялся; git-команды не запускались.

## 2026-12-24 - Tone of voice guide (subagent r3d)
- Added `docs/agent-reports/r3d-tone-guide.md` (RU): tone-of-voice guide for CoreIDE (calm, technical, honest).
- Includes principles, vocabulary, UI/docs/error patterns, security wording, and checklist.
- No code changes.

## 2026-12-24 - Pricing/positioning (subagent, r3d)
- Added docs/agent-reports/r3d-pricing-positioning.md (RU): honest open/free/self-hosted positioning grounded in current CoreIDE/CorePair state (Apache-2.0, local-first, optional self-hosted CorePair, local/supabase auth, MVP caveats).
- Focus: clear boundaries (what free/open/self-hosted means and does not mean), no AI-hype messaging, practical wording templates and publication checklist.
- No code changes.

## 2026-12-24 - R3D Visual tokens (subagent)
- Added docs/agent-reports/r3d-visual-tokens.md (RU): visual tokens for calm non-AI style (color, typography, spacing, radii).
- Direction: neutral graphite base, single muted-blue accent, semantic-only status colors, no gradients/glow/AI-decor, 4px spacing grid, small radii (4-10px).
- No code changes. No git commands.
## 2026-12-24 - R3B File Explorer/Workspace spec (subagent)
- Added `docs/agent-reports/r3b-file-explorer.md` (RU): MVP behavior spec for file explorer/workspace.
- Covered: current as-is (flat explorer, no persistence of root, no FS ops), target MVP (single-root workspace, lazy tree, context actions, keyboard basics, state persistence, perf/safety rules), acceptance criteria, risks/integration notes.
- No code files changed.

## 2026-12-24 - R3E Docs style (subagent)
- Added `docs/agent-reports/r3e-docs-style.md` (RU): краткая фиксация стиля документации CoreIDE.
- Зафиксировано: язык/тон, структура канонических docs и agent reports, правила форматирования, разделение факт/план/MVP-ограничения, правила для TEAM_NOTES, антипаттерны.
- Code files not changed. No git commands.

## 2026-12-24 - R3 Backend API audit/plan (subagent)
- Added docs/agent-reports/r3-backend-api.md (RU): audit/plan for CorePair API MVP (auth, pairing, agents, MCP, errors).
- Key findings (from code): pairing/agents/MCP control plane is unauthenticated, no owner_user_id binding, local auth stores plaintext passwords in-memory, CORS permissive by default, WS is unauthenticated stub, in-memory state only.
- MVP priority: close P0 access/ownership gaps first (auth middleware + ownership checks for pairing/agents/MCP), then normalize error contract/request_id and verification_uri config.
- No code changes, no git commands.
## 2026-12-24 - Subagent (r3c-mvp-definition)

- Добавлен отчёт docs/agent-reports/r3c-mvp-definition.md: формализовано определение «рабочего инструмента» для CoreIDE.
- Зафиксирован обязательный контур (Desktop: открыть проект → редактировать → сохранить → переоткрыть без потерь) и опциональные companion-контуры (CorePair/mobile web/Android) с критериями приёмки.
- Явно отмечены допустимые MVP-ограничения: in-memory состояние CorePair, local-auth как dev-only, отсутствие LSP/терминала/облачной синхронизации как неблокирующих пунктов при честной маркировке.
- Код не менялся; git не использовался.

## 2026-12-24 - R3 Android MVP report (subagent)
- Added `docs/agent-reports/r3-android.md` (RU): what is needed for a working Android companion MVP.
- Grounded in current `android/` state (Compose/DataStore/OkHttp+Moshi, existing screens, API usage, cleartext dev manifest, no gradle wrapper jar/scripts in repo) and `corepair-server` pairing flow.
- Key MVP gaps called out: reproducible Gradle wrapper/build path, explicit E2E pairing confirmation step (Android creates code, confirm via `/mobile` or API today), token refresh/re-login handling, LAN/dev network UX, and basic smoke/tests.
- No code changed, no git commands.

## 2026-12-24 - Demo script (subagent, r3d)
- Added docs/agent-reports/r3d-demo-script.md (RU): 2-minute CoreIDE demo script for video/screenshots.
- Includes prep checklist, second-by-second storyboard (voice + on-screen actions), 6 screenshot shots with captions, short video description, backup plan, and publish checklist.
- Scope: docs only. No code changes, no git commands.


## 2026-12-24 - R3B editor polish checklist (subagent)
- Added `docs/agent-reports/r3b-editor-polish.md` (RU): concrete editor polish checklist for making CoreIDE feel like a real working tool.
- Based on current baseline in `src/main.rs` (tabs/syntect/command palette/find/recent files/settings/explorer/log panel) and product docs; no code edits.
- Priorities: P0 data safety + predictable input/navigation, P1 editor essentials (go-to-line/replace/comment/line ops) + UX clarity, P2 perf/big-file behavior; includes smoke and negative test scenarios.

## 2026-12-24 - R3E Hero text variants (subagent)
- Added `docs/agent-reports/r3e-hero-variants.md` (RU): 5 calm, to-the-point hero text variants for CoreIDE.
- Variants cover angles: direct/product, speed+calm, local-first/control, everyday practical workflow, minimal. Includes CTA suggestions and selection notes.
- No code edits. No git commands.
## 2026-12-24 - Website copy blocks (subagent, r3c)
- Added docs/agent-reports/r3c-website-copy-blocks.md (RU): ready-to-use landing copy blocks (hero variants, value prop, audience, features, how-it-works, CorePair block, CTA variants, FAQ, microcopy) without AI hype.
- Copy aligned with current product state (CoreIDE desktop on Rust, local-first; CorePair optional; mobile web/Android companion as companion surfaces). No overclaims.
- No code files changed.
## 2026-12-24 - FAQ for site/README (subagent)
- Added docs/agent-reports/r3d-faq.md (RU): honest FAQ covering product status, platforms, license, local-first/Supabase modes, CorePair/mobile/Android scope, MCP/agents, security limitations, build/run steps, and contribution guidance.
- No code files changed.

## 2026-12-24 - Logging/diagnostics (subagent, report only)
- Added docs/agent-reports/r3d-logging-diagnostics.md (RU): what to log for diagnostics without leaking secrets.
- Covered CorePair server (HTTP/auth/pairing/MCP/WS), desktop action log vs diagnostic logging, mobile web, Android; redaction rules, correlation (
equest_id), safe fields, retention/sharing checklist.
- No code changes.

## 2026-12-24 - Changelog/release notes template (subagent, r3e)
- Added `docs/agent-reports/r3e-changelog-style.md` (RU): template and rules for changelog and GitHub release notes.
- Includes: Keep a Changelog format, release-note template, patch template, pre-publish checklist, tone do/don't, CoreIDE-specific component notes.
- No code changes. No git commands.

## 2026-12-24 - R3E Onboarding/empty-states copy (subagent)
- Added docs/agent-reports/r3e-onboarding-copy.md (RU): copy for first IDE launch and empty states.
- Covered: welcome/first-run screen, no-folder/no-tabs/no-recents states, search/problems/output/terminal/command-palette empty states, CorePair disconnected/empty devices, generic load-error state, microcopy and tone rules.
- Tone: calm, practical, non-AI-hype; clear next actions and honest "not connected yet" wording for MVP gaps.
- No code edits, no git commands.

## 2026-12-24 - R3E Community/contribution rules (subagent)
- Added `docs/agent-reports/r3e-community.md` (RU): минимальные правила сообщества и контрибьюта.
- Зафиксированы: базовые правила общения, формат баг-репорта/предложения, минимальный процесс вклада, стандарты для изменений, политика безопасности/секретов, критерии неприемлемых изменений.
- Приоритет решений: безопасность > корректность > UX > скорость.
- No code edits, no git commands.
## 2026-12-24 - R3B Docs IA (subagent)
- Added docs/agent-reports/r3b-docs-ia.md (RU): information architecture proposal for GitHub Pages + README.
- Defined as-is issues, content layers/audiences, target Pages sitemap (landing sections), README role/template, docs taxonomy (site/product/architecture/design/guides/reference/internal), source-of-truth map, and migration steps (no code changes in this task).
- Recommendation: keep index.html as public landing, treat PRODUCT_SPEC/ARCHITECTURE/COREPAIR/BRAND/DESIGN_SYSTEM/UI_LAYOUT/EDITOR_UX as canonical public docs, mark TEAM_NOTES and gent-reports as internal.
## 2026-04-04 - R3 release plan (subagent)
- Added `docs/agent-reports/r3-release.md` (RU): practical plan to reach a working release for Windows/Linux/Android + what to verify in CI.
- Covered: release definition (preview vs production), current CI state (`release.yml`/`android.yml`/`pages.yml`), per-platform steps (Windows exe, Linux binary/tarball, Android debug vs signed release), CorePair/mobile release checks, CI gaps (fmt/clippy/test/PR CI/version-tag consistency/smoke), go/no-go and known limitations.
- No code changes, no git commands.

## 2026-12-24 - CorePair doc sync (subagent, OWNER: docs/COREPAIR.md)
- Updated docs/COREPAIR.md (RU) to match actual corepair-server code/contracts/security.
- Verified against code: routes/auth.rs, routes/pairing.rs, routes/mcp.rs, routes/ws.rs, routes/health.rs, state.rs, models.rs, supabase.rs, main.rs, README.md, .env.example.
- Documented real behavior: auth modes (local plaintext stub vs Supabase GoTrue proxy), pairing flow (device-code/confirm/poll), agent heartbeat token auth, MCP methods/tools and MCP notification/error quirks, WS stub limits, CORS default permissive + COREPAIR_CORS_ORIGINS allowlist, 404 fallback, graceful shutdown.
- Security section tightened: no auth on pairing/MCP, no rate limit/RBAC/audit/DB, local password plaintext in-memory, token exposure via poll/MCP after confirm, placeholder verification_uri.
- No git commands used. No other files edited.

## 2026-12-24 - Local storage report (subagent, r3d-local-storage)
- Added `docs/agent-reports/r3d-local-storage.md` (RU): where/how to store settings, session/state, caches, logs, secrets for CoreIDE desktop, CorePair server, Android, mobile web.
- Grounded in current code: desktop settings are stored via `settings_path()/load_settings()/save_settings()` (`%APPDATA%\CoreIDE\settings.json` or `~/.coreide/settings.json`, fallback `coreide_settings.json`); CorePair state is in-memory MVP.
- Recommendations: split config/state/cache/logs, canonical OS dirs, `schema_version`, atomic write + `.bak`, tolerant read, cache TTL/size limits, secrets in OS credential store / env / Keystore (not in JSON), explicit clear/reset actions.
- No code changes. No git commands.

## 2026-12-24 - Windows UX expectations (subagent, r3d)
- Added docs/agent-reports/r3d-windows-ux.md (RU): Windows-specific UX expectations for CoreIDE desktop (eframe/egui).
- Covered: window/shell integration (Snap, Alt+Tab/taskbar, title bar), Windows keyboard conventions, file paths/dialogs (backslash/UNC/long paths/case), DPI/ClearType/IME/fonts, accessibility (Narrator/UIA, High Contrast, focus trap risk), install/update/signing/SmartScreen, shell/terminal assumptions, clipboard/drag-drop, performance/reliability, P0/P1/P2 priorities and QA checklist.
- Grounded in current repo state: no explicit Win32 integration found in code; recommendations are target contract. No code changed, no git commands.

## 2026-12-24 - Trust signals (subagent r3d)
- Added `docs/agent-reports/r3d-trust-signals.md` (RU): trust signals for site/README (releases, license, roadmap, status) with P0/P1/P2 checklist.
- Key finding: license metadata mismatch (`LICENSE`/README/site = Apache-2.0, `Cargo.toml` = MIT, `corepair-server/Cargo.toml` missing license field).
- No code changes, no git commands.
## 2026-12-24 - R3D Supabase setup guide (subagent)
- Added docs/agent-reports/r3d-supabase-setup.md (RU): practical Supabase setup guide for CorePair (no secrets).
- Covers: local vs supabase auth modes (from code), Supabase Dashboard steps (Project URL + anon key, Email provider, email confirmation note), env vars / PowerShell+bash run examples, verification via /health /info /api/v1/auth/config /mobile /curl, security notes (anon only, no service_role, no secrets in git), troubleshooting.
- No code changes, no git commands.
## 2026-12-24 - Site nav/footer proposal (subagent, r3d)
- Added docs/agent-reports/r3d-site-nav-footer.md (RU): ideal header/footer spec for CoreIDE product site.
- Recommendations (grounded in current docs/index.html): add ������������ to nav, make ������� the primary CTA, keep GitHub secondary; compact mobile menu for narrow screens; footer expanded with Product/Resources/Project links + copyright/license.
- No code edits. No git commands.

## 2026-12-24 - R3D Error/empty states catalog (subagent)
- Added `docs/agent-reports/r3d-error-states.md` (RU): catalog of error/empty/loading states across desktop IDE, CorePair API/MCP, mobile web panel, Android companion.
- No code changes. No git commands.

## 2026-12-24 - Product principles (subagent r3f)
- Added docs/agent-reports/r3f-product-principles.md (RU): product principles for CoreIDE focused on simplicity, speed, locality.
- Document includes decision rules, anti-patterns, conflict priority, and a feature checklist; aligned with local-first desktop positioning and optional CorePair/MCP layers.
## 2026-12-24 - R3E Trust page report (subagent)
- Added `docs/agent-reports/r3e-trust-page.md` (RU): what to publish on Trust/Security/Data/Locality page for CoreIDE/CorePair.
- Covered: local-first desktop facts, optional CorePair network flows, auth modes (local in-memory vs Supabase anon-key proxy), in-memory MVP limitations, CORS/HTTP/self-host caveats, recommended page structure, safe wording, FAQ, and "what not to promise".
- No code changes. No git commands.

## 2026-12-24 - Feature request template (subagent, r3f)
- Added docs/agent-reports/r3f-feature-template.md (RU): reusable feature request template for CoreIDE (problem/scenario/scope/acceptance criteria/risks/verification/security checklist).
- Covers all surfaces: Desktop, CorePair server, Mobile web, Android companion, Docs, CI.
- No code changes. No git commands.
## 2026-12-24 - Website copy blocks (subagent, r3c)
- Added docs/agent-reports/r3c-website-copy-blocks.md (RU): ready-to-use landing copy blocks (hero variants, value prop, audience, features, how-it-works, CorePair block, CTA variants, FAQ, microcopy) without AI hype.
- Copy aligned with current product state (CoreIDE desktop on Rust, local-first; CorePair optional; mobile web/Android companion as companion surfaces). No overclaims.
- No code files changed.
## 2026-12-24 - R3 Copy/real-product tone (subagent)

- Added docs/agent-reports/r3-copy-real.md (RU): конкретные переписанные формулировки для сайта, README и UI в стиле реального продукта.
- Принципы: факт вместо обещания, конкретика вместо оценок, один язык на поверхность, без AI-хайпа/пустых обещаний, не показывать заглушки как успешные действия.
- Приоритет применения: hero/CTA сайта, шапка+статус README, статусы/команды desktop UI (убрать placeholder/смешение EN/RU), пустые состояния и ошибки mobile/Android.
- Код не менял; git не трогал.

## 2026-12-24 - Performance copy (subagent, r3e)
- Added docs/agent-reports/r3e-performance-copy.md (RU): guidelines for honest performance communication.
- Covers rules (measured vs architectural vs observation), safe claims for current repo state, bad→good phrasing, pre-publish checklist, minimal metric set, and ready-to-use copy blocks.
- Grounded in current facts: no published benchmarks; desktop has sync UI-thread file I/O and highlight guardrails (200k bytes / 4k lines); CorePair is in-memory MVP; mobile web uses polling.
- No code edits.
## 2026-12-24 - Support workflow (subagent, r3e)
- Added docs/agent-reports/r3e-support-workflow.md (RU): workflow for accepting bug reports and diagnostic data.
- Covers: intake channels, minimum required report fields, severity/priority/status triage, per-component diagnostics (IDE/server/mobile web/Android/docs), safe log collection commands, privacy/redaction rules (no service_role/tokens/passwords), smoke-before-escalation checklist, and copy-paste templates.
- No code changes. No git commands.

## 2026-04-04 - R3B Accessibility audit (subagent, reports only)
- Added docs/agent-reports/r3b-accessibility.md (RU): practical prioritized a11y fix list for desktop (egui/main.rs), landing (docs/index.html), mobile web (corepair-server/static/mobile.html), Android (Compose).
- P0 highlights: desktop editor Tab focus trap (lock_focus + Tab inserts spaces) needs escape hatch/setting; verify/enable eframe AccessKit for screen readers; mobile web needs visible :focus-visible and semantic tabs (
ole=tablist/tab/tabpanel, ria-selected/controls).
- P1/P2: skip-link+main in mobile web, form error binding (ria-describedby/ria-invalid), MCP textarea label or/id, auto-refresh ria-pressed, reduced-motion, Android liveRegion + isError/supportingText + IME actions, contrast/UTF-8-mojibake checks, QA checklist.
- No code files changed. No git commands.
## 2026-12-24 - Release owner role/checklist (subagent, r3f)
- Added docs/agent-reports/r3f-release-owner.md (RU): Release Owner role, responsibilities, pre-release/release/post-release checklist, RACI, Go/No-Go criteria, and release-notes caveats.
- Grounded in current repo state: desktop+CorePair+mobile web+Android companion+Pages, release.yml tag/manual behavior, optional Android in release, in-memory/CORS/cleartext/local-auth limitations.
- No code files changed. No git commands.

## 2026-12-24 - Android bugs audit (subagent, r3c)
- Added docs/agent-reports/r3c-android-bugs.md (RU): code-based Android companion bug/risk audit.
- Key findings: infinite pairing auto-poll loop in PairingScreen (LaunchedEffect), refresh token saved but unused/no 401 recovery, plaintext DataStore token storage + cleartext/allowBackup manifest risks, raw network errors despite riendlyMessage(), logout ignores server result, URL normalization/state inconsistencies.
- No code files changed. No git commands.

## 2026-12-24 - Release notes template (subagent, r3e)
- �������� docs/agent-reports/r3e-release-notes-template.md (RU): ������ �������� ������� ��� ����� 1.0.x.
- ��������: ������ GitHub Release, ���������� ������ ����� 1.0.x, ���� ��� CHANGELOG.md (Keep a Changelog), ������� ����� �����������, ������� ������������ (desktop/CorePair/mobile/Android, ����������� MVP, ���������/checksums).
- ��� ��������� ����. ������� git �� �����������.

## 2026-12-24 - R3F Screenshots backlog (subagent)
- Added docs/agent-reports/r3f-screenshots-backlog.md (RU): backlog of screenshot/demo materials for desktop/CorePair mobile web/Android/landing.
- Includes priorities (P0-P2), naming/storage conventions, Definition of Done, risks/blockers, and minimum publish package.
- No code changes. No git commands.


## 2026-12-24 - Release mini checklist (subagent, r3d)
- Added `docs/agent-reports/r3d-release-mini.md` (RU): короткий pre-release чеклист (версия/сборка/smoke/артефакты/go-no-go) для публикации релиза.
- Чеклист ссылается на полный `docs/agent-reports/release.md`; пункты вне скоупа релиза помечать как N/A. No code changes.

## 2026-12-24 - Plugins/extensibility messaging (subagent, r3e)
- Added docs/agent-reports/r3e-plugin-story.md (RU): honest "now/later" story for plugins/extensibility.
- Grounded in current code: single-binary CoreIDE (src/main.rs, src/theme.rs) with hardcoded command palette, built-in theme/syntax, local JSON settings; no plugin API/loader/manifest/marketplace/sandbox.
- Clarified CorePair MCP as integration surface (fixed tool list), not an IDE plugin system.
- Included safe copy-paste wording and criteria for when "plugins" can be claimed honestly. No code changes.

## 2026-12-24 - Desktop smoke checklist (subagent, r3f)
- Added docs/agent-reports/r3f-desktop-smoke.md (RU): manual smoke checklist for CoreIDE desktop (launch, open/edit/save, tabs, find, command palette, settings persistence, run/build, stability/negative cases).
- Scope: docs/report only; no code changes.

## 2026-12-24 - R3E Mobile copy (subagent)
- Added docs/agent-reports/r3e-mobile-copy.md (RU): готовые тексты для mobile web /mobile и Android companion (кнопки, статусы, пустые состояния, ошибки, тосты, глоссарий).
- Термины унифицированы: в UI «Устройство», «агент» — только в техническом/MCP контексте. No code changes.

## 2026-12-24 - R3B Onboarding flow (subagent)
- Added docs/agent-reports/r3b-onboarding.md (RU): desktop first-run/onboarding flow based on src/main.rs (startup tabs, cwd README/recent behavior, explorer default, open file/folder flow, empty states, observations).
- No code changes. No git commands.

## 2026-12-24 - R3F Launch checklist (subagent)
- Added docs/agent-reports/r3f-launch-checklist.md (RU): launch/publish checklist for CoreIDE desktop, CorePair server, mobile web, Android companion, docs/site, CI.
- Covers scope definition, repo/docs readiness, versioning/release notes, security/config checks, build/CI gates, smoke tests per component, publish/post-publish steps, and go/no-go criteria.
- No code changes. No git commands.

## 2026-12-24 - R3F Real tool criteria (subagent)
- Added docs/agent-reports/r3f-real-tool-criteria.md (RU): criteria for "real working tool" (end-to-end flows, honest scope, reliability, UX/perf, security, diagnostics, packaging/docs).
- Included per-component checklists (desktop/CorePair/mobile web/Android/docs) and MVP go/no-go gate.
- No code changes.
## 2026-12-24 - R3E Telemetry policy (subagent)
- Added docs/agent-reports/r3e-telemetry-policy.md (RU): telemetry policy (default OFF) and transparency rules for CoreIDE/CorePair/mobile/Android.
- Defined: telemetry categories, strict opt-in model, never-collected data (code/paths/secrets/tokens/MCP content), future minimal crash-diagnostics payload, UX transparency requirements, retention/deletion, and release/network-audit checklist.
- MVP decision: no telemetry/analytics implemented or enabled; manual bug reports only until opt-in UX and data schema are approved.
- No code changes, no git commands.
## 2026-12-24 - R3F Bug report template (subagent)
- Added docs/agent-reports/r3f-bug-template.md (RU): practical bug report template for CoreIDE Desktop/CorePair/Mobile Web/Android/Docs/CI.
- Includes environment blocks, repro steps, expected/actual, severity/priority, logs/artifacts checklist, and security/redaction notes.
- No code changes.
## 2026-12-24 - R3D Pairing flow (subagent)
- Added `docs/agent-reports/r3d-pairing-flow.md` (RU): ideal PC+phone pairing flow grounded in current `corepair-server` implementation.
- Documented: recommended UX flow (phone creates code -> PC confirms), state diagram, pairing/agent status table, API error catalog (device_code/user_code confusion, TTL, not found, heartbeat auth), UI DoD and next-increment recommendations.
- No code edits. No git commands.

## 2026-12-24 - Naming glossary (subagent R3d)
- Added docs/agent-reports/r3d-naming-glossary.md (RU): glossary for CoreIDE/CorePair/agent/pairing terms.
- Captured key disambiguation: CorePair agent = paired device record (AgentDevice), not an AI/coding agent.
- Recommended precise pairing terms in specs/UI: device_code (poll) vs user_code (confirm); pair code only as informal wording.

## 2026-12-24 - R3D Android UX writing (subagent)
- Added docs/agent-reports/r3d-android-ux-writing.md (RU): short, clear Android companion interface copy (tabs, buttons, hints, empty/error/status texts) mapped to current Compose screens.
- Scope: docs only. No code changes, no git commands.

## 2026-12-24 - R3F Docs gaps (subagent)
- Added `docs/agent-reports/r3f-docs-gaps.md` (RU): user-facing documentation gaps audit.
- Key gaps (P0): no non-dev install/first-run path, no CorePair user quickstart (LAN/firewall/expected results), no troubleshooting/FAQ, no clear MVP limitations in one place, mojibake/encoding issues in user docs.
- P1/P2: keyboard shortcuts, settings/data/log locations, Android APK user install guide, release/checksum/update instructions, docs index by audience, real screenshots, bug-report template.
- No code changes. No git commands.

## 2026-12-24 - R3F Non-AI design rules (subagent)
- Added docs/agent-reports/r3f-non-ai-design.md (RU): concrete "not like an AI-site" design rules for CoreIDE.
- Covers: positioning, anti-AI visual/copy bans, typography/color/grid tokens, landing block structure, screenshot/3D/R3F limits, motion rules, UI component specs, copy formulas, and pre-publish checklist.
- No code changes, no git commands.

## 2026-12-24 - R3F Mobile smoke checklist (subagent)
- Added docs/agent-reports/r3f-mobile-smoke.md (RU): smoke checklist for CorePair Mobile Web (/mobile) and Android companion.
- Covers preconditions/test data, MW/Android smoke cases, quick negative checks, integration points (health/auth/pairing/agents/MCP), PASS/FAIL/BLOCKED criteria, and run report template.
- No code changes. No git commands.
## 2026-12-24 - R3F Trust block for landing (subagent)
- Added docs/agent-reports/r3f-trust-block.md (RU): factual trust block for landing (no hype).
- Content grounded in repo facts: Apache-2.0 LICENSE file, local-first desktop (Rust/eframe), optional separate CorePair (auth/pairing/agents/MCP/mobile), Supabase anon-key mode vs local dev mode, verifiable endpoints.
- Explicitly documented MVP limits/honest boundaries (in-memory CorePair, local auth dev-only, open P0/P1 security items, license metadata mismatch LICENSE Apache-2.0 vs Cargo.toml MIT).
- No code changes.

## 2026-12-24 - R3F Final polish plan (subagent)
- Added `docs/agent-reports/r3f-final-polish.md` (RU): final polish plan to reach "working tool" status.
- Focus: P0 trust fixes (dirty-close/save safety, remove/mask placeholder account/sync/terminal affordances), clean build gate, CorePair honest MVP labeling (local in-memory dev stub), mobile smoke, release/doc consistency.
- No code changes. No git commands.

## 2026-12-24 - README structure guide (subagent, r3e)
- Added docs/agent-reports/r3e-readme-structure.md (RU): ideal README structure for a working tool (principles, ordered sections, anti-patterns, template, checklist).
- CoreIDE-specific notes: add 2-minute smoke-check, component maturity table, single ports/URL table, explicit MVP security boundary, troubleshooting.
- No code changes.

## 2026-12-24 - MCP UX without "AI magic" (subagent, r3e)
- Added docs/agent-reports/r3e-mcp-ux.md (RU): how to present MCP/tools to users transparently (no hidden AI actions).
- Grounded in current CorePair MCP (`/mcp`, tools/list + tools/call, 8 tools) and existing mobile web MCP panel.
- Recommendations: tool risk labels (read/write/sensitive), request preview + explicit confirmation for mutating actions, human summary + raw JSON result, local MCP call audit log, clear actor/status/errors, permission modes for future agent-driven calls.
- No code changes. No git commands.

## 2026-12-24 - R3E install/run matrix (subagent)
- Added docs/agent-reports/r3e-install-matrix.md (RU): platform install/run matrix for CoreIDE Desktop, CorePair Server, Mobile Web (/mobile), and Android companion.
- Grounded in README/CI/workflows and component READMEs: Windows/Linux desktop official (release CI), macOS marked best-effort/unverified, Android debug build via Gradle/Android Studio; included prerequisites, commands, smoke checks, and platform risks.
- No code changes. No git commands.
## 2026-12-24 - MCP UX without "AI magic" (subagent, r3e)
- Added docs/agent-reports/r3e-mcp-ux.md (RU): how to present MCP/tools to users transparently (no hidden AI actions).
- Grounded in current CorePair MCP (`/mcp`, tools/list + tools/call, 8 tools) and existing mobile web MCP panel.
- Recommendations: tool risk labels (read/write/sensitive), request preview + explicit confirmation for mutating actions, human summary + raw JSON result, local MCP call audit log, clear actor/status/errors, permission modes for future agent-driven calls.
- No code changes. No git commands.

## 2026-12-24 - Theme polish (subagent, OWNER: src/theme.rs)
- Tuned Material/Liquid theme to a calmer instrumental look (lower chroma neutrals, less neon/saturated accents, softer glass).
- Improved readability/contrast: clearer on_surface/on_surface_variant/outline separation, stronger disabled text alpha, more distinct surface container steps (dark/light).
- Refined states and surfaces: quieter hover/pressed/focus/selected layers, adjusted glass border/highlight/shadow/panel hover-active for cleaner depth.
- Status colors made more muted/professional while keeping semantic clarity; focus ring softened but visible.
- Preserved public API/fields/method signatures; additive dead_code allows to keep helper/token API warning-clean.
- Validation: cargo check (root) passes.

## 2026-12-24 - R3C CorePair server bugs review (subagent)
- Added `docs/agent-reports/r3c-server-bugs.md` (RU): code-based bug/risk review for `corepair-server/`.
- Key findings: unauth pairing/agents/MCP control surface, pairing token leakage (confirm/poll), confirmed pairing records never cleaned (memory growth), MCP malformed-JSON returns non-JSON-RPC rejection, Supabase identity fallback can fabricate random user, no rate limits / permissive CORS defaults.
- No code changes. No tests run (static review only).


## 2026-04-06 - R3D Linux UX/packaging (subagent)
- Added `docs/agent-reports/r3d-linux-ux.md` (RU): Linux user expectations and packaging plan grounded in current repo state.
- Key findings: release ships raw `CoreIDE-linux-x64` only (no tarball/.deb/.rpm/AppImage/Flatpak), no desktop file/icons/AppStream/manpage; `settings_path()` is Windows-oriented (`APPDATA`/`USERPROFILE`) so on Linux settings may fall back to `coreide_settings.json` in CWD (not XDG).
- Packaging blockers/risks: license metadata mismatch (`Cargo.toml` MIT vs `LICENSE` Apache-2.0), undocumented runtime deps for Wayland/X11/GTK stack, no systemd unit/firewall guidance for corepair-server.
- No code changes.


## 2026-12-24 - R3E Feature cards (subagent)
- Added `docs/agent-reports/r3e-feature-cards.md` (RU): structure and ready copy for website feature cards.
- Recommendation: 4 core CoreIDE cards (project, editor, run, control) + separate ecosystem block (CorePair/Mobile) with honest statuses.
- Observation: docs/index.html has mojibake in hero/features/meta text; rewrite those strings in UTF-8 when implementing.
- No code changes, no git commands.

## 2026-12-24 - R3E Settings copy (subagent)
- Added docs/agent-reports/r3e-settings-copy.md (RU): понятные названия и описания настроек CoreIDE.
- Покрыто: текущие настройки desktop UI (Appearance/Editor), маппинг «сейчас → как лучше», короткие описания, тексты кнопок/автосохранения/reset, связанные подписи (статус-бар, палитра команд), блок «Аккаунт» как локальная заглушка.
- Основано на реальном коде src/main.rs (Settings, draw_settings, команды). Без изменений кода, без git-команд.

## 2026-12-24 - Screenshot captions (subagent, r3e)
- Добавлен docs/agent-reports/r3e-screenshot-captions.md (RU): честные подписи для существующих мокапов/ассетов и шаблоны для будущих реальных скриншотов CoreIDE/CorePair/Android.
- Правило: HTML-макеты (docs/index.html, docs/mockup.html) маркировать как мокап/концепт, не как скриншот реального приложения; реальные скриншоты подписывать с ОС/датой/сборкой и без выдуманных функций.
- Код не менялся, git-команды не запускались.

## 2026-12-24 - CI/release bugs audit (subagent, r3c)
- Added docs/agent-reports/r3c-ci-bugs.md (RU): audit of .github/workflows (release/android/pages) and release readiness.
- Key findings: no PR/push CI for root+corepair-server, release publish is tag-only with no tag/version consistency check, corepair-server binaries not packaged, Android release artifact is debug-only and Gradle wrapper files are incomplete (no gradlew/gradlew.bat/jar), Rust cache save-if in release rarely triggers, Android CI steps duplicated across workflows.
- Actionable plan included: add PR CI, package corepair-server, fix wrapper/use ./gradlew, enforce tag==version, define debug vs signed Android release policy.
- No code/workflow edits.
## 2026-12-24 - R3E Error Copy (subagent)
- Added docs/agent-reports/r3e-error-copy.md (RU): human-friendly error message map for IDE/server/mobile/Android.
- Covered: tone/principles, IDE file/settings errors, CorePair API error-code map, Supabase mapping, MCP/WS errors, mobile web/Android copy fixes.
- Key recommendation: keep stable server code, map to localized human messages on clients; never surface raw Supabase/exception strings to users; split IDE status vs technical log.

## 2026-12-24 - R3F CorePair server/MCP smoke checklist (subagent)
- Added docs/agent-reports/r3f-server-smoke.md (RU): smoke checklist for CorePair server and MCP.
- Covers: run/config (local vs Supabase), /health /version /info, MCP JSON-RPC (initialize/ping/tools/list/tools/call), all 8 MCP tools, end-to-end pairing flow (MCP create/poll + REST confirm + heartbeat + revoke), local auth sanity, negative cases, WS/mobile sanity, PASS/FAIL criteria, report template.
- Grounded in current corepair-server source (no runtime execution in this pass). No code changes.
## 2026-12-24 - Android companion UX polish (subagent, OWNER: android/*)
- Improved CorePair Android companion from demo-like flow to a clearer working tool (Compose UI, no new deps).
- Connect: clearer URL guidance (emulator vs LAN phone), emulator-default quick action, explicit not-connected empty state, readable server/auth/health summary, next-step hint after successful check.
- Account: signed-in state surfaced prominently; sign-in/register form simplified with password visibility toggle, basic inline validation hints, disabled actions until input present; clearer sign-out/switch-account copy.
- Pairing: step-by-step flow (create code -> enter on desktop -> auto-check), pairing status badges (pending/confirmed/expired), copy-code feedback, auto-poll kept (5s) with explicit indicator, expired/confirmed guidance, safer action labels.
- Agents: better empty state with recovery steps, last-refresh timestamp, agent status badge/color, clearer metadata labels.
- Status/diagnostics: copy-diagnostics action, troubleshooting section (connect/auth/no agents/expired code), clearer session/server summaries.
- Error handling: dismissible global error banner, friendlier network/HTTP error mapping (DNS/connect/timeout/HTTP status), URL/email/password validation before requests, auto-refresh agents after confirmed pairing.
- Files: android/app/src/main/java/com/coreide/corepair/ui/Screens.kt, AppViewModel.kt, CorePairApp.kt, android/app/src/main/java/com/coreide/corepair/data/CorePairApi.kt.
- Validation: static code review only (Android SDK/Gradle not run in this session). No git commands.

## 2026-12-24 - CorePair server MVP hardening (subagent, OWNER: corepair-server/src/*)

- Validation/errors: added AppJson extractor (routes/util.rs) so malformed/missing JSON bodies return consistent ApiError JSON (400/415) instead of Axum default rejections; tightened auth email/password validation and normalized auth email casing.
- Auth: bearer token parsing now distinguishes missing vs invalid Authorization header; added safe auth logs (register/login/logout/refresh success/failure) without secrets.
- Pairing/agents: create/confirm now log key events; heartbeat/revoke paths keep consistent ApiError mapping; pairing input normalization/limits remain enforced on HTTP + MCP create_pair_code (lowercased platform).
- MCP: /mcp uses AppJson; get_server_info includes protocolVersion + notifications/initialized and fuller endpoint hints; tool behavior kept compatible.
- Routing/info: added /api/v1/info and /api/info aliases; /info now exposes auth endpoints + agents heartbeat and includes notifications/initialized in MCP methods.
- CORS/runtime: COREPAIR_CORS_ORIGINS supports "*" explicit permissive mode, logs invalid entries/fallback, adds preflight max-age and ORIGIN header allow; default remains permissive for MVP.
- State cleanup: expired pending device codes are cleaned up (including confirmed-expired) to prevent in-memory growth; agent records unaffected.
- Validation: `cargo check` passes in `corepair-server` (dev profile).

## 2026-12-24 - PRODUCT_SPEC actualization (subagent, OWNER: docs/PRODUCT_SPEC.md)

- Updated `docs/PRODUCT_SPEC.md` to reflect real repo state and the current goal: make CoreIDE a working tool ("rabochiy instrument") for local day-to-day development.
- Made MVP criteria explicit and checkable (Desktop MVP first): green build (`cargo check`/run), open-edit-save-find-run-output smoke path, no data loss, local-first (no account/network/CorePair required), visible errors, basic keyboard flow.
- Added honest limitations: desktop currently fails `cargo check` at workspace root due to `src/theme.rs` unclosed delimiter (compile blocker); CorePair server compiles; CorePair storage is in-memory; local auth is dev stub; no LSP/full terminal/production hardening; Android/mobile are companion MVP skeletons.
- Kept scope split clear: Desktop core > CorePair companion contour; docs must not claim unverified features.
- Did not touch git. Did not modify code files.

## 2026-12-24 - R3E API naming (subagent)
- Added docs/agent-reports/r3e-api-naming.md (RU): naming recommendations for CorePair REST/MCP/WS API, JSON fields, and error codes.
- Key recommendations: unify token naming (ccess_token/aliases), make pairing confirm/poll status semantics explicit, separate agent lifecycle vs presence, standardize error envelope (code/message/details/request_id) and stable snake_case error codes, keep MCP tool arg names aligned with REST.
- No code changes.

## 2026-12-24 - R3F Copy debt audit (subagent)
- Added docs/agent-reports/r3f-copy-debt.md (RU): text/terminology debt audit across README, landing, desktop UI, mobile web, Android, and docs.
- Key P0: mojibake/broken encoding in README.md and docs/index.html (user-facing copy unreadable in places) + mojibake fragments in historical TEAM_NOTES entries.
- Key P1: inconsistent terminology (CoreIDE/CorePair naming, folder/project/workspace, pairing/привязка/device-user code, agent/device/client, sign-in/login/account modes) and mixed RU/EN UI strings (notably desktop and Android).
- Proposed canonical glossary and acceptance criteria for a follow-up copy pass. No code edits, no git commands.

## 2026-12-24 - R3F Consistency check (subagent)
- Added docs/agent-reports/r3f-consistency.md (RU): проверка консистентности названий/ссылок/версий.
- Findings: имена CoreIDE/CorePair в целом консистентны; критичный mismatch ссылок (README + текущий docs/index.html -> Arescoreadmin/CoreIDE, фактический origin -> 
ikitawcnu-bit/CoreIDE); критичный mismatch лицензии (LICENSE/README = Apache-2.0, оба Cargo.toml = MIT); версии пакетов согласованы ( .1.0), но есть mojibake в описаниях/части русских текстов и устаревшие имена crate в docs/mockup.html.
- No code changes. No git commands (кроме read-only git remote -v).

## 2026-12-24 - Tech debt report (subagent, r3f)
- Added docs/agent-reports/r3f-tech-debt.md (RU): consolidated tech-debt list for code/architecture/CI.
- Key P0 findings: desktop build currently broken per build_err.txt (main.rs Vec::take compile error + Stroke/future-compat warnings), and no Rust PR/push CI gate.
- Scope: docs/report only; no code edits, no git commands.

## 2026-12-24 - UX pass (subagent, OWNER: src/main.rs)

- main.rs only: improved real editor UX without changing other files.
- Save/open stability: cancel-save status message, refresh explorer after save, open-path accepts folder paths (switches explorer root), recent-file missing entries are cleaned up.
- Dirty-tab safety: closing a dirty tab now asks for a second close to discard unsaved changes.
- Find UX: query changes jump to first match, status shows match/no-match feedback, find state resets on tab switches.
- Explorer UX: clearer empty-folder state, "Locate active" button, refresh after save, recent list kept.
- UI text cleanup: removed slogan-like labels ("fast/clean", "Fast, local, autosaved"); terminal panel states clearly that terminal is not embedded.
- Command palette/details: shortcut hints shown in action list; Escape clears palette query.
- Small editor UX: copy-path button in header.
- Verification: `cargo check` in project root finished successfully (dev profile).

## 2026-12-24 - Desktop MVP bugs/rough edges audit (subagent, r3c)
- Added docs/agent-reports/r3c-desktop-bugs.md (RU): code-based list of likely bugs/rough edges in current desktop MVP (src/main.rs, src/theme.rs).
- Top risks: no dirty-close/exit confirmation and no content autosave/recovery; non-atomic file/settings writes; duplicate tabs from non-normalized paths; find jump issues (Unicode byte index mismatch + no scroll-to-match).
- No code changes. No git commands.

## 2026-12-24 - Landing page redesign (subagent, OWNER: docs/index.html)

- Rebuilt docs/index.html as a calm product landing (not an AI-style page): light neutral palette, clean typography, no gradients, no blur-heavy glass, no external fonts/CDN/emoji.
- Structure: clear hero + honest status badge, 3 CTAs (Download release / Build from source / Docs), product mockup blocks (CSS-only, labeled as UI mockup), features, CorePair section with run commands, status table (honest MVP/WIP), mobile/web+Android block, download/build cards, docs links, footer.
- Copy: Russian, factual, no hype; honest about active development and MVP state.
- Checks: UTF-8 valid, no literal \uXXXX sequences, no emoji, no external font/CDN/script/style links, no gradients. Only docs/index.html changed (+ this note). No git commands.
