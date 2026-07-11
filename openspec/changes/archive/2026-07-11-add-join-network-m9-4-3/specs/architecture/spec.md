# Spec: Ordered Join Network Architecture M9.4.3

## MODIFIED Requirements

### Requirement: unsupported shapes are rejected explicitly

Candidate Network compilation SHALL reject unsupported cardinality or malformed
path shapes without invoking the scan matcher as a fallback, while supporting
one or more cardinality-one Patterns.

#### Scenario: multi-pattern cardinality-one rule is compiled

- GIVEN a Rule contains multiple Patterns and every Pattern has cardinality one
- WHEN candidate Network compilation is attempted
- THEN it succeeds with an ordered rule path
- AND no scan fallback is invoked

#### Scenario: exists Pattern is compiled

- GIVEN a Rule contains an exists Pattern
- WHEN candidate Network compilation is attempted
- THEN it returns an explicit unsupported result
- AND no partial Network is executed

## ADDED Requirements

### Requirement: ordered rule paths own Pattern topology

The candidate Network SHALL preserve Rule and Pattern source order in immutable
rule-local topology.

#### Scenario: three Patterns are compiled

- GIVEN a Rule contains three cardinality-one Patterns
- WHEN its topology is compiled
- THEN propagation stages are ordered Pattern zero, one, and two
- AND terminal metadata remains associated with the source Rule

### Requirement: prefix state is execution-owned

State SHALL own prefix evaluation results and SHALL NOT store them in Network or
Plan.

#### Scenario: two States share topology

- GIVEN one Network is used by two States
- WHEN different Fact sets are inserted
- THEN prefix results and terminal matches remain isolated
- AND the Network contains no FactHandle or Fact-derived result
