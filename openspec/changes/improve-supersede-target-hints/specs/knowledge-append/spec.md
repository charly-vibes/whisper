# knowledge-append Delta — improve-supersede-target-hints

## ADDED Requirements

### Requirement: Supersede failures surface in-scope targets

WHEN `turu append --supersedes <id>` finds no matching entry in the target scope, the error hint SHALL list up to 3 latest non-superseded entry ids from that scope (id with topic and date) and SHALL state that the target is an entry id from `turu recall <scope> --json`, not a bd ticket id.

#### Scenario: Live candidates listed on miss

- **WHEN** the branch scope holds entries `e1` (latest) and `e2`, and append runs with `--supersedes deadbeef`
- **THEN** the command fails with `supersedes target not found in this scope: deadbeef`
- **AND** the envelope hint contains `e1` and `e2` with their topics and dates

#### Scenario: Only superseded matches

- **WHEN** every entry in the scope is superseded
- **THEN** the hint names `turu recall <scope> --include-superseded`

#### Scenario: Empty scope

- **WHEN** the target scope file does not exist or holds no entries
- **THEN** the hint says the scope is empty and suggests `turu init` or a first append

#### Scenario: Machine contract preserved

- **WHEN** the miss occurs under `--json`
- **THEN** stdout is a standard error envelope whose `hints[]` carries the dynamic hint
