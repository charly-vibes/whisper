//! Supersede-miss hinting for scope appends.
//!
//! Responsibilities: pure builders for the recovery hint emitted when a
//! `supersedes` target id is unknown or already superseded.
//!
//! Rationale: kept IO-free and split from the ledger writer so scope.rs
//! stays focused on append mechanics and the hint stays trivially testable.

use crate::entry::{Entry, Item};

fn entries_of(items: &[Item]) -> Vec<&Entry> {
    items
        .iter()
        .filter_map(|i| match i {
            Item::Entry(e) => Some(e),
            Item::Line(_) => None,
        })
        .collect()
}

/// Static fallbacks: entry-less scopes degrade to setup text instead of
/// panicking, and all-superseded scopes name the recovery command.
fn static_hint(entries: &[&Entry]) -> Option<String> {
    if entries.is_empty() {
        return Some(
            "scope has no entries yet — run `turu init` or make the first append".to_string(),
        );
    }
    if entries.iter().all(|e| e.superseded_by.is_some()) {
        return Some("turu recall <scope> --include-superseded to list entry ids".to_string());
    }
    None
}

/// Up to 3 latest live (non-superseded) entry ids, newest first, each with
/// topic and date, joined for the hint sentence.
fn live_entries_sentence(entries: &[&Entry]) -> String {
    entries
        .iter()
        .rev()
        .filter(|e| e.superseded_by.is_none())
        .take(3)
        .map(|e| supersede_candidate(e))
        .collect::<Vec<_>>()
        .join(", ")
}

/// When the requested id matches only superseded entries, name the reason
/// and the command that lists them.
fn superseded_note(entries: &[&Entry], sup: &str) -> Option<String> {
    if entries
        .iter()
        .any(|e| e.id == sup && e.superseded_by.is_some())
    {
        return Some(format!(
            "; {sup} is already superseded — `turu recall <scope> --include-superseded` lists superseded entries"
        ));
    }
    None
}

/// Pure hint builder for a supersedes miss (no IO — the scope's parsed items are already in hand).
///
/// States the id shape and lists up to 3 latest live (non-superseded) entry
/// ids, newest first, each with topic and date. When the requested id matches
/// only superseded entries, the recovery command is named; entry-less scopes
/// (missing/empty file, or cat >> bypasses that parse to no entries) degrade
/// to static text instead of panicking.
pub(crate) fn supersede_miss_hint(items: &[Item], sup: &str) -> String {
    let entries = entries_of(items);
    if let Some(hint) = static_hint(&entries) {
        return hint;
    }
    let mut hint = format!(
        "use an entry id (sha2; from `turu recall <scope> --json`) — not a bd ticket id; live entries in this scope (latest first): {}",
        live_entries_sentence(&entries)
    );
    if let Some(note) = superseded_note(&entries, sup) {
        hint.push_str(&note);
    }
    hint
}

/// One hint candidate: `<id> (#topic, <date>)`, or `<id> (<date>)` when the entry carries no topic.
///
/// Date is the leading ten chars of the RFC3339 ts.
fn supersede_candidate(e: &Entry) -> String {
    let date = e.ts.get(..10).unwrap_or(&e.ts);
    match &e.topic {
        Some(topic) => format!("{} (#{topic}, {date})", e.id),
        None => format!("{} ({date})", e.id),
    }
}

#[cfg(test)]
mod tests {
    use super::super::scope::mark_superseded;
    use super::*;

    /// Realistic sha2-shaped entry id (entry ids are 64 hex chars).
    fn mk_id(seed: u64) -> String {
        format!("{seed:064x}")
    }

    fn mk_entry(id: &str, ts: &str, topic: Option<&str>, superseded_by: Option<&str>) -> Item {
        Item::Entry(Entry {
            ts: ts.to_string(),
            id: id.to_string(),
            topic: topic.map(str::to_string),
            text: format!("entry body for {id}"),
            supersedes: None,
            superseded_by: superseded_by.map(str::to_string),
        })
    }

    /// Four live entries: the fixtures and the miss target shared by the
    /// miss-hint tests below.
    fn four_live_items() -> (Vec<Item>, String) {
        let ids: Vec<String> = (1u64..=4).map(mk_id).collect();
        let items = vec![
            mk_entry(&ids[0], "2026-01-01T00:00:00Z", Some("infra"), None),
            mk_entry(&ids[1], "2026-01-02T00:00:00Z", None, None),
            mk_entry(&ids[2], "2026-01-03T00:00:00Z", Some("deploy"), None),
            mk_entry(&ids[3], "2026-01-04T00:00:00Z", Some("infra"), None),
        ];
        (items, mk_id(9))
    }

    #[test]
    fn miss_lists_the_three_latest_live_ids_newest_first() {
        let (mut items, miss) = four_live_items();
        let err = mark_superseded(&mut items, &miss, "new").unwrap_err();
        assert_eq!(
            err.message,
            format!("supersedes target not found in this scope: {miss}")
        );
        let hint = err.suggestion.unwrap_or_default();
        assert!(hint.contains("entry id"), "id shape missing: {hint}");
        assert!(
            hint.contains("not a bd ticket id"),
            "id shape missing: {hint}"
        );
        let p4 = hint.find(&mk_id(4)).expect("newest id in hint");
        let p3 = hint.find(&mk_id(3)).expect("2nd-newest id in hint");
        let p2 = hint.find(&mk_id(2)).expect("3rd-newest id in hint");
        assert!(p4 < p3 && p3 < p2, "not newest-first: {hint}");
        assert!(!hint.contains(&mk_id(1)), "4th id listed: {hint}");
    }

    /// The recovery command is only named when it is actually true.
    #[test]
    fn miss_hint_carries_topic_dates_but_no_stale_recovery_command() {
        let (mut items, miss) = four_live_items();
        let hint = mark_superseded(&mut items, &miss, "new")
            .unwrap_err()
            .suggestion
            .unwrap_or_default();
        assert!(
            hint.contains("#deploy, 2026-01-03"),
            "topic+date missing: {hint}"
        );
        assert!(
            hint.contains("2026-01-02"),
            "date missing for topicless entry: {hint}"
        );
        assert!(!hint.contains("--include-superseded"), "stale hint: {hint}");
    }

    #[test]
    fn miss_with_one_live_id_lists_only_that_id() {
        let dead = mk_id(1);
        let live = mk_id(2);
        let mut items = vec![
            mk_entry(&dead, "2026-01-01T00:00:00Z", None, Some(mk_id(3).as_str())),
            mk_entry(&live, "2026-01-02T00:00:00Z", Some("infra"), None),
        ];
        let err = mark_superseded(&mut items, &mk_id(9), "new").unwrap_err();
        let hint = err.suggestion.unwrap_or_default();
        assert!(hint.contains(&live), "live id missing: {hint}");
        assert!(
            !hint.contains(&dead),
            "superseded id listed as live: {hint}"
        );
        assert!(
            hint.contains("entry id") && hint.contains("not a bd ticket id"),
            "{hint}"
        );
    }

    #[test]
    fn miss_in_an_entry_less_scope_says_so_without_fabricating_ids() {
        let miss = mk_id(9);
        for mut items in [
            Vec::<Item>::new(),
            vec![Item::Line("freeform cat >> text".to_string())],
        ] {
            let err = mark_superseded(&mut items, &miss, "new").unwrap_err();
            let hint = err.suggestion.unwrap_or_default();
            assert!(hint.contains("no entries"), "{hint}");
            assert!(hint.contains("turu init"), "{hint}");
            assert!(!hint.contains(&miss), "fabricated id: {hint}");
        }
    }

    #[test]
    fn miss_with_only_superseded_entries_names_include_superseded() {
        let dead = mk_id(1);
        let mut items = vec![mk_entry(
            &dead,
            "2026-01-01T00:00:00Z",
            None,
            Some(mk_id(2).as_str()),
        )];
        let err = mark_superseded(&mut items, &mk_id(9), "new").unwrap_err();
        let hint = err.suggestion.unwrap_or_default();
        assert!(hint.contains("--include-superseded"), "{hint}");
        assert!(!hint.contains(&dead), "dead id listed as live: {hint}");
    }

    /// The miss path names the recovery hint and leaves the ledger untouched.
    #[test]
    fn already_superseded_target_gets_the_same_dynamic_hint() {
        let dead = mk_id(1);
        let live = mk_id(2);
        let mut items = vec![
            mk_entry(&dead, "2026-01-01T00:00:00Z", None, Some(mk_id(3).as_str())),
            mk_entry(&live, "2026-01-02T00:00:00Z", None, None),
        ];
        let err = mark_superseded(&mut items, &dead, "new").unwrap_err();
        assert_eq!(
            err.message,
            format!("supersedes target not found in this scope: {dead}")
        );
        assert_stale_target_hint(err.suggestion.unwrap_or_default(), &dead, &live);
        match &items[0] {
            Item::Entry(e) => assert_eq!(e.superseded_by.as_deref(), Some(mk_id(3).as_str())),
            Item::Line(_) => panic!("entry vanished"),
        }
    }

    /// Same dynamic hint as any miss: the live ids are offered, plus the
    /// reason this target is dead and where to see it.
    fn assert_stale_target_hint(hint: String, dead: &str, live: &str) {
        assert!(hint.contains(live), "live id missing: {hint}");
        assert!(
            hint.contains("entry id") && hint.contains("not a bd ticket id"),
            "{hint}"
        );
        assert!(hint.contains(dead), "stale target not named: {hint}");
        assert!(hint.contains("--include-superseded"), "{hint}");
    }

    #[test]
    fn valid_hit_marks_only_the_target() {
        let target = mk_id(1);
        let other = mk_id(2);
        let mut items = vec![
            mk_entry(&target, "2026-01-01T00:00:00Z", Some("infra"), None),
            mk_entry(&other, "2026-01-02T00:00:00Z", None, None),
        ];
        mark_superseded(&mut items, &target, "new").unwrap();
        match &items[0] {
            Item::Entry(e) => assert_eq!(e.superseded_by.as_deref(), Some("new")),
            Item::Line(_) => panic!("target vanished"),
        }
        match &items[1] {
            Item::Entry(e) => assert_eq!(e.superseded_by, None),
            Item::Line(_) => panic!("unrelated entry vanished"),
        }
    }
}
