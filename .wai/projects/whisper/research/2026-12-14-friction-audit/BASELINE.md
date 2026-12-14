# Whisper friction audit — corrected baseline (2026-10-14 → 12-14)

Audit of pi/omp/codex transcripts. Numbers below are the **post-Rule-of-5 corrected** ones; the first-published report had two measurement bugs (documented in `artifact.md`, findings CORR-001/002):

1. **Window bug**: extraction used `SINCE_TS=1760380800` = 2025-10-13T18:40Z, not 2026-10-14 → pi/codex numbers spanned ~14 months.
2. **ASR contamination**: `\bwhisper\b` counted OpenAI-Whisper commands (903 in-window whisper-token-only matches).

## Corrected numbers

| Metric | pi (strict, in-window) | omp | codex |
|---|---|---|---|
| turu-invoking bash calls | 3,710 | 4,991 calls touching (3,920 bash) | 0 |
| clap usage failures | 21 | ~3 exit-code | — |
| envelope errors (genuine, turu) | 7 (supersedes 3, unknown scope 3, private 1) | 8 (supersedes 5, invalid topic 2, group-config 1) | — |
| invalid topic | 1 (bogart `#ship`, Nov 27) | 2 | — |
| supersedes-not-found | 3 | 5 | — |
| help reads (pure) | 166 | — | — |
| bypass direct-writes (`cat >> .whisper/`) | 12 | — | — |
| invented subcommands | 0 | 0 | — |
| `nothing to recall` | 0 | 0 | — |
| panics | 2 (both dev) | — | — |

Demoted vs first report: `nothing to recall` as #1 (0 in-window), aliases (user decision → did-you-mean hints instead, `suggest-subcommands-on-unrecognized`), invented-subcommand cost.

## Follow-ups filed

- whisper-r6l improve-supersede-target-hints · whisper-e3r accept-stdin-marker-for-append · whisper-8ck suggest-subcommands-on-unrecognized · whisper-w31 validate-topic-input-early · whisper-0so resolve `all` · whisper-43l upstream genesis-vibes help leak.

Corpus: `events.jsonl` (pi+codex extraction), `omp_env_err.json`, `omp_fails.json`, original report (`artifact.md`, kept as-reviewed — its numbers are known-wrong).
Not ticketed — audit recommendation "ensure the skill pack ships to repos where turu is routed": all evidence is pre-window (REPLy.jl Oct 1–3). Revisit only if an in-window case appears; note the drop here so the gap is a decision, not an omission.
