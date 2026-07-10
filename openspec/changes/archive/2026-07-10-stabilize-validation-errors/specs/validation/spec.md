# Spec: Stable Reference Diagnostics

## ADDED Requirements

### Requirement: expression reference errors follow source order

Compiler validation SHALL inspect unique expression binding roots in the order
of their first occurrence in the expression AST and SHALL report the first
invalid root deterministically.

#### Scenario: two invalid pattern roots

- GIVEN a Pattern expression `z.value == a.value`
- AND neither `z` nor `a` is an allowed binding
- WHEN the Rule is compiled repeatedly
- THEN every compilation reports `z` as the unknown reference

#### Scenario: repeated invalid root

- GIVEN `z.left == z.right || a.value == 1`
- WHEN references are inspected
- THEN `z` appears once before `a`

### Requirement: reference ordering does not change classification

Alpha/Join classification SHALL depend on whether an expression references an
exposed binding and SHALL NOT depend on reference container iteration order.

#### Scenario: current and previous roots

- GIVEN a predicate that first references the current binding and later a
  previous binding
- WHEN it is classified
- THEN it is classified as Join regardless of reference order
