# knowledge-append Delta — validate-topic-input-early

## ADDED Requirements

### Requirement: Topic validation precedes payload collection

`turu append` SHALL reject an invalid topic key before consuming any payload source (positional text, `--text`, stdin). The rejection message and bare-keys suggestion SHALL be identical to today's (`invalid topic '<t>'` + "topics are bare keys like 'infra' — no whitespace, parens, or '#'"). Topics SHALL NOT be silently normalized or slugified.

#### Scenario: Invalid topic fails before stdin is read

- **WHEN** `turu append repo --topic "#x" --stdin` runs with a never-closing pipe on stdin
- **THEN** the command exits 1 with the invalid-topic envelope within the argument-processing step, without waiting for stdin to close

#### Scenario: Multi-word topic rejected identically

- **WHEN** append runs with `--topic "kaya evaluation and p1 record refresh"` and a `--text` payload
- **THEN** the error message, hint, and exit code are identical to the pre-change behavior

#### Scenario: Valid topics unaffected

- **WHEN** append runs with `--topic infra` (or no topic) and any payload source
- **THEN** the append proceeds exactly as before, including `TURU_NOW` timestamp handling
