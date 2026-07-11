# Spec: Ordered Witness Network Architecture M9.4.4

## MODIFIED Requirements

### Requirement: unsupported shapes are rejected explicitly

Candidate Network compilation SHALL reject malformed empty paths without
invoking the scan matcher as a fallback, while supporting one or more Patterns
using cardinality one, exists, or not.

#### Scenario: quantified path is compiled

- GIVEN a Rule contains one, exists, and not Patterns
- WHEN candidate Network compilation is attempted
- THEN it succeeds with cardinality retained in each ordered Pattern stage
- AND no scan fallback is invoked

## ADDED Requirements

### Requirement: quantified state is execution-owned

Quantified frontier cursors, witnesses, failures, and candidate results SHALL
belong to State and SHALL NOT be stored in Network, Plan, Engine, or Plan Cache.

#### Scenario: two States share quantified topology

- GIVEN one Network containing an exists Pattern
- WHEN two States insert different candidate Facts
- THEN each State has independent frontier and witness state
- AND the immutable Network contains no FactHandle or Fact-derived result

### Requirement: quantified candidates remain unbound

An exists or not witness SHALL NOT append its handle to the outgoing bound
prefix or public Hit bindings.

#### Scenario: quantified Pattern precedes another Pattern

- GIVEN an exists order Pattern followed by a product Pattern
- WHEN an order witness permits the product Pattern to match
- THEN the Hit contains the product binding
- AND it does not contain the quantified order binding
