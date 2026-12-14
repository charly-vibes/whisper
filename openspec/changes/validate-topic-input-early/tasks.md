# validate-topic-input-early Tasks

## 1. Early validation (TDD: red→green)

- [ ] 1.1 RED: failing test — `timeout 2 turu append repo --topic "#x" --stdin --json < <(sleep 5)` exits 1 (not 124) with the `invalid topic '#x'` envelope; stdin is never consumed (time turu directly — `sh -c 'sleep 5 | turu …'` exits 124 when the pipeline's `sleep` outlives turu's fast exit)
- [ ] 1.2 GREEN: hoist `validate_topic(topic)` above `collect_text` in `append` (`src/cmds/knowledge.rs:22`)
- [ ] 1.3 RED/GREEN: multi-word topic (`--topic "kaya evaluation"`) rejects identically via `--text` payloads — same message, same hint, no behavioral delta for text mode
- [ ] 1.4 RED/GREEN: valid topics (bare key, empty) still append — regression guard

## 2. Contract details (TDD: red→green)

- [ ] 2.1 RED/GREEN: `--json` failure carries the bare-keys suggestion in `hints[]`
- [ ] 2.2 RED/GREEN: human mode prints the existing message on stderr; exit 1
- [ ] 2.3 RED/GREEN: `TURU_NOW`-driven appends with valid topics are untouched (timestamp path runs after validation)

## 3. Refactor (separate ticket, no behavior change)

- [ ] 3.1 REFACTOR: make `validate_topic` `pub(crate)` in `workspace::scope` with a unit test table (valid: `infra`, `kaya-e2e`; invalid: `"a b"`, `"#ship"`, `"(x)"`, `""`)

## 4. Validation

- [ ] 4.1 `just test` green; `just lint` clean
- [ ] 4.2 Manual: replay the three audit invocations (kaya, alfa multi-word; bogart `#ship`) — each fails in <1s with the hint, before any payload IO
