# r4-80 — Root .gitignore + .gitattributes

## Scope
- Touched only: `.gitignore` (root), `.gitattributes` (new), this report.
- Did NOT touch other modified/untracked files present in the worktree (they belong to other agents).
- No git commit.

## What was checked
- Read existing root `.gitignore` (17 lines, minimal).
- Confirmed no root `.gitattributes` existed.
- Confirmed only two `.gitignore` files in repo: root and `android/.gitignore` (android one already covers Gradle/build/local.properties/.idea/*.iml).
- Confirmed no `.vscode/` or `.idea/` directories exist in the worktree.
- Confirmed `LICENSE`, `README.md`, `docs/`, `Cargo.lock`, `corepair-server/Cargo.lock` are tracked and must remain tracked.
- Confirmed `tmp.ps1` and `tmp2.ps1` are currently tracked at repo root (not ignored before; still tracked after — `.gitignore` does not untrack).
- Checked tracked file extensions to align `.gitattributes` with actual repo content (`.rs`, `.md`, `.html`, `.yml`, `.kt`, `.kts`, `.toml`, `.svg`, `.xml`, `.properties`, `.ps1`, `.lock`, etc.).

## Changes made

### `.gitignore` (rewritten, structured)
Kept/covered required entries:
- Build/Rust: `/target/`, `**/target/` (kept; redundant but harmless, covers nested crates like `corepair-server/target/`).
- Logs/temp: `**/*.log`, `build_err.txt`, `_tmp_*` (requested), `*.tmp` (safe extra).
- OS noise: `.DS_Store`, `Thumbs.db`, `Desktop.ini` (small safe Windows addition).
- Env/secrets: `.env`, `.env.*`, `!.env.example`, `!.env.sample`, `corepair-server/.env` (kept existing intent; no secrets added).
- Local settings: `local.properties`, `*.local`, `*.local.*` (covers android/local.properties and similar local-only files).
- IDE/editor: `.idea/` ignored; `.vscode/*` ignored with explicit exceptions for shared settings if they ever appear (`settings.json`, `tasks.json`, `launch.json`, `extensions.json`, `*.code-snippets`). This satisfies "ignore .vscode except shared settings if any".
- Node: `node_modules/`.

Explicitly NOT ignored (verified by rules): `LICENSE`, `README.md`, `docs/`, `Cargo.lock`, `corepair-server/Cargo.lock`.

Notes:
- `.env.example` remains allowed via negation (`!.env.example`) even though none is currently tracked.
- `tmp.ps1` / `tmp2.ps1` are already tracked; adding `_tmp_*` does not affect them. Untracking them was out of scope (and would require git index changes / owner decision).
- No broad rule that could hide `docs/` or source.

### `.gitattributes` (new)
- `* text=auto` (default).
- Explicit LF normalization for requested types: `*.rs`, `*.md`, `*.html`, `*.yml`, `*.kt`, `*.svg`, `*.toml` (`text eol=lf`).
- Also normalized closely related text types present/likely in repo for consistency: `*.yaml`, `*.kts`, `*.xml`, `*.properties`, `*.pro`, `*.json`, `*.js`, `*.css`, `*.sh`, `*.ps1`, `*.txt`, `*.lock`, `.gitignore`, `.gitattributes`, `Dockerfile`, `Makefile`, `LICENSE`.
- `*.bat`/`*.cmd` marked `eol=crlf` if ever added (Windows scripts).
- Common binary extensions marked `binary` as a safety net (`png/jpg/jpeg/gif/ico/webp/jar/apk/aab/keystore/jks`).

Both files written as UTF-8 without BOM, LF line endings.

## Verification
- `git status --short` after changes shows only:
  - ` M .gitignore` (this task)
  - `?? .gitattributes` (this task)
  - plus pre-existing unrelated changes from other agents (not touched).
- No secrets added. No commit made.

## Risks / follow-ups (for owner)
- Tracked `tmp.ps1` / `tmp2.ps1` at repo root look like scratch files; if they should not be in git, owner can `git rm --cached` them in a separate deliberate change (not done here).
- Adding `.gitattributes` may cause line-ending normalization diffs on first renormalization commit (`git add --renormalize .`) — expected, but should be done intentionally by the owner/maintainer.