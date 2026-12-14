//! Purpose: map clap parse errors onto turu's error contract.
//!
//! Responsibilities: audit-sourced synonym table (`SYNONYMS`), InvalidSubcommand
//! tip extraction, and message/hint extraction for envelope emission under `--json`.
//!
//! Rationale: error-time suggestions teach canonical names without aliases or
//! longer `--help`; entries are sourced from the 2026-12 audit corpus of
//! observed agent misses (speculative entries are excluded — they teach wrong habits).

use clap::error::{ContextKind, ContextValue, ErrorKind};

/// Semantic synonyms observed in the audit corpus, mapped to canonical verbs.
///
/// Add an entry only when a real invocation corpus shows the miss.
pub(crate) const SYNONYMS: &[(&str, &str)] = &[
    ("remember", "append"),
    ("note", "append"),
    ("snap", "append"),
    ("record", "append"),
    ("write", "append"),
    ("add", "append"),
    ("search", "recall"),
    ("find", "recall"),
    ("list", "recall"),
    ("config", "status"),
    ("exists", "resolve"),
];

/// Canonical verb for an observed synonym miss, if any.
pub(crate) fn suggestion_for(verb: &str) -> Option<&'static str> {
    SYNONYMS
        .iter()
        .find(|(syn, _)| *syn == verb)
        .map(|(_, canonical)| *canonical)
}

/// `did you mean 'turu <canonical>'?` for an InvalidSubcommand error whose
/// verb is in the table; `None` keeps clap's generic guidance (no fabricated
/// suggestion for unmapped guesses).
pub(crate) fn invalid_subcommand_tip(err: &clap::Error) -> Option<String> {
    if err.kind() != ErrorKind::InvalidSubcommand {
        return None;
    }
    match err.get(ContextKind::InvalidSubcommand) {
        Some(ContextValue::String(verb)) => {
            suggestion_for(verb).map(|canonical| format!("did you mean 'turu {canonical}'?"))
        }
        _ => None,
    }
}

/// Human-readable message for an envelope-wrapped parse error: clap's
/// rendered error, trimmed of trailing whitespace.
pub(crate) fn error_message(err: &clap::Error) -> String {
    err.to_string().trim_end().to_string()
}

/// Hint for the error envelope: the synonym tip when one fires, otherwise
/// clap's usage line for missing-argument / unexpected-argument errors.
pub(crate) fn hint_for(err: &clap::Error) -> Option<String> {
    if let Some(tip) = invalid_subcommand_tip(err) {
        return Some(tip);
    }
    match err.get(ContextKind::Usage) {
        Some(ContextValue::StyledStr(usage)) => Some(usage.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use genesis::guide::{Output, OutputFormat, Verbosity};

    fn must_err(result: Result<crate::Cli, clap::Error>) -> clap::Error {
        match result {
            Err(e) => e,
            Ok(_) => panic!("parse must fail"),
        }
    }

    #[test]
    fn every_table_entry_maps() {
        for (syn, canonical) in SYNONYMS {
            let err = must_err(crate::Cli::try_parse_from(["turu", syn]));
            assert_eq!(err.kind(), ErrorKind::InvalidSubcommand, "verb {syn}");
            assert_eq!(
                invalid_subcommand_tip(&err),
                Some(format!("did you mean 'turu {canonical}'?")),
                "verb {syn}"
            );
        }
    }

    #[test]
    fn unmapped_miss_keeps_generic_path() {
        let err = must_err(crate::Cli::try_parse_from(["turu", "zzz"]));
        assert_eq!(err.kind(), ErrorKind::InvalidSubcommand);
        assert_eq!(invalid_subcommand_tip(&err), None);
        assert_eq!(suggestion_for("zzz"), None);
    }

    /// Display requests pass through raw: neither may trigger a tip or an envelope hint.
    #[test]
    fn display_requests_pass_through() {
        let help = must_err(crate::Cli::try_parse_from(["turu", "--help"]));
        assert_eq!(help.kind(), ErrorKind::DisplayHelp);
        let version = must_err(crate::Cli::try_parse_from(["turu", "--version"]));
        assert_eq!(version.kind(), ErrorKind::DisplayVersion);
        assert_eq!(invalid_subcommand_tip(&help), None);
        assert_eq!(invalid_subcommand_tip(&version), None);
    }

    #[test]
    fn json_flag_does_not_deflect_invalid_subcommand() {
        let err = must_err(crate::Cli::try_parse_from(["turu", "remember", "--json"]));
        assert_eq!(err.kind(), ErrorKind::InvalidSubcommand);
        assert_eq!(
            invalid_subcommand_tip(&err),
            Some("did you mean 'turu append'?".to_string())
        );
    }

    /// Usage errors emit the genesis error envelope: stdout is pure JSON, the
    /// human error line goes to stderr even in json mode (verified live).
    #[test]
    fn usage_error_maps_to_error_envelope() {
        let err = must_err(crate::Cli::try_parse_from(["turu", "recall", "--digest"]));
        assert_eq!(err.kind(), ErrorKind::MissingRequiredArgument);

        let mut out = Output::<String>::failure(error_message(&err));
        if let Some(hint) = hint_for(&err) {
            out = out.with_next_step(hint);
        }
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        out.emit(
            whisper::CLI_VERSION,
            OutputFormat::Json,
            Verbosity::Normal,
            &mut stdout,
            &mut stderr,
        )
        .unwrap_or_else(|e| panic!("emit must succeed: {e}"));
        assert!(!stderr.is_empty(), "human error line goes to stderr");
        let value: serde_json::Value =
            serde_json::from_slice(&stdout).expect("stdout must parse as JSON");
        assert_eq!(value["ok"], serde_json::Value::Bool(false));
        let hints = value["hints"].as_array().expect("hints must be present");
        assert!(!hints.is_empty(), "usage requirement must land in hints[]");
    }
}
