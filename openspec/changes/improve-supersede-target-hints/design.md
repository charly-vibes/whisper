# Design: improve-supersede-target-hints

## Context

`mark_superseded` (`src/workspace/scope.rs:235-254`) walks the scope's items to mark the target; the miss branch throws a static suggestion. The scope's `items` are already in hand at that point, so candidate IDs are free — no extra IO.

## Decisions

1. **Dynamic hint over static text.** The static hint names a recovery command but not a valid value; agents fill the gap with the nearest-looking ID they have (bd ids, `none`, stale shas — all 8 in-window events). Listing live IDs turns the error into a one-turn recovery.
2. **Reject accepting bd-style or short IDs.** Entry ids are sha2-derived (`add-entry-model`); accepting foreign namespaces would make `--supersedes` a fuzzy resolver and break the "canonical keys are pure functions, never invented" convention. Loud miss > silent wrong-target supersede.
3. **Reject fuzzy auto-matching.** Superseding the wrong entry corrupts the knowledge lineage silently. Only exact in-scope matches are valid; the hint exists so the *next* attempt is right, not to auto-correct this one.
4. **Cap at 3 candidates, latest first.** The hint rides in the envelope `hints[]`; longer lists get truncated by agents piping `| head` anyway.
5. **ID-shape sentence.** "entry id (sha2; from `turu recall <scope> --json`) — not a bd ticket id" preempts the cross-namespace confusion observed verbatim in the audit.

## Risks

- Hint length in `--json` output: bounded by the 3-candidate cap.
- Scope files written by `cat >>` bypasses have no parseable entries — the empty/partial-scope branches (2.1/2.2) must degrade to the static hint rather than panic; covered by tests.
