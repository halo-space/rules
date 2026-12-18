## ADDED Requirements

### Requirement: Runtime ownership

An execution context SHALL own only the live facts, access to prepared values and a fresh evaluation budget. A separate collector SHALL own staged results and enforce output count and byte budgets. Public naming changes SHALL be reviewed for Rust and JSON impact before adoption.

#### Scenario: An assignment changes the final shape

- **WHEN** an action changes the size of a fact
- **THEN** staged items are charged once, final JSON includes the resulting facts and a failure exposes no partial decision

### Requirement: Minimum toolchain verification

CI SHALL run an independent consumer of both workspace crates with their declared minimum Rust version separately from stable workspace verification.

#### Scenario: Local candidate dependencies

- **WHEN** the minimum-version job runs
- **THEN** it compiles the local libraries, runs the client and verifies the Flow and rule integrations
