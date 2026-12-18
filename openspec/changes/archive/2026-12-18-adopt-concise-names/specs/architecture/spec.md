## MODIFIED Requirements

### Requirement: error variants use natural names

In each crate, public `error::Code` variants SHALL use natural Rust condition names and SHALL NOT
repeat `Error` in variant names.

#### Scenario: expression evaluation fails

- GIVEN an expression fails during runtime evaluation
- WHEN its error code is inspected
- THEN the variant is `rules::error::Code::ExpressionEvaluation`
- AND no `ExpressionEvalError` compatibility variant exists

### Requirement: execution behavior is unchanged

The naming change SHALL preserve rule input syntax, matching, policy selection,
action semantics and caching. Only the agreed decision field names and their
serialized size SHALL change in output.

#### Scenario: existing rules execute

- **WHEN** a rule containing an `invoke` action runs within the decision byte limit
- **THEN** the action produces the same command contents and the host retains responsibility for dispatch

## ADDED Requirements

### Requirement: Concise public types

Each crate SHALL provide its own `error::Code`. Rule inputs SHALL implement
`rules::fact::Input` using `into_facts()`. Assignment and command records SHALL
be `rules::Update` and `rules::Command`. Replaced names SHALL have no aliases.

#### Scenario: Custom input and typed output

- **WHEN** a client executes a custom input, a single Fact or a vector of facts
- **THEN** it can read typed updates and commands and inspect both error domains separately
