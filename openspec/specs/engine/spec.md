# engine Specification

## Purpose

Define the primary Engine construction and execution contract for Canonical
JSON Rule IR and Facts.

## Requirements
### Requirement: Engine can be built from JSON Rule IR

The library SHALL provide `Engine::from_json(input)` as the primary public
constructor for JSON Rule IR.

#### Scenario: valid JSON rule set

- GIVEN a JSON Rule IR document with a schema version, id, and rules array
- WHEN `Engine::from_json` is called
- THEN it returns an `Engine`

#### Scenario: invalid JSON

- GIVEN a syntactically invalid JSON document
- WHEN `Engine::from_json` is called
- THEN it returns an error with code `InvalidJson`

### Requirement: Engine can execute facts

The library SHALL provide `Engine::execute(facts)` as the primary public
execution entry.

#### Scenario: M1 execution

- GIVEN a valid `Engine`
- AND a list of facts
- WHEN `execute` is called
- THEN it returns a `Decision`
- AND the decision contains the rule set id
- AND the decision preserves the input facts

### Requirement: duplicate rule ids are rejected

The compiler SHALL reject duplicate rule ids in one JSON Rule IR document.

#### Scenario: duplicate rule id

- GIVEN a JSON Rule IR document with two rules using the same id
- WHEN `Engine::from_json` is called
- THEN it returns an error with code `DuplicateRuleId`
