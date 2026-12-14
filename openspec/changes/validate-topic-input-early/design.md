# Design: validate-topic-input-early

## Context

`append` (`src/cmds/knowledge.rs:14-30`) currently runs `collect_text` → `reject_empty` → target resolution, with `validate_topic` invoked later inside the entry-build path. The rule itself (`scope.rs:146-158`) is cheap and pure; only its position is wrong.

## Decisions

1. **Hoist, don't clap-`value_parser`.** A `value_parser` on `--topic` would fail at parse time too, but it replaces the curated hint ("topics are bare keys like 'infra' — no whitespace, parens, or '#'") with clap's generic invalid-value text, and per-value functions on `Option<&str>` with repeatable semantics are awkward in derive. Hoisting one call keeps the exact message, hint, and envelope shape the audit showed agents already read.
2. **No auto-slugification.** Tempting (the two multi-word omp cases would have "just worked"), but it silently rewrites user intent and violates the determinism principle — canonical keys are never invented. The early bare-keys hint teaches the rule; the agent fixes its own key.
3. **Keep the rule scoped to entry-writing verbs.** `recall --topic <k>` is a filter: a miss legitimately returns an empty result. Validating there would turn queries into errors. Only `append` (and future entry-writing verbs) validate.
4. **Order: topic before payload, payload before target.** Topic is the cheapest check (pure, no IO); stdin consumption is the most expensive (blocking). Target resolution needs `ctx` facts — it stays after validation but its own failures (unknown scope, private-checkout) already fast-fail without stdin… verify while implementing: if target resolution also runs after `collect_text`, hoisting topic alone still fixes the audit case; note any further reorder as a follow-up, not scope creep here.

## Risks

- Behavior-visible only in the blocking-stdin case; `--text` invocations get the same error at a marginally earlier point (unobservable except by timing). Tests assert the falsifier (1.1: exit 1 under `timeout 2`, not 124) and the invariants (1.3/1.4).
