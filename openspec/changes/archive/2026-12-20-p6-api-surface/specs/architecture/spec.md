## ADDED Requirements

### Requirement: Result types have one public path

The rules and Flow crates SHALL expose statistics through `rules::Stats` and `flows::Stats`. Their internal `stats` modules SHALL remain private. The schema version module SHALL remain private because it is only used while compiling Rule IR. A public module SHALL have a distinct extension, diagnostic, transport or execution-control responsibility.

#### Scenario: Consumer imports the documented result type

- **WHEN** an independent crate reads `Decision::stats` or `Output::stats`
- **THEN** it can import the type from the crate root
- **AND** it does not need a second public module path for the same type
