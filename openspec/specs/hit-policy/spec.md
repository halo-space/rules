# hit-policy Specification

## Purpose

Define deterministic Hit ordering and the `all`, `first`, `priority`, and
`unique` selection contracts.

## Requirements
### Requirement: policy sorts hits

The runtime SHALL sort hits by salience descending, then sequence
ascending, then binding sequence ascending.

#### Scenario: higher salience wins

- GIVEN two matching rules with salience `10` and `1`
- WHEN the engine executes with hit policy `all`
- THEN the higher salience rule appears first in decision matches

### Requirement: first hit policy keeps first hit

The runtime SHALL keep only the first sorted hit for hit policy `first`.

#### Scenario: first policy

- GIVEN two matching rules
- WHEN the rule set uses hit policy `first`
- THEN decision contains one matched rule

### Requirement: priority hit policy keeps highest salience hits

The runtime SHALL keep all hits with the highest salience for hit policy
`priority`.

#### Scenario: priority policy

- GIVEN three matching rules
- AND two rules share the highest salience
- WHEN the rule set uses hit policy `priority`
- THEN decision contains the two highest salience rules

### Requirement: unique hit policy rejects multiple hits

The runtime SHALL reject more than one hit for hit policy `unique`.

#### Scenario: unique conflict

- GIVEN two matching rules
- WHEN the rule set uses hit policy `unique`
- THEN execution fails with `HitPolicyConflict`

### Requirement: unknown hit policy is rejected

The compiler SHALL reject unknown hit policy values.

#### Scenario: unknown hit policy

- GIVEN a rule set with hit policy `unknown`
- WHEN `Engine::from_json` is called
- THEN it returns an error with code `InvalidSchema`
