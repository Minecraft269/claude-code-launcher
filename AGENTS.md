# AGENTS.md

Guidance for AI coding agents (Codex/Claude Code) working in this repository.

## Working Conventions

- **GitHub operations**: use `gh` CLI, never the browser manually.
- **Commit messages**: do NOT include `Co-Authored-By` trailers.
- **Code changes**: always `EnterWorktree` first to isolate work.
- **Merge strategy**: merge PR to main only on the final commit; then clean up the worktree.
- **Privacy**: before committing, verify no local private files enter the repo (API keys, settings.json, config/, logs/, etc.).

## Project Overview

A Rust, config-driven launcher for Claude Code (`cc-launcher`). Zero hardcoding; all behavior is controlled by `config/config.toml`. Portable deployment: program + `config/` + `logs/` in the same directory.

**Three UI forms:**
- **CLI** (clap subcommands) — default entry; launches CC when no subcommand given
- **TUI** (ratatui, 4 tabs) — `cc-launcher tui`
- **GUI** (Tauri 2 + React) — `cc-launcher gui` (independent `src-tauri/` crate, optional build)

## Common Commands

```bash
cargo build
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings

cargo run --               # launch Claude Code
cargo run -- update        # update CC
cargo run -- repair        # repair binary
cargo run -- rollback      # roll back to previous version
cargo run -- check         # full diagnostics
cargo run -- tui           # TUI dashboard

# GUI (independent build)
cd src-tauri && cargo build
```

## Architecture

| Module | Responsibility |
|--------|----------------|
| `cli.rs` | clap subcommand definitions (bilingual help) |
| `config/` | TOML schema + load/validate + auto template + profiles |
| `launch/` | preflight + env injection + spawn + crash detection |
| `env/` | env var priority chain + snapshot rollback + templates |
| `auth/` | multi-source API key + daemon bypass + settings.json inject-cleanup (self-healing) |
| `update/` | multi-source updates (self/GitHub/mirror) + segmented download + SHA-256 |
| `repair/` | crash detection + exponential backoff + circuit breaker |
| `rollback/` | version manifest + atomic replacement |
| `logging/` | tracing logs (file+console) + daily rotation |
| `i18n/` | Chinese/English translations + system locale detection |
| `tui.rs` | ratatui 4-tab dashboard |
| `src-tauri/` | Tauri 2 GUI (independent crate, React frontend) |

### Config System

- `config/config.toml`: auto-generated all-comment template on first run (no default config shipped; built-in defaults used)
- Priority: CLI args > config file > system env > built-in defaults
- Validation: type/range checked at load; invalid values reported with specific errors

### Data Flow

```
main() → load config + I18N + logging
  → no subcommand: launch (preflight → env → auth inject → spawn → crash detect/repair)
  → subcommand: update/repair/rollback/check/reset/env/logs/config-path/completions/tui/gui
```

## Key Design Patterns

- **Zero hardcoding**: all paths/URLs/timeouts/models from config; built-in defaults in `config/schema.rs`
- **Multi-source updates**: `update.strategy` controls auto/native/github/mirror order; channels geo-sorted
- **API key safety**: `ApiKeyInjector` injects settings.json at launch, cleans on exit, with stale-key self-heal + signal handlers
- **Error handling**: library-level `thiserror`, application-level `anyhow`, never silently crash
- **Self-healing**: crash detection (grace period) + circuit breaker prevents infinite reinstalls

## CI

GitHub Actions (`.github/workflows/`, all YAML, separate job files):
- `style.yml`: rustfmt + clippy (`-D warnings`)
- `build-test.yml`: 3-OS build + test + artifact verification (--help/--version/--dry-run)
- `config-validation.yml`: config schema tests
- `i18n-check.yml`: language file key consistency

Triggers: core file changes only (src/**, Cargo.toml, Cargo.lock, i18n/**).
