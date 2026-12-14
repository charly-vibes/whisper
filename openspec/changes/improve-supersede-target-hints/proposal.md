# Improve supersede target hints (whisper-r6l) — surface in-scope entry IDs on miss

## Why

`supersedes target not found in this scope` is the **top in-window error class** in the corrected friction audit (2026-10-14 → 12-14; numbers revised by the Rule-of-5 review): 8 events across 7 projects (pi: renzi ×2 stale sha, bogart literal `none`; omp: alfa, campanas, vandelay, pretender, catherine).

The failure is structural, not careless: `src/workspace/scope.rs:242` emits a **static** hint (`turu recall <scope> --include-superseded to list entry ids`) that names a command but never shows what a valid ID looks like. Default `recall` hides superseded entries, so agents copy IDs from earlier recall output that are already superseded, or reach for IDs from adjacent namespaces (bd ticket `0922887`, placeholder `none`). Every miss wastes a full note composition: the agent has already written the payload heredoc before learning the target was wrong.

## What Changes

- On a supersedes miss, the error hint becomes **dynamic**: it lists up to 3 latest non-superseded entry IDs from the target scope (id + topic + date), so the agent can retry with a real ID in the same turn.
- The error message states the ID **shape** (entry id from `turu recall <scope> --json`), explicitly noting it is not a bd ticket id.
- When the scope has entries but all matches for the requested id are superseded, the hint names `turu recall <scope> --include-superseded` (existing behavior, now only in the case where it is true).
- When the scope is empty, the hint says so and points at `turu init` / first append.

## Capability

`knowledge-append` (ADDED requirement; the supersedes mechanic itself ships in `add-entry-model`).

## Impact

- Affected code: `src/workspace/scope.rs` (`mark_superseded`), suggestion plumbing in `WhisperError::with_suggestion`.
- Affected specs: `knowledge-append` (one added requirement).
- Breaking? No — error text and hints only; envelope shape unchanged.
- Non-goals: accepting foreign ID namespaces (bd ids) — breaks the determinism principle; fuzzy auto-matching of near-IDs — a silent wrong-target supersede is worse than a loud miss.

Tracker: whisper-r6l
