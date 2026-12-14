# knowledge-append Delta — accept-stdin-marker-for-append

## MODIFIED Requirements

### Requirement: Stdin input

`turu append` SHALL accept text from stdin via `--stdin` as an alternative to repeatable `--text`. A positional payload of `-` SHALL be the stdin marker, and when no payload source is given and stdin is piped (not a TTY), append SHALL read stdin automatically. `--text -` SHALL remain a literal dash. Combining `-` with `--stdin` SHALL be an argument error. Append SHALL never block on interactive stdin: a TTY with no payload fails fast.

#### Scenario: Piped input

- **WHEN** text is piped to `turu append repo --stdin`
- **THEN** the piped text is appended exactly as `--text` would append it

#### Scenario: Dash marker

- **WHEN** text is piped to `turu append repo -`
- **THEN** the piped text is appended exactly as `--stdin` would append it

#### Scenario: Piped auto-read

- **WHEN** text is piped to `turu append repo` with no positional text, no `--stdin`, and no `--text`
- **THEN** the piped text is appended

#### Scenario: Empty piped payload

- **WHEN** an empty pipe feeds `turu append repo -`
- **THEN** the command fails with "nothing to append" and a next-step suggestion
- **AND** the scope file is unchanged

#### Scenario: Interactive stdin never blocks

- **WHEN** append runs on a TTY with no positional text, no `--stdin`, and no `--text`
- **THEN** it fails fast with "nothing to append" instead of waiting for input

#### Scenario: Marker conflict

- **WHEN** append runs with both `-` and `--stdin`
- **THEN** it is an argument error naming the conflict
