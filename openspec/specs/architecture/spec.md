# architecture Specification

## Purpose

Define internal pipeline naming and the small public type and error surface used
by the rules crate.

## Requirements
### Requirement: stage entities use module qualification

Internal Rule, Pattern, and Action types SHALL derive their pipeline stage from
the containing module rather than a repeated type prefix.

#### Scenario: compiled pattern signature

- GIVEN code operating on a compiled pattern
- WHEN its internal type is named
- THEN it is written as `compiled::Pattern`
- AND no `CompiledPattern` alias exists

### Requirement: root pipeline names remain concise

The root pipeline containers SHALL remain named `Raw`, `Typed`, `Compiled`, and
`Plan`.

#### Scenario: compiler pipeline

- GIVEN valid JSON Rule IR
- WHEN the internal compilation stages are described
- THEN the pipeline remains `Raw -> Typed -> Compiled -> Plan`

### Requirement: error variants use natural names

Public `ErrorCode` variants SHALL use natural Rust condition names and SHALL NOT
repeat `Error` inside `ErrorCode`.

#### Scenario: expression evaluation fails

- GIVEN an expression fails during runtime evaluation
- WHEN its error code is inspected
- THEN the variant is `ExpressionEvaluation`
- AND no `ExpressionEvalError` compatibility variant exists

### Requirement: execution behavior is unchanged

Naming changes SHALL NOT alter JSON contracts, matching, policy, action, cache,
or output semantics.

#### Scenario: existing rules execute

- GIVEN an existing valid rule definition and facts
- WHEN it is loaded and executed after the rename
- THEN its Output is unchanged
