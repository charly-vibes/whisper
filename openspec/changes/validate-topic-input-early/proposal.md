# Validate topic input early (whisper-w31) — reject before the payload is consumed

## Why

`invalid topic` fired 3 times in-window in the corrected audit (omp: kaya, alfa — multi-word topics; pi: bogart `#ship`, Nov 27). The validation lives at `src/workspace/scope.rs:146` but runs **after** `collect_text` in the append path — the agent composes the entire note, pipes the heredoc, and only then learns the topic key was rejected. Two costs:

1. Wasted composition: the full payload is read, then discarded on a one-line validation rule that could run in microseconds at argument time.
2. A hang: with `--stdin` fed by a live pipe (or a heredoc the agent is still streaming), the process blocks on stdin before failing. The rejection the CLI already knows it will make is deferred until after the pipe closes.

The curated hint ("topics are bare keys like 'infra' — no whitespace, parens, or '#'") is good; it just arrives too late.

## What Changes

- `append` validates `--topic` **before** `collect_text`: an invalid topic fails immediately, without consuming stdin.
- Hint text and envelope shape unchanged (`invalid topic '<t>'` + existing suggestion).
- No auto-slugification: topics are user-authored keys; silently rewriting `"kaya evaluation"` to `kaya-evaluation` would invent a key the user never wrote (the repo's determinism principle). The early error with the bare-keys hint is the fix.

## Capability

`knowledge-append` (ADDED requirement).

## Impact

- Affected code: `src/cmds/knowledge.rs` (`append`: hoist the `validate_topic` call), `src/workspace/scope.rs` (validator made `pub(crate)` for reuse).
- Affected specs: `knowledge-append` (one added requirement).
- Breaking? No — same rejection, same message; only the ordering changes.
- Non-goal: validating `recall --topic` (a filter that misses simply returns nothing); auto-slugify; relaxing the bare-key rule.

Tracker: whisper-w31
