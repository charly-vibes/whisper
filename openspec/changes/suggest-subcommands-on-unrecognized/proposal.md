# Suggest subcommands on unrecognized verbs (whisper-8ck) — teach the canonical name, never alias it

## Why

Subcommand aliases are rejected as a fix (user decision): every alias is permanent CLI surface, bloats `--help`, and hides the canonical vocabulary instead of teaching it. The friction is real anyway: the audit corpus shows agents guessing verb names — `remember` ×21, `note` ×17, `snap` ×16, plus `add`, `search`, `record`, `write`, `list`, `config`, `exists` (55+ events pre-window; 0 in-window — cheap insurance, not a top-cost fix). Clap's built-in suggestion only catches *typos* (`app` → tip: 'append'); semantic synonyms are not typos, so they get the bare `unrecognized subcommand` with no way forward.

Second, related machine-contract gap found in the same events: clap parse errors **bypass the genesis envelope entirely** — `turu remember --json` prints raw clap text, so agents piping stdout into `json.load` crash. Every other error path emits the standard envelope; parse errors are the only hole.

## What Changes

- `Cli::try_parse` intercepts `InvalidSubcommand` errors; a data-driven synonym map (error-time only, ~10 entries) prints `did you mean 'turu append'?` on stderr and carries the suggestion in the envelope `hints[]` under `--json`.
  Map (source: audit corpus): `remember`, `note`, `snap`, `record`, `write`, `add` → `append`; `search`, `find`, `list` → `recall`; `config` → `status`; `exists` → `resolve`. Unmapped misses keep clap's existing typo tips and generic guidance.
- In `--json` mode, ALL clap parse errors (unrecognized subcommand, missing required args, unexpected argument) emit the standard error envelope; `--help`/`--version` still print raw (display requests are not errors).
- No aliases are added; `turu --help` is unchanged.

## Capability

New capability: `cli-error-guidance`.

## Impact

- Affected code: `src/main.rs` (parse path: `Cli::parse` → `try_parse` + error mapping), new synonym table module.
- Affected specs: none modified; `cli-error-guidance` added.
- Breaking? No — human output gains a tip line; `--json` output changes from non-JSON clap text to the standard envelope (a fix, not a break).
- Non-goals: alias flags on Commands; shells autocomplete integration; `did you mean` for flag typos beyond what clap already tips (`--supersede` → '--supersedes' already works).

Tracker: whisper-8ck
