# Whisper (turu) friction audit — pi / omp / codex, 2026-10-14 → 12-14

## Corpus & method

| Source | Window volume | turu activity found |
|---|---|---|
| pi (`~/.pi/agent/sessions`) | 1,596 sessions | 12,777 bash calls invoking turu/whisper/turututu |
| omp (`archive` transcripts) | all projects | 4,991 tool calls touching turu/whisper (3,920 bash) |
| codex (`~/.codex/sessions`) | 32 sessions Oct 14–Nov 4 | **~5 calls, all incidental** — matches were AGENTS.md text, not commands |

Signal extraction: envelope `ok:false`, clap usage failures, panics, retried commands, and file-write bypasses. Caveats: compound bash commands blur attribution (turu + cargo in one call); omp's `error=true` misses exit-0 `ok:false` responses, so I scanned results separately; my first-pass classifier over-counted ~663 "failures" that were actually `--help` reads.

## Headline: friction is UX-shaped, not crash-shaped

- **0 user-facing panics.** All 29 panics are dev-time (`tests/cli.rs`, `src/workspace.rs:598`, `src/entry.rs:299` during development).
- **~230 genuine CLI failures** across pi+omp in 2 months: 99 clap usage failures, ~130 envelope errors.
- **~600 help-read round trips** (~5% of all turu calls) — sessions re-learn the CLI every time.
- **97 direct-write bypasses** (`cat >>` into `.whisper/` files) — the biggest silent failure.

## Taxonomy, ranked by observed cost

| # | Class | Count | Example | Root cause |
|---|---|---|---|---|
| 1 | `nothing to recall in this scope` as **error** | ~96 | empty repo scope probe | `src/cmds/knowledge.rs:256` — empty state modeled as `ok:false` |
| 2 | Help-read overhead + jargon leak | ~600 | `turu append --help` repeatedly; help opens with *"Clap-derivable args struct for --json/--human"* | upstream: `genesis-vibes-0.17.0/src/guide/format.rs:19` |
| 3 | Invented subcommands | ~55 | `remember`×21, `note`×17, `snap`×16, `add`, `search`, `record` | no aliases; REPLy.jl repeated the same wrong name across 3 days (no skill pack there) |
| 4 | Scope-vocabulary confusion | ~12 | `resolve whisper` / `session` / `ledger` / `main` / repo-key paths / free text as scope | `src/workspace/scope.rs:39`; `recall` accepts `all`, `resolve` doesn't |
| 5 | clap usage failures | 99 | `recall --digest` w/o SCOPE, `--text "-…"` parsed as flag, `--scope` flag (×9), multiline positional | dash-leading text + "scope" read as a flag |
| 6 | `supersedes target not found` | ~10 (6 projects) | bd id `0922887`, literal `none`, stale sha twice in renzi | `src/workspace/scope.rs:242`; default recall hides superseded → agents quote stale/foreign IDs |
| 7 | `invalid topic` | 3 | `"kaya evaluation and p1 record refresh"`, `"#ship"` | `src/workspace/scope.rs:146` — validates *after* the agent composed the whole note |
| 8 | Config portability | 2 | group `founders` undefined in sandboxed `$HOME` | group defs live in `$HOME/.config/whisper/config.toml` only |

## The silent friction (bigger than the errors)

**Bypass writes break the format contract.** 97 hand-writes: `cat >> ~/.whisper/rules.md`, `mkdir -p` + `cat >> .whisper/branches/main/notes.md` — agents skip `turu init`/`turu append` because a heredoc is one step and they can't recall the scope word. Consequence visible in transcripts: `turu doctor` reporting `turu.entry-format warn` (×6), `turu.private-leaks warn` (×4) — malformed entries that ranking/distill can't parse.

**Envelope purity is fine — agents break it.** Live check: `turu resolve bogus-scope --json` → stdout is pure JSON, human line on stderr. The one confirmed downstream breakage (`dulce-de-leche` Dec 14, `json.load` crash) was the agent's own `2>&1 | python3 -c json.load`. Same for `| head -N` envelope truncation. Agent-side hazard, worth a docs line, not a bug.

**Retries are rare but dumb.** omp: 3 sessions with ≥3 failed turu calls; renzi re-ran an identical failing `--supersedes a9e15995051f` twice. pi repeats (`turu append branch` ×10/session) are mostly help re-reads, not fix loops.

**User voice (1 design complaint, omp/alfa Dec 8):** *"the way memory is created (it should be done at query time… every thread should start and at least end with a whisper/turu record)"* — the append-time cost model itself is the user-level friction; consumers write on every handoff and the CLI punishes each write with format/validation traps.

## Recommended fixes, ranked by evidence

1. **Empty recall → `ok:true` with empty `data` + hint** (`knowledge.rs:256`). Removes the #1 error class; empty is a success state for a probe.
2. **Subcommand aliases**: `remember`/`note`/`snap`→`append`, `search`→`recall`, `add`→`append`. Clap `alias` is cheap; kills ~55 failures and the 3-day REPLy.jl loop.
3. **Validate topic before reading stdin** (`scope.rs:146`), and consider auto-slugifying (or accepting quoted) topics — the hint fires after the note is already composed.
4. **Supersede ergonomics** (`scope.rs:242`): suggest actual in-scope IDs on miss (e.g. list latest 3 entry IDs in the hint); error message already points to `--include-superseded` but agents pass bd IDs and `none` — surface *what a valid ID looks like*.
5. **Upstream genesis-vibes**: replace the `format.rs:19`/`verbosity.rs:91` doc comments (they render at the top of every `--help` for every genesis CLI) or `#[doc(hidden)]` the flatten structs.
6. **`resolve` should accept `all`** for symmetry with `recall` (`scope.rs:39`).
7. **Docs/skill pack**: one line "never `2>&1` the `--json` envelope"; ensure the skill pack ships to repos where turu is routed (REPLy.jl had nothing installed).
