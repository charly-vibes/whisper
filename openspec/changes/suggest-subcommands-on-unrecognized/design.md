# Design: suggest-subcommands-on-unrecognized

## Context

`src/main.rs` parses with clap derive (`Commands` enum at :44). Parse errors currently fall through to clap's default stderr rendering and exit — outside the envelope contract enforced everywhere else via `emit`.

## Decisions

1. **Error-time suggestions, not aliases.** Aliases add permanent surface and teach nothing — agents keep using synonyms forever and help text grows. A suggestion fires once, at the miss, and names the canonical verb; the surface never grows. The synonym table is data (a `&[(&str, &str)]` in its own module), trivially auditable, zero help-text footprint.
2. **Table sourced from observed misses, not imagination.** Only verbs actually guessed in the audit corpus enter the map, plus `find` (cousin of the observed `search`). A speculative table teaches wrong habits; provenance goes in the module doc-comment so future entries cite evidence.
3. **Wrap parse errors in the envelope under `--json`.** `InvalidSubcommand`, missing-args, and unexpected-argument errors become `WhisperError`-shaped envelope errors so `| python3 -c json.load` works. `DisplayHelp`/`DisplayVersion` clap kinds pass through raw — a help request is a successful display, not an error. Exit code preserved at clap's 2 for parse failures (2.2 asserts it).
4. **No fuzzy matching of our own.** Clap already tips Levenshtein-close typos (`app` → 'append', `--supersede` → '--supersedes'). The map handles only *semantic* synonyms; everything else keeps clap's generic "unrecognized subcommand" — an unmapped guess should not receive a fabricated suggestion.

## Risks

- Clap error payloads are not structured (stringly `Error`): extracting the attempted verb relies on `clap::Error::kind() == InvalidSubcommand` + context parsing; guard with a fallback to the generic path (worst case = today's behavior).
- Wrapping usage errors into envelopes could hide clap's rendered usage block that agents currently read. Mitigation: envelope `hints[]` carries the same usage line; human mode is untouched.
