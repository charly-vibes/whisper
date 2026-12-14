# Accept stdin marker for append (whisper-e3r) — one-step heredocs stay on the turu path

## Why

The audit's silent-friction section (corrected baseline): **12 in-window direct-write bypasses** (`cat >>` into `.whisper/` files) and at least 3 in-window clap failures where agents assumed the universal `-` stdin convention:

- `turu append branch - <<'EOF'` → `error: unexpected argument '-' found` (specodelic, plus `--json -` in dulce-de-leche whose stdout then broke `json.load`)
- Bypass writes exist because `cat >> file <<EOF` is one step while `turu append` needs `--stdin` + scope-word discipline; `turu doctor` shows the consequence (`turu.entry-format warn` — entries without Format:1 structure that recall ranking and distill cannot parse).

`-` as "read stdin" is the convention agents already reach for (observed verbatim twice in-window). Rejecting it pushes multi-line writes off the turu path, which is exactly the drift the entry format contract forbids.

## What Changes

- `turu append <scope> -` reads the payload from stdin, exactly as `--stdin` does today.
- When no positional text and no `--stdin` are given **and stdin is piped** (not a TTY), append reads stdin automatically — `echo fact | turu append branch` works.
- Explicit `--stdin` is unchanged; `--text -` stays a literal dash (only the positional marker is special).
- `-` combined with `--stdin` is an argument error (conflict).
- A TTY with no text still fails fast with the existing "nothing to append" suggestion — append never blocks on interactive stdin.

## Capability

`knowledge-append` (MODIFIED requirement: Stdin input).

## Impact

- Affected code: `collect_text` (`src/cmds/knowledge.rs`, via `super::support`), append arg wiring in `Commands::Append`.
- Affected specs: `knowledge-append` (Stdin input requirement gains two scenarios).
- Breaking? No — `--stdin` and positional text behavior unchanged; the dash marker and piped auto-read are additions.
- Non-goal: `-` support on other verbs (recall/distill have no payload); auto-stdin when a TTY is attached (would hang interactive sessions).

Tracker: whisper-e3r
