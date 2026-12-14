# Design: accept-stdin-marker-for-append

## Context

`collect_text(text, texts, stdin)` (`src/cmds/knowledge.rs:22`) already unifies the three payload sources before `reject_empty`. The dash marker and piped auto-read slot into that classifier; `Commands::Append` passes the raw positional through unchanged.

## Decisions

1. **Marker on the positional only.** `--text -` stays literal: repeatable `--text` values are content, and a literal dash body ("- item") is exactly the text agents pass today. Making the flag value special would require an escape hatch (`--`) for ordinary dashes.
2. **Auto-read only when stdin is not a TTY** (`std::io::IsTerminal`). Piped `echo fact | turu append branch` is unambiguous; an interactive session with no payload must fail fast with the existing suggestion rather than silently swallow the user's terminal input. Deterministic in scripts (stdin always non-TTY there), safe in sessions.
3. **`-` + `--stdin` is an error, not a merge.** Two ways to ask for the same payload means one of them is a mistake; loud conflict beats guessing.
4. **Empty piped stdin keeps today's failure.** `reject_empty` already covers it; the envelope suggestion ("pass --text \"...\", a positional text, or pipe stdin") gains no new wording — the marker now makes the third clause trivially satisfiable.

## Risks

- Scripts that call `turu append branch` with stdin inherited from a pipe but *intending* an error: behavior changes from fast "nothing to append" to reading the pipe (then likely "nothing to append" if the pipe is empty). Only observable when the pipe carries data AND the caller wanted an error — no such case appears in the audit corpus.
- `-` in `src/main.rs` clap derive: `allow_hyphen_values` is NOT needed (single `-` parses as a positional value already; the audit failures were clap rejecting it as an unexpected argument under older invocations with extra flags — verify against the current derive shape before implementing).
