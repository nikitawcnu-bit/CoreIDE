# r4-70 — CI final check

## Scope
- `.github/workflows/ci.yml` only (no other files changed).
- No git commit.
- No secrets added (workflow uses only default `GITHUB_TOKEN`/read permissions).

## What was checked

1. **Clippy job environment/deps (already OK)**
   - `clippy` job runs on `ubuntu-latest`.
   - Linux GUI/build deps are installed before clippy: `pkg-config`, `libgtk-3-dev`, `libxcb-render0-dev`, `libxcb-shape0-dev`, `libxcb-xfixes0-dev`, `libxkbcommon-dev`, `libssl-dev`.
   - Matches the `check` job dependency set.

2. **Secret scan exclusion for agent reports (already OK)**
   - `repo-sanity` secret pattern scan uses `git grep ... -- ':!docs/agent-reports/*' ':!target' ':!node_modules'`.
   - So `docs/agent-reports/**` is excluded from secret-pattern scanning as required.

3. **Root/server test coverage in CI (gap found)**
   - Before: workflow had `fmt`, `check`, `clippy`, `repo-sanity` but no `cargo test` steps for root or `corepair-server`.

## Change made

Added a dedicated `test` job (`Rust tests`, `ubuntu-latest`, 30 min timeout) with the same Rust/cache/Linux-deps setup used by check/clippy, and two explicit test steps:

- `Cargo test (workspace root)`  
  `run: cargo test --locked`
- `Cargo test (corepair-server)`  
  `working-directory: corepair-server`  
  `run: cargo test --locked`

This adds the missing root unit-test execution (including theme tests in `src/theme.rs`) and adds server test execution (previously absent).

## Validation

- YAML parse check (PyYAML): `python -c "import yaml,sys; yaml.safe_load(open(r'D:\Users\wcnu8\Desktop\CoreIDE\.github\workflows\ci.yml', encoding='utf-8')); print('YAML_OK')"` → `YAML_OK`.

## Notes / residual risk (not changed)

- `check`/`clippy` use `--all-targets`; `test` uses default `cargo test` target selection (standard for unit/integration/doc tests as configured by Cargo). Left as-is to avoid broadening behavior unnecessarily.
- Root is a GUI (`eframe/egui`) crate; Linux deps were included in the new test job to keep build parity with check/clippy. Actual CI runtime outcome still depends on repository tests/environment.
