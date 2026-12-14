# suggest-subcommands-on-unrecognized Tasks

## 1. Synonym hints (TDD: red→green)

- [ ] 1.1 RED: failing test — `turu remember` (human mode) exits 1 and stderr contains `did you mean 'turu append'?`
- [ ] 1.2 GREEN: `Cli::try_parse` maps `InvalidSubcommand` through the synonym table; table lives in its own module with provenance doc-comment (entries sourced from the audit corpus)
- [ ] 1.3 RED/GREEN: every mapped entry resolves — parameterized test over the full table (`remember|note|snap|record|write|add→append`, `search|find|list→recall`, `config→status`, `exists→resolve`)
- [ ] 1.4 RED/GREEN: unmapped miss (`turu zzz`) keeps clap's generic guidance — no fabricated suggestion

## 2. Envelope contract for parse errors (TDD: red→green)

- [ ] 2.1 RED: failing test — `turu remember --json` stdout parses with `json.load`, `ok == false`, suggestion present in `hints[]`
- [ ] 2.2 GREEN: clap errors are mapped to `WhisperError` and emitted through the standard error path in json mode; exit code stays 1... actually parse failures exit 2 today — preserve exit code 2
- [ ] 2.3 RED/GREEN: usage errors (`turu recall --digest` missing SCOPE) also emit the envelope in json mode
- [ ] 2.4 RED/GREEN: `turu --help` and `turu append --help` still print raw help (display requests pass through, no envelope, exit 0)

## 3. Refactor (separate ticket, no behavior change)

- [ ] 3.1 REFACTOR: extract clap-error → envelope mapping into `src/cmds/support.rs` so the dispatch code in main.rs is a two-liner

## 4. Validation

- [ ] 4.1 `just test` green; `just lint` clean
- [ ] 4.2 Manual: replay the audit's failing invocations (`turu remember --help`, `turu snap branch "..."`, `turu config`) — each names the canonical verb; json variants parse as envelopes
- [ ] 4.3 Confirm `turu sync` output is unchanged (no new verbs, managed block untouched)
