# Spec: Optional Non-Null Fields

## ADDED Requirements

### Requirement: optional typed fields reject explicit null

Canonical Rule IR fields whose declared type does not include null SHALL reject
an explicit JSON null even when the property itself is optional.

#### Scenario: null rule-set mode

- GIVEN a RuleSet containing `"mode": null`
- WHEN `Engine::from_json` is called
- THEN construction fails with `InvalidSchema`

#### Scenario: null rule enabled flag

- GIVEN a Rule containing `"enabled": null`
- WHEN `Engine::from_json` is called
- THEN construction fails with `InvalidSchema`

#### Scenario: null pattern condition

- GIVEN a Pattern containing `"where": null`
- WHEN `Engine::from_json` is called
- THEN construction fails with `InvalidSchema`
- AND the error identifies the active rule

#### Scenario: null action object

- GIVEN an event with `"payload": null` or invoke with `"args": null`
- WHEN `Engine::from_json` is called
- THEN construction fails with `InvalidSchema`
- AND the error identifies the active rule

### Requirement: omitted optional fields retain defaults

Omitting an optional field SHALL continue to select its documented default or
absence state.

#### Scenario: omitted execution options

- GIVEN a valid RuleSet omitting mode, hit policy, rule enabled, and Pattern
  cardinality
- WHEN `Engine::from_json` is called
- THEN construction succeeds with the existing defaults

### Requirement: explicitly nullable groups remain nullable

Fields whose Canonical Rule IR type explicitly includes null SHALL continue to
accept null.

#### Scenario: null reserved groups

- GIVEN a Rule with null `agendaGroup` and null `activationGroup`
- WHEN `Engine::from_json` is called
- THEN construction succeeds
- AND no unsupported group behavior is enabled
