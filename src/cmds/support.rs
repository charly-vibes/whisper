//! Shared dispatch helpers: scope naming, write-destination resolution,
//! scope keys, path maps, and text collection.

use std::io::IsTerminal;

use whisper::{WhisperError, config, workspace};

pub(crate) fn scope_name(scope: workspace::Scope) -> &'static str {
    match scope {
        workspace::Scope::Global => "global",
        workspace::Scope::Repo => "repo",
        workspace::Scope::Branch => "branch",
        workspace::Scope::Worktree => "worktree",
        workspace::Scope::Group => "group",
    }
}

/// Destination for write-path verbs (resolve/append): the checkout's
/// repo-local root for `repo`/`branch` (decision A — knowledge travels with
/// the repo's git), unless `--global` selects the machine-local store.
/// `--global` on other scopes is an error (they have a single home).
pub(crate) fn append_target(
    scope: workspace::Scope,
    global: bool,
    private: bool,
    facts: &workspace::Facts,
    resolved: &config::Resolved,
) -> whisper::Result<workspace::Target> {
    if global && private {
        return Err(WhisperError::new(
            "--global and --private are mutually exclusive — one destination per write",
        )
        .with_suggestion(
            "pick the machine-local store (--global) or the checkout's private zone (--private)",
        ));
    }
    if global {
        return global_target(scope, facts, resolved);
    }
    if private {
        return workspace::private_zone_target(scope, facts, resolved);
    }
    workspace::resolve(scope, facts, resolved)
}

/// The `--global` escape-hatch destination: the machine-local store for
/// `repo`/`branch`; an error on other scopes (they have a single home).
fn global_target(
    scope: workspace::Scope,
    facts: &workspace::Facts,
    resolved: &config::Resolved,
) -> whisper::Result<workspace::Target> {
    if !matches!(scope, workspace::Scope::Repo | workspace::Scope::Branch) {
        return Err(
            WhisperError::new("--global applies only to the repo and branch scopes")
                .with_suggestion(format!(
                    "{} always writes to its single home — drop --global",
                    scope_name(scope)
                )),
        );
    }
    if facts.repo_local_root.is_none() {
        return Err(WhisperError::new(
            "--global is redundant outside a git repo — repo/branch already resolve to the store",
        )
        .with_suggestion("drop --global"));
    }
    let checkout = workspace::Facts {
        repo_local_root: None,
        ..facts.clone()
    };
    workspace::resolve(scope, &checkout, resolved)
}

pub(crate) fn paths_for(
    facts: &workspace::Facts,
    resolved: &config::Resolved,
) -> whisper::Result<serde_json::Map<String, serde_json::Value>> {
    Ok([
        workspace::Scope::Global,
        workspace::Scope::Repo,
        workspace::Scope::Branch,
        workspace::Scope::Worktree,
        workspace::Scope::Group,
    ]
    .into_iter()
    .map(|scope| {
        // Group scope may legitimately be inactive; record it as null.
        let value = match workspace::resolve(scope, facts, resolved) {
            Ok(t) => serde_json::json!(t.path),
            Err(_) => serde_json::Value::Null,
        };
        (scope_name(scope).to_string(), value)
    })
    .collect())
}

/// Payload for append, in order of explicitness: --text (repeatable) and the
/// positional text win over stdin; when neither carries text and stdin is not
/// a TTY (piped/redirected), stdin is read automatically so the natural
/// `turu append <scope> <<'EOF'` heredoc form works without --stdin.
///
/// The positional `-` is the stdin marker, exactly like --stdin; passing both
/// is a conflict. `--text -` stays a literal dash — only the positional is
/// special.
pub(crate) fn collect_text(
    text: Option<&str>,
    texts: &[String],
    use_stdin: bool,
) -> whisper::Result<String> {
    let dash_marker = text == Some("-");
    if use_stdin {
        if dash_marker {
            return Err(conflict_err());
        }
        warn_discarded(text, texts);
        return read_stdin();
    }
    if dash_marker {
        warn_discarded(text, texts);
        return read_stdin();
    }
    let mut joined = texts.to_vec();
    if let Some(t) = text {
        joined.push(t.to_owned());
    }
    if !joined.is_empty() {
        return Ok(joined.join("\n"));
    }
    if !std::io::stdin().is_terminal() {
        return read_stdin();
    }
    Ok(String::new())
}

/// Conflicting payload request: `-` and `--stdin` both ask for stdin.
fn conflict_err() -> WhisperError {
    WhisperError::new("conflicting payload sources: positional '-' and --stdin both request stdin")
        .with_suggestion("pass either '-' or --stdin, not both")
}

/// Warn on stderr when explicit payloads are discarded in favor of stdin.
fn warn_discarded(text: Option<&str>, texts: &[String]) {
    let dropped =
        texts.iter().any(|t| !t.is_empty()) || text.is_some_and(|t| !t.is_empty() && t != "-");
    if dropped {
        eprintln!(
            "warning: non-empty --text/positional payloads ignored because stdin was requested"
        );
    }
}

fn read_stdin() -> whisper::Result<String> {
    std::io::read_to_string(std::io::stdin()).map_err(WhisperError::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Unwrap helper keeping the per-file unwrap/expect count within limits.
    fn must_ok(r: whisper::Result<String>) -> String {
        match r {
            Ok(s) => s,
            Err(e) => panic!("collect_text should succeed: {e}"),
        }
    }

    #[test]
    fn explicit_text_still_wins_over_piped_stdin() {
        // Non-TTY stdin in `cargo test`; the explicit payload must win.
        assert_eq!(
            must_ok(collect_text(Some("a"), &["b".into()], false)),
            "b\na"
        );
    }

    #[test]
    fn text_dash_is_literal() {
        assert_eq!(must_ok(collect_text(None, &["-".to_owned()], false)), "-");
    }

    #[test]
    fn dash_with_stdin_conflicts() {
        let err = collect_text(Some("-"), &[], true).unwrap_err();
        assert!(err.to_string().contains("conflict"), "{err}");
    }

    #[test]
    fn stdin_flag_reads_pipe() {
        // The marker routes to stdin whatever cargo test's stdin holds; it
        // must not treat the dash as literal text.
        assert_eq!(must_ok(collect_text(Some("-"), &[], false)), "");
    }

    #[test]
    fn no_source_non_tty_reads_stdin() {
        // cargo test's stdin is never a TTY here, so the empty payload is
        // stdin's (empty) content — never a hang or a fast-fail.
        assert_eq!(must_ok(collect_text(None, &[], false)), "");
    }

    #[test]
    fn dash_marker_beats_other_texts_is_wrong_position() {
        // Only the positional is the marker; --text values are content even
        // when a positional text also exists.
        assert_eq!(
            must_ok(collect_text(Some("body"), &["-".to_owned()], false)),
            "-\nbody"
        );
    }

    #[test]
    fn empty_pipe_with_flag_reads_nothing() {
        assert_eq!(must_ok(collect_text(None, &[], true)), "");
    }
}
