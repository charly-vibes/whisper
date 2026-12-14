# cli-error-guidance Specification

## Purpose

Error-path guidance for the turu CLI: when an agent or human invokes a verb that does not exist, the error names the canonical verb (suggestion at the miss, never an alias), and every parse error honors the genesis envelope contract in `--json` mode — the machine contract has no raw-text holes.

## ADDED Requirements

### Requirement: Unrecognized subcommands suggest the canonical verb

WHEN a subcommand does not match any turu verb, turu SHALL check a data-driven synonym table (entries sourced from observed agent misses) and, on a hit, print `did you mean 'turu <verb>'?` on stderr in human mode and carry the suggestion in the envelope `hints[]` in json mode. Unmapped misses SHALL keep clap's generic guidance and its built-in typo tips. No aliases SHALL be added to the command surface.

#### Scenario: Synonym hit

- **WHEN** `turu remember` runs
- **THEN** stderr contains `did you mean 'turu append'?`

#### Scenario: Synonym hit under json

- **WHEN** `turu remember --json` runs
- **THEN** stdout is a standard error envelope (`ok == false`) whose `hints[]` names `turu append`
- **AND** the exit code is 2

#### Scenario: Unmapped miss stays generic

- **WHEN** `turu zzz` runs
- **THEN** the error is clap's generic unrecognized-subcommand guidance with no fabricated suggestion

### Requirement: Parse errors honor the output envelope

WHEN argument parsing fails (unrecognized subcommand, missing required arguments, unexpected arguments) and `--json` is active, turu SHALL emit the standard error envelope on stdout. `--help` and `--version` SHALL remain raw display output with exit 0 in both modes.

#### Scenario: Usage error parses as envelope

- **WHEN** `turu recall --digest --budget 4000 --json` runs (missing SCOPE)
- **THEN** stdout is a standard error envelope parseable by a strict JSON reader
- **AND** the envelope carries the usage requirement in `hints[]`

#### Scenario: Help stays raw

- **WHEN** `turu append --help` runs
- **THEN** the output is clap's help text, not an envelope, and the exit code is 0
