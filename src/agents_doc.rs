//! Purpose: the version-matched agent guide served by `turu agents-doc`.
//!
//! Responsibilities:
//! - hold the guide text: a leading `trigger:` line, the knowledge-workspace
//!   orientation body, and exactly one `<!-- always -->` section carrying
//!   turu's per-session rules;
//! - stay static: ddl captures the guide per turu version, so it must not
//!   depend on repository state (paths are shown as layout templates, not
//!   resolved from the current checkout).
//!
//! Rationale: contract from docs/standardization.md — print markdown to
//! stdout and exit 0; `ddl agents sync` uses the trigger line as the guide
//! index entry and copies the always section verbatim into the root agent
//! block.

/// The full guide printed by `turu agents-doc`.
pub(crate) const GUIDE: &str = "\
trigger: when recalling or appending to the knowledge workspace

# turu (whisper) guide

turu is the deterministic knowledge workspace for AI agents: notes live in
scoped markdown files with structured entries, and every write routes
through exactly one destination per call.

## Workspace layout

- Global rules: `~/.whisper/rules.md`
- Repo scope: `<repo>/.whisper/env.md`
- Branch scope: `<repo>/.whisper/branches/<slug>/notes.md`
- Worktree scope: `~/.whisper/repos/<key>/worktrees/<slot>/env.md`
- Private zone (never pushed): `<repo>/.whisper/private/…`
- `--global` escape hatch (read-only checkouts, CI):
  `~/.whisper/repos/<key>/{env.md,branches/<slug>/notes.md}`

## Scopes

- `global` — machine-wide rules (`rules.md`)
- `repo` — project knowledge for this checkout
- `branch` — per-branch notes
- `worktree` — per-worktree environment notes
- `group` — shared knowledge directory routed by config groups
- `all` (recall only) — scopes composed in precedence order

## Commands

- `turu key` — canonical repo key, branch slug, and worktree slot
- `turu resolve <scope>` — the exact destination path for a scope
- `turu append <scope> [--global|--private] --text ... [--topic k] [--supersedes id]` — extend, don't duplicate
- `turu recall <scope> [--topic k] [--budget bytes] [--digest]` — ranked, budget-bounded slice (`--json` recommended)
- `turu distill <scope> --begin|--commit` — two-phase condensation: turu snapshots and guards, the agent rewrites
- `turu bundle pack|unpack` — deterministic, transport-agnostic knowledge bundles
- `turu status` / `turu doctor` — one path envelope / deep diagnostics

<!-- always -->
- Resolve, never guess: use `turu resolve <scope>` for destinations and route every write through `turu append`/`turu distill` instead of ad-hoc notes.
- JSON is stdout-only: never merge stderr into `--json` stdout (no `2>&1`); human and error lines go to stderr.
- `--supersedes` targets a live in-scope entry id from `turu recall <scope> --json`; already-superseded or foreign ids error with live-id hints.
<!-- /always -->
";
