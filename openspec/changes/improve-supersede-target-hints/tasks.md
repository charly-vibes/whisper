# improve-supersede-target-hints Tasks

## 1. Dynamic miss hint (TDD: red→green)

- [ ] 1.1 RED: failing test — scope with 2 entries; `turu append branch --topic t --supersedes deadbeef --text x` fails AND the envelope hint contains one of the live entry ids
- [ ] 1.2 GREEN: `mark_superseded` (`src/workspace/scope.rs:242`) builds the suggestion from the scope's items: up to 3 latest non-superseded entry ids, each with topic and date
- [ ] 1.3 RED/GREEN: hint text states the id shape — contains "entry id" and "not a bd ticket id"

## 2. Edge cases (TDD: red→green)

- [ ] 2.1 RED/GREEN: target scope file exists but every entry is superseded → hint names `turu recall <scope> --include-superseded`
- [ ] 2.2 RED/GREEN: target scope file missing/empty → hint says the scope is empty and suggests `turu init` or first append
- [ ] 2.3 RED/GREEN: `--json` mode still emits the standard error envelope with the dynamic hint (hint lands in `hints[]`)

## 3. Refactor (separate ticket, no behavior change)

- [ ] 3.1 REFACTOR: extract hint construction into a pure `fn supersede_miss_hint(items: &[Item], sup: &str) -> String` unit-testable without IO

## 4. Validation

- [ ] 4.1 `just test` green; `just lint` clean
- [ ] 4.2 Manual: fixture scope reproducing the audit case (append with `--supersedes none`, then with a stale sha) — both hints useful, no note text consumed on failure
