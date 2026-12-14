# accept-stdin-marker-for-append Tasks

## 1. Dash marker (TDD: red→green)

- [ ] 1.1 RED: failing test — `printf 'fact\n' | turu append branch -` appends the piped payload; envelope reports appended bytes
- [ ] 1.2 GREEN: `collect_text` treats positional `-` as the stdin marker; `--text -` remains a literal dash
- [ ] 1.3 RED/GREEN: `turu append branch - --stdin` is an argument error naming the conflict

## 2. Piped auto-read (TDD: red→green)

- [ ] 2.1 RED/GREEN: `printf 'fact\n' | turu append branch` (no text, no flag, non-TTY stdin) appends the payload
- [ ] 2.2 RED/GREEN: empty piped stdin with no text → "nothing to append" error with the existing suggestion; scope file unchanged
- [ ] 2.3 RED/GREEN: TTY stdin (test via explicitly closed/`/dev/null` stdin in CI) without text or `-` fails fast with "nothing to append" — append never waits on interactive input
- [ ] 2.4 RED/GREEN: `--stdin` behavior is byte-identical to before (regression)

## 3. Refactor (separate ticket, no behavior change)

- [ ] 3.1 REFACTOR: split `collect_text` into a pure classification step (which source wins: text / texts / marker / piped-stdin) and the IO step; unit-test the classifier table

## 4. Validation

- [ ] 4.1 `just test` green; `just lint` clean
- [ ] 4.2 Manual: reproduce the audit one-liners — `turu append branch --topic t - <<'EOF'` and `turu append branch --json - <<'EOF'` — both succeed with clean `json.load`-able stdout
