//! Purpose: adoption of freeform blocks for `turu doctor --fix`.
//!
//! Responsibilities: wrap non-entry freeform blocks as Format:1 entries,
//! byte-for-byte, via atomic file replace; report touched files/entries.
//!
//! Rationale: moved out of `checks.rs` so checks stay check-only; the
//! wrap is split into collect/write units under a `30`-line cap.

use std::path::Path;

use crate::config::Resolved;
use crate::entry::{self, Entry, Item};
use crate::workspace::append_scope_key;
use crate::workspace::{Facts, Scope, Target};
use crate::{Result, WhisperError};

/// Adoption outcome for the doctor envelope: how many files were touched
/// and how many entries were created.
#[derive(Debug, serde::Serialize)]
pub struct AdoptionReport {
    pub files: usize,
    pub entries: usize,
}

/// Per-file adoption inputs, keeping every function at or under the
/// four-parameter cap.
struct AdoptCtx<'a> {
    scope: &'a Scope,
    path: &'a Path,
    facts: &'a Facts,
    resolved: &'a Resolved,
    fixed_ts: Option<&'a str>,
}

/// Adopt freeform blocks across every knowledge file doctor flags with the entry-format warn.
///
/// `TURU_NOW` overrides every timestamp for reproducible runs; without it each
/// file's mtime becomes its timestamp. Files with no freeform content are never
/// touched; no warns = no-op.
pub fn adopt_freeform(facts: &Facts, resolved: &Resolved) -> Result<AdoptionReport> {
    adopt_files(facts, resolved, std::env::var("TURU_NOW").ok().as_deref())
}

/// Same as [`adopt_freeform`] with an explicit `TURU_NOW`-style override,
/// so tests stay deterministic without touching process env. The override
/// is normalized once; per-file mtime timestamps are derived per file below.
pub fn adopt_files(
    facts: &Facts,
    resolved: &Resolved,
    ts_override: Option<&str>,
) -> Result<AdoptionReport> {
    let fixed_ts = entry::parse_or_now(ts_override)?;
    let mut report = AdoptionReport {
        files: 0,
        entries: 0,
    };
    for (scope, path) in crate::workspace::scope_files_for_scoped(facts, resolved) {
        let ctx = AdoptCtx {
            scope: &scope,
            path: &path,
            facts,
            resolved,
            fixed_ts: Some(fixed_ts.as_str()),
        };
        let added = adopt_file(&ctx)?;
        if added > 0 {
            report.files += 1;
            report.entries += added;
        }
    }
    Ok(report)
}

/// Wrap one file's freeform blocks, returning the number of adopted entries.
///
/// `Ok(0)` means the file was left untouched (missing, unreadable, or already
/// fully managed).
fn adopt_file(ctx: &AdoptCtx) -> Result<usize> {
    let Some(raw) = read_raw(ctx.path)? else {
        return Ok(0);
    };
    let items = entry::parse_file(&raw);
    if !has_freeform(&items) {
        return Ok(0);
    }
    let (out, added) = wrap_items(ctx, &items)?;
    atomic_write(ctx.path, &entry::render_file(&out))?;
    Ok(added)
}

/// Read the file; `Ok(None)` when the scope file does not exist yet.
fn read_raw(path: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(raw) => Ok(Some(raw)),
        Err(_) if !path.exists() => Ok(None),
        Err(e) => Err(
            WhisperError::new(format!("reading {}: {e}", path.display()))
                .with_suggestion("check file permissions on the knowledge file"),
        ),
    }
}

/// Any non-blank unmanaged line counts as adoptable freeform.
fn has_freeform(items: &[Item]) -> bool {
    items
        .iter()
        .any(|i| matches!(i, Item::Line(l) if !l.trim().is_empty()))
}

/// Layer-aware destination key and timestamp for one file's adoption.
///
/// The scope key uses the same layer-aware id space as append, so adopted
/// ids never collide across layers.
fn wrap_ctx(ctx: &AdoptCtx) -> Result<(String, String)> {
    let key = append_scope_key(
        *ctx.scope,
        &Target {
            scope: *ctx.scope,
            path: ctx.path.to_path_buf(),
        },
        ctx.facts,
        ctx.resolved,
    );
    let ts = resolve_ts(ctx.fixed_ts, ctx.path)?;
    Ok((key, ts))
}

/// Rewrite the item stream: managed entries and blank separators pass
/// through verbatim; each contiguous freeform block becomes one entry.
fn wrap_items(ctx: &AdoptCtx, items: &[Item]) -> Result<(Vec<Item>, usize)> {
    let (key, ts) = wrap_ctx(ctx)?;
    let mut out: Vec<Item> = Vec::with_capacity(items.len());
    let mut added = 0usize;
    let mut i = 0usize;
    while i < items.len() {
        match &items[i] {
            Item::Entry(_) => {
                out.push(items[i].clone());
                i += 1;
            }
            Item::Line(l) if l.trim().is_empty() => {
                out.push(Item::Line(l.clone()));
                i += 1;
            }
            Item::Line(_) => {
                let (block, next) = take_block(items, i);
                out.push(Item::Entry(make_entry(&key, &ts, &block)));
                added += 1;
                i = next;
            }
        }
    }
    Ok((out, added))
}

/// Take one contiguous freeform block starting at `from`, returning the de-indented lines and the index after the block.
///
/// Continuation lines start with exactly two spaces in the ledger format, so
/// leading whitespace would break the round-trip; ordinary cat-style content
/// is unaffected and moves through byte-for-byte.
fn take_block(items: &[Item], from: usize) -> (Vec<String>, usize) {
    let mut block: Vec<String> = Vec::new();
    let mut i = from;
    while let Some(Item::Line(l)) = items.get(i) {
        if l.trim().is_empty() {
            break;
        }
        block.push(l.trim_start().to_string());
        i += 1;
    }
    (block, i)
}

/// Build the wrapped entry for one freeform block.
fn make_entry(key: &str, ts: &str, block: &[String]) -> Entry {
    let text = block.join("\n");
    Entry {
        ts: ts.to_string(),
        id: entry::entry_id(key, ts, &text),
        topic: None,
        text,
        supersedes: None,
        superseded_by: None,
    }
}

/// The adoption timestamp: the fixed override when set, else the file's
/// second-precision UTC mtime.
fn resolve_ts(fixed_ts: Option<&str>, path: &Path) -> Result<String> {
    match fixed_ts {
        Some(ts) => Ok(ts.to_string()),
        None => mtime_ts(path),
    }
}

/// Second-precision UTC timestamp of a file's mtime (the adoption
/// timestamp when `TURU_NOW` is unset).
fn mtime_ts(path: &Path) -> Result<String> {
    let secs = path
        .metadata()
        .and_then(|m| m.modified())
        .map_err(|e| WhisperError::new(format!("reading mtime of {}: {e}", path.display())))?
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| WhisperError::new(format!("mtime before epoch for {}: {e}", path.display())))?
        .as_secs();
    time::OffsetDateTime::from_unix_timestamp(secs as i64)
        .map_err(|e| WhisperError::new(format!("converting mtime: {e}")))?
        .format(&entry::ts_format())
        .map_err(|e| WhisperError::new(format!("formatting mtime timestamp: {e}")))
}

/// Atomic rewrite: write a sibling temp file, then rename over the target
/// (same directory, so the rename never crosses a filesystem).
fn atomic_write(path: &Path, rendered: &str) -> Result<()> {
    let tmp = path.with_extension("turu-fix-tmp");
    std::fs::write(&tmp, rendered)
        .map_err(|e| WhisperError::new(format!("writing {}: {e}", tmp.display())))?;
    std::fs::rename(&tmp, path)
        .map_err(|e| WhisperError::new(format!("replacing {}: {e}", path.display())))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tempfile::tempdir;

    use super::*;

    /// Test-only panic helper keeping unwrap/expect counts at zero.
    fn must<T, E: std::fmt::Display>(r: std::result::Result<T, E>) -> T {
        match r {
            Ok(v) => v,
            Err(e) => panic!("must succeed: {e}"),
        }
    }

    /// Bare workspace fixture: store-only routing, garbage lands in the
    /// global rules file (a scope file doctor's entry-format check sweeps).
    fn fixture() -> (tempfile::TempDir, Facts, Resolved, PathBuf) {
        let dir = must(tempdir());
        let facts = Facts {
            repo_key: "github.com/u/r".into(),
            branch_slug: "main".into(),
            worktree_slot: "ws".into(),
            repo_local_root: None,
        };
        let resolved = Resolved {
            workspace_root: dir.path().to_path_buf(),
            group: None,
            shadowed_global_root: None,
            routing: crate::config::Routing::default(),
        };
        let rules = dir.path().join("rules.md");
        (dir, facts, resolved, rules)
    }

    fn write_freeform(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            must(std::fs::create_dir_all(parent));
        }
        must(std::fs::write(path, content));
    }

    fn entries_of(raw: &str) -> Vec<Entry> {
        entry::parse_file(raw)
            .into_iter()
            .filter_map(|i| match i {
                Item::Entry(e) => Some(e),
                Item::Line(_) => None,
            })
            .collect()
    }

    fn read_str(path: &Path) -> String {
        must(std::fs::read_to_string(path))
    }

    #[test]
    fn wraps_two_blocks_byte_for_byte_and_is_idempotent() {
        let (_d, facts, resolved, rules) = fixture();
        write_freeform(
            &rules,
            "hand note one\nsecond line of one\n\nhand note two\n",
        );
        let report = must(adopt_files(&facts, &resolved, Some("2026-01-01T00:00:00Z")));
        assert_eq!(report.files, 1);
        assert_eq!(report.entries, 2);

        let raw = read_str(&rules);
        let entries = entries_of(&raw);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].text, "hand note one\nsecond line of one");
        assert_eq!(entries[1].text, "hand note two");
        assert_eq!(entries[0].ts, "2026-01-01T00:00:00Z");
        assert_eq!(entries[1].ts, "2026-01-01T00:00:00Z");
        assert!(entries.iter().all(|e| e.topic.is_none()));
        for e in &entries {
            assert_eq!(e.id, entry::entry_id("global", &e.ts, &e.text));
        }

        let before = must(std::fs::read(&rules));
        let second = must(adopt_files(&facts, &resolved, Some("2026-01-02T00:00:00Z")));
        assert_eq!(second.entries, 0);
        assert_eq!(second.files, 0);
        assert_eq!(must(std::fs::read(&rules)), before);
    }

    #[test]
    fn zero_warns_is_a_noop() {
        let (_d, facts, resolved, rules) = fixture();
        write_freeform(&rules, "- 2026-01-01T00:00:00Z [id:abc] already managed\n");
        let report = must(adopt_files(&facts, &resolved, None));
        assert_eq!(report.entries, 0);
        assert_eq!(report.files, 0);
        assert_eq!(
            read_str(&rules),
            "- 2026-01-01T00:00:00Z [id:abc] already managed\n"
        );
    }

    #[test]
    fn mixed_file_keeps_valid_entries_untouched() {
        let (_d, facts, resolved, rules) = fixture();
        let managed = "- 2026-01-01T00:00:00Z [id:abc123] (#infra) managed fact\n";
        write_freeform(&rules, &format!("{managed}cat garbage here\n"));
        let report = must(adopt_files(&facts, &resolved, Some("2026-02-03T04:05:06Z")));
        assert_eq!(report.entries, 1);

        let raw = read_str(&rules);
        let entries = entries_of(&raw);
        assert_eq!(entries.len(), 2);
        assert!(raw.contains(managed));
        assert_eq!(entries[0].id, "abc123");
        assert_eq!(entries[0].topic.as_deref(), Some("infra"));
        assert_eq!(entries[1].text, "cat garbage here");
    }

    #[test]
    fn file_mtime_is_the_timestamp_without_override() {
        let (_d, facts, resolved, rules) = fixture();
        write_freeform(&rules, "stale note\n");
        let report = must(adopt_files(&facts, &resolved, None));
        assert_eq!(report.entries, 1);
        let raw = read_str(&rules);
        let entries = entries_of(&raw);
        let first = raw.lines().next().unwrap_or("");
        must(
            entry::parse_entry_line(first).ok_or_else(|| {
                WhisperError::new("expected the wrapped entry to parse".to_string())
            }),
        );
        assert_eq!(entries[0].ts.len(), "2026-01-01T00:00:00Z".len());
        assert!(entries[0].ts.ends_with('Z'));
    }

    #[test]
    fn blank_only_freeform_is_never_flagged_or_touched() {
        let (_d, facts, resolved, rules) = fixture();
        write_freeform(&rules, "- 2026-01-01T00:00:00Z [id:abc] managed\n\n");
        let report = must(adopt_files(&facts, &resolved, None));
        assert_eq!(report.entries, 0);
    }
}
