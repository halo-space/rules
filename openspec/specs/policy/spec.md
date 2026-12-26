# policy Specification

## Purpose

Define deterministic Hit ordering and the `all`, `first`, `priority`, and
`unique` selection contracts.

## Requirements
### Requirement: policy sorts hits

The runtime SHALL produce the same selection as ordering the full set by rank
descending, then rule declaration and binding generation order ascending.
Only `all` requires the complete ordered result. `first`, `priority` and
`unique` SHALL select without sorting the full set. All policies SHALL finish
matching and enforce match limits before selection. The pre-selection count,
selected order, explanations, observer events and first error SHALL be preserved.

#### Scenario: higher rank wins

- GIVEN two matching rules with rank `10` and `1`
- WHEN the engine executes with hit policy `all`
- THEN the higher rank rule appears first in decision matches

#### Scenario: Separated ties and multiple bindings

- GIVEN two highest-ranked rules separated by a lower-ranked rule and multiple bindings per rule
- WHEN the policy is `priority`
- THEN both winning rules retain declaration order and each retains binding order
- AND `first` would select only the earliest binding of the first winner

#### Scenario: A later error takes priority

- GIVEN more than one hit before the final rule
- WHEN the final rule fails during matching or exceeds the hit limit
- THEN that error wins even for `unique` and `first`
- AND no selected hits or actions are reported

### Requirement: first hit policy keeps first hit

The runtime SHALL keep only the first sorted hit for hit policy `first`.

#### Scenario: first policy

- GIVEN two matching rules
- WHEN the rule set uses hit policy `first`
- THEN decision contains one matched rule

### Requirement: priority hit policy keeps highest rank hits

The runtime SHALL keep all hits with the highest rank for hit policy
`priority`.

#### Scenario: priority policy

- GIVEN three matching rules
- AND two rules share the highest rank
- WHEN the rule set uses hit policy `priority`
- THEN decision contains the two highest rank rules

### Requirement: unique hit policy rejects multiple hits

The runtime SHALL reject more than one hit for hit policy `unique`.

#### Scenario: unique conflict

- GIVEN two matching rules
- WHEN the rule set uses hit policy `unique`
- THEN execution fails with `PolicyConflict`

### Requirement: unknown hit policy is rejected

The compiler SHALL reject unknown hit policy values.

#### Scenario: unknown hit policy

- GIVEN a rule set with hit policy `unknown`
- WHEN `Engine::build` is called
- THEN it returns an error with code `InvalidSchema`
