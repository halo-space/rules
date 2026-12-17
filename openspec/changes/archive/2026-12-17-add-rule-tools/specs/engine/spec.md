## ADDED Requirements

### Requirement: Definition validation and inspection

Validation SHALL return the same compile diagnostics as construction. Inspection SHALL describe enabled rule dependencies, declared payload dependencies, disabled identifiers, fact types, modes, reads, calls, writes, events and commands without evaluating expressions again.

#### Scenario: Invalid disabled rule

- **WHEN** validation finds an invalid reference in a disabled rule
- **THEN** the error code, rule and path match construction

#### Scenario: Inspect a reusable plan

- **WHEN** inspection is repeated on a plan with payloads, vars and nested action templates
- **THEN** dependency ordering is deterministic and no function or action is executed

### Requirement: Single-pass explanation

Explanation SHALL return the normal Decision plus ordered rule outcomes, reached pattern counts, raw hits and selected counts. It SHALL distinguish disabled rules, missing facts, failed conditions or joins, negative matches and policy filtering. Ordinary execution SHALL avoid collecting these rows.

#### Scenario: Partial policy selection

- **WHEN** first policy selects one of several bindings in the same rule
- **THEN** the explanation reports both counts and the policy suppression without executing rejected actions

#### Scenario: A pattern removes every binding

- **WHEN** a reached pattern produces no bindings
- **THEN** the summary identifies the stopping pattern and omits subsequent patterns

#### Scenario: Failure during explanation

- **WHEN** matching, policy, actions or output validation fail
- **THEN** explanation returns the same error as execution without partial output
