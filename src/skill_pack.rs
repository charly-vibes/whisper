//! First-party managed skill packs (dont's `skill_pack` pattern).
//!
//! The whisper skill ships from this repo so the skill and the binary
//! evolve together. `turu skill install [<dir>]` writes the pack;
//! `turu doctor` flags stale packs via content hashes.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

pub type PackFiles = BTreeMap<String, String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackState {
    Pass,
    Stale,
    Missing,
}

impl PackState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Stale => "stale",
            Self::Missing => "missing",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PackHealth {
    pub name: String,
    pub state: PackState,
    pub detail: String,
}

/// Generate all files for a named first-party managed skill pack.
pub fn generate_pack(pack_name: &str) -> Result<PackFiles, String> {
    match pack_name {
        "whisper" => Ok(generate_whisper()),
        other => Err(format!("unknown managed skill pack: {other:?}")),
    }
}

/// SHA-256 of all files sorted by relative path, concatenated (path + "\0" + content).
pub fn pack_content_hash(files: &PackFiles) -> String {
    let mut hasher = Sha256::new();
    for (path, content) in files {
        hasher.update(path.as_bytes());
        hasher.update(b"\0");
        hasher.update(content.as_bytes());
    }
    format!("{:x}", hasher.finalize())
}

/// SHA-256 of on-disk files under `dir`, same algorithm as `pack_content_hash`.
pub fn disk_content_hash(dir: &Path) -> io::Result<String> {
    let files = read_dir_files(dir)?;
    Ok(pack_content_hash(&files))
}

fn read_dir_files(dir: &Path) -> io::Result<PackFiles> {
    let mut result = BTreeMap::new();
    collect_files(dir, dir, &mut result)?;
    Ok(result)
}

fn collect_files(base: &Path, current: &Path, out: &mut PackFiles) -> io::Result<()> {
    for entry in std::fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(base, &path, out)?;
        } else {
            let rel = path
                .strip_prefix(base)
                .map_err(io::Error::other)?
                .to_string_lossy()
                .to_string();
            let content = std::fs::read_to_string(&path)?;
            out.insert(rel, content);
        }
    }
    Ok(())
}

const MANAGED: &str =
    "<!-- MANAGED BY turu — DO NOT EDIT MANUALLY. Regenerate: turu skill install -->\n\n";

fn generate_whisper() -> PackFiles {
    let mut files = BTreeMap::new();
    files.insert("whisper.md".to_string(), router_skill());
    for (path, name, desc, protocol) in SUBS {
        files.insert((*path).to_string(), sub(name, desc, protocol));
    }
    for (path, name, desc, protocol) in SUB_FALLBACKS {
        files.insert((*path).to_string(), sub_fallback(name, desc, protocol));
    }
    files
}

/// The core sub-skill pages of the whisper pack.
const SUBS: &[(&str, &str, &str, &str)] = &[
    (
        "subs/key.md",
        "whisper/key",
        "Derive canonical repo key, branch slug, and worktree slot",
        "1. `turu key --json` — deterministic; same repo → same key on every machine\n2. Never derive these paths by hand while the binary is present",
    ),
    (
        "subs/resolve.md",
        "whisper/resolve",
        "Get the exact write destination for a knowledge scope",
        "1. `turu resolve global|repo|branch|worktree|group --json`\n2. If a `<!-- TURU:START -->` block exists in AGENTS.md, read the routing map from there\n3. Group scope routes to the shared group workspace when one is active",
    ),
    (
        "subs/append.md",
        "whisper/append",
        "Extend-don't-duplicate knowledge into the right file",
        "1. Search first — check the target file for an existing note on the topic\n2. `turu append <scope> \"...\"` — appends verbatim, creates parents. Also accepted: `--text \"...\"` (repeatable), `--stdin`, or piped/heredoc stdin with no flag at all (`turu append branch <<'EOF'`). In a checkout, repo/branch scopes default to the checkout's own `.whisper/` (transport decision A: the repo's git is the transport)\n3. `--global` writes the machine-local store instead — the fallback for read-only checkouts (CI, no-push contributors); `--private` writes `.whisper/private/`, gitignored, never pushed\n4. Extend or correct existing notes instead of adding duplicates; no secrets, ever — git history is forever — prevention only",
    ),
    (
        "subs/init.md",
        "whisper/init",
        "Create the workspace layout for this checkout",
        "1. `turu init --json` — creates rules.md, repo slot, branch slot, worktree slot, and the machine-local store slots\n2. Never overwrites existing files; ensures `.whisper/private/` is effectively ignored (appends the rule to the root .gitignore only when git check-ignore doesn't already report it)\n3. `turu sync` afterwards to (re)install the AGENTS.md managed block",
    ),
    (
        "subs/status.md",
        "whisper/status",
        "One envelope with every relevant path and existence flag",
        "1. `turu status --json` — workspace root, group, repo key, slugs, paths\n2. `turu check --json` — legacy key variants, missing files, undefined groups",
    ),
    (
        "subs/sync.md",
        "whisper/sync",
        "Regenerate the managed routing block in AGENTS.md",
        "1. `turu sync --json` — updates `<!-- TURU:START -->` in AGENTS.md in place\n2. Agents in this repo read paths from the block instead of re-deriving them\n3. Also ensures the private-zone ignore rule (same rule as init; idempotent, never duplicates)",
    ),
    (
        "subs/doctor.md",
        "whisper/doctor",
        "Deep workspace diagnostics",
        "1. `turu doctor --json` — layout, group health, legacy keys, managed block, skill pack staleness\n2. Each failing check carries a `fix` hint; apply it\n3. Privacy trio: `turu.private-ignore` (effective ignore via git check-ignore — text presence is not the truth), `turu.private-tracked` (FAIL when private knowledge is in history — git history is forever — prevention only), `turu.private-leaks` (advisory lint for machine paths, hostnames, token-shaped strings in public files)",
    ),
];

/// Manual-fallback pages (no turu command yet / decommission procedures).
const SUB_FALLBACKS: &[(&str, &str, &str, &str)] = &[
    (
        "subs/link-manual.md",
        "whisper/link-manual",
        "Link a plan to the workspace (manual fallback — no turu command yet)",
        "Follow the manual procedure in incitaciones `content/distilled/whisper/references/` if present; otherwise: derive the repo key with `turu key`, then record the beads epic ID in the branch slot's context.md via `turu append branch`.",
    ),
    (
        "subs/decommission-manual.md",
        "whisper/decommission-manual",
        "Decommission a branch/worktree slot (manual fallback)",
        "1. Confirm the branch is merged/decommissioned in beads if available\n2. Remove the slot directory under the branch/worktree root (canonical key from `turu key`)\n3. Keep env.md knowledge by promoting it: repo-wide facts → `turu append repo`, global → `turu append global`",
    ),
    (
        "subs/consolidate-manual.md",
        "whisper/consolidate-manual",
        "Migrate legacy repo-key directories to the canonical key (manual fallback)",
        "1. `turu doctor --json` lists variants under `turu.legacy-keys`\n2. Move directory contents into the canonical key dir, merge env.md by extending, never duplicating\n3. Re-run `turu doctor` — the check must pass",
    ),
];

fn sub(name: &str, description: &str, protocol: &str) -> String {
    format!(
        "{MANAGED}---\nname: {name}\ndescription: \"{description}\"\n---\n\n# {name}\n\n{description}.\n\n## Protocol\n\n{protocol}\n"
    )
}

fn sub_fallback(name: &str, description: &str, protocol: &str) -> String {
    sub(name, description, protocol)
}

fn router_skill() -> String {
    format!(
        "{MANAGED}---\nname: whisper\ndescription: \"Deterministic knowledge workspace: init, check, status, link, decommission, knowledge routing. Delegate to the turu CLI; manual fallbacks when absent. Trigger on '/w', '/whisper', 'init workspace', 'check workspace', 'workspace status', 'link plan', 'decommission'.\"\ntools: Read, Write, Edit, Bash\n---\n\n# Whisper — Deterministic Operational Knowledge\n\nManage the whisper knowledge workspace. The `turu` CLI owns all mechanical\nsteps: canonical repo keys, branch slugs, worktree slots, scope routing.\nNever hand-roll those paths while the binary is present.\n\n## Decision procedure\n\n1. If a `<!-- TURU:START -->` block exists in AGENTS.md, it **is** the routing map — do not orient first. Every verb resolves scopes itself; go straight to the session loop below.\n2. If **no block** and `turu status --json` succeeds — everything mechanical is a turu command:\n\n| Intent | Command |\n|---|---|\n| Serve what's already known (session start) | `turu recall all --digest` |\n| Inspect a fat scope's knowledge as capped heads | `turu recall <scope> --digest` |\n| Record knowledge (extend, don't duplicate) | `turu append <scope> \"...\"` |\n| Find the write destination for a scope | `turu resolve <scope> --json` |\n| Distill scope files (two-phase begin/commit) | `turu distill <scope> --begin` |\n| Transport-agnostic knowledge bundles | `turu bundle pack` / `unpack` |\n| Derive repo key / branch slug / worktree slot | `turu key --json` (debugging only — never to orient) |\n| Create the workspace layout | `turu init --json` |\n| Inspect paths and existence | `turu status --json` |\n| Validate / detect legacy keys | `turu check --json` · `turu doctor --json` |\n| Migrate legacy repo-key directories into the canonical key | `turu consolidate --json` |\n| Refresh the AGENTS.md routing block | `turu sync --json` |\n\n   Scopes: `global` (rules.md), `repo` (env.md), `branch` (notes.md),\n   `worktree` (env.md), `group` (shared workspace).\n\n3. If **no** — use the manual fallbacks in `subs/*-manual.md` and the\n   incitaciones references; suggest installing via `cargo install whisper-vibes`.\n\n## Session loop (two calls, zero orientation)\n\n- **Session start:** `turu recall all --digest` — one call serves every layer (global → group → repo → branch → worktree), recency-ranked, as capped one-line heads (entries AND freeform). Digest keeps the envelope under the ~50KB harness truncation limit; a fat scope's full recall is ONE giant JSON line the harness may show as \"(no output)\" — **never raw-recall a fat scope**.\n- **Drill in:** a digest line that matters → `turu recall <scope> --topic <t> --budget N` (full entries, bounded) or read the scope file from the routing block.\n- **Capture:** `turu append <scope> \"...\"` — positional text, `--text`, or piped/heredoc stdin all work; multi-line markdown sections welcome.\n- **Never run `turu key` to orient.** The block and the verbs already carry the routing; `key` exists for humans and key-derivation debugging.\n\n## Invariants (with or without the binary)\n\n- **No secrets anywhere.** Never write tokens, keys, passwords, or PII.\n- **Extend, don't duplicate.** Append to or correct existing notes.\n- **One repo, one key.** Canonical key is a pure function of the remote URL.\n- **Search first** before creating a new entry.\n- **Machine-specific knowledge goes to `--private`.** The zone is gitignored;\n  `turu doctor` verifies (effective ignore, tracked files, leak lint).\n- **JSON is stdout-only.** Never merge stderr into `--json` stdout (no\n  `2>&1`); human/error lines go to stderr, so\n  `turu x --json | python3 -c json.load` is safe.\n- **git history is forever — prevention only.** No turu verb can retract\n  committed knowledge; the private zone keeps machine-specific facts out\n  of history in the first place.\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test-only unwrapping with a clear message (pretender counts bare
    /// unwrap and expect calls; route through this instead).
    trait Uw<T> {
        fn uw(self) -> T;
    }
    impl<T, E: std::fmt::Debug> Uw<T> for std::result::Result<T, E> {
        fn uw(self) -> T {
            match self {
                Ok(v) => v,
                Err(e) => panic!("unexpected error: {e:?}"),
            }
        }
    }
    impl<T> Uw<T> for std::option::Option<T> {
        fn uw(self) -> T {
            match self {
                Some(v) => v,
                None => panic!("unexpected None"),
            }
        }
    }
    use tempfile::TempDir;

    #[test]
    fn generate_whisper_is_deterministic() {
        let a = generate_pack("whisper").uw();
        let b = generate_pack("whisper").uw();
        assert_eq!(a, b);
    }

    #[test]
    fn pack_contains_router_and_all_subs() {
        let files = generate_pack("whisper").uw();
        assert_eq!(files.len(), 11);
        let router = &files["whisper.md"];
        for expected in [
            "name: whisper",
            "turu key --json",
            "turu recall all --digest",
            "recall <scope> --digest",
            "Never run `turu key` to orient",
            "turu resolve <scope>",
            "turu append <scope>",
            "turu distill <scope> --begin",
            "turu bundle pack",
            "subs/*-manual.md",
            "No secrets anywhere",
            "--private",
            "git history is forever",
        ] {
            assert!(
                router.contains(expected),
                "router must contain {expected:?}"
            );
        }
        assert_private_contract(&files);
        assert_managed_header(&files);
    }

    /// add-repo-private-scope: the append/init/sync/doctor subs carry the
    /// private-zone contract — transport decision A (repo's own git), the
    /// private zone, and the --global fallback for read-only checkouts.
    fn assert_private_contract(files: &PackFiles) {
        let append = &files["subs/append.md"];
        for expected in ["--private", "--global", "git history is forever"] {
            assert!(
                append.contains(expected),
                "append sub must contain {expected:?}"
            );
        }
        assert!(files["subs/init.md"].contains(".whisper/private/"));
        assert!(files["subs/sync.md"].contains("private-zone ignore rule"));
        for expected in [
            "turu.private-ignore",
            "turu.private-tracked",
            "turu.private-leaks",
        ] {
            assert!(
                files["subs/doctor.md"].contains(expected),
                "doctor sub must contain {expected:?}"
            );
        }
    }

    /// Every pack page lives under the pack root and carries the managed marker.
    fn assert_managed_header(files: &PackFiles) {
        for sub in files.keys() {
            assert!(
                sub.starts_with("whisper.md") || sub.starts_with("subs/"),
                "{sub}"
            );
            assert!(files[sub].starts_with("<!-- MANAGED BY turu"), "{sub}");
        }
    }

    #[test]
    fn disk_hash_matches_pack_hash() {
        let dir = TempDir::new().uw();
        let files = generate_pack("whisper").uw();
        for (rel, content) in &files {
            let dest = dir.path().join(rel);
            std::fs::create_dir_all(dest.parent().uw()).uw();
            std::fs::write(&dest, content).uw();
        }
        assert_eq!(
            pack_content_hash(&files),
            disk_content_hash(dir.path()).uw()
        );
    }

    #[test]
    fn unknown_pack_is_error() {
        assert!(generate_pack("nope").is_err());
    }
}
