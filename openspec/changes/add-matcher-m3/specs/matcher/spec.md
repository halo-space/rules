# Spec: Matcher M3

## ADDED Requirements

### Requirement: engine returns matched rules

The engine SHALL return matched rule IDs when facts satisfy rule patterns.

#### Scenario: one matching fact

- GIVEN a rule with pattern type `order`, binding `order`, and where
  `order.amount >= 10000`
- AND an input order fact with amount `10000`
- WHEN `Engine::execute` is called
- THEN output contains matched rule `high_risk_order`

#### Scenario: one non-matching fact

- GIVEN the same rule
- AND an input order fact with amount `50`
- WHEN `Engine::execute` is called
- THEN output has no matches

### Requirement: missing fact type does not match

The engine SHALL not match a pattern when no input fact has the required type.

#### Scenario: missing order fact

- GIVEN a rule with pattern type `order`
- AND only a `user` fact is provided
- WHEN `Engine::execute` is called
- THEN output has no matches

### Requirement: duplicate pattern bindings are rejected

The compiler SHALL reject duplicate pattern binding names within one rule.

#### Scenario: duplicate binding name

- GIVEN a rule with two patterns using the same `as` binding
- WHEN `Engine::from_json` is called
- THEN it returns an error with code `PatternDuplicatedBinding`
