## ADDED Requirements

### Requirement: Cumulative binding materialization is bounded

Each independent rule execution SHALL enforce `run.max_total_bindings` (default 1,000,000) on the sum of all reached pattern outputs across enabled rules before policy selection. The measured quantity SHALL equal `Stats.bindings` on success. The initial seed, rejected candidates, temporary candidate handles and empty outputs SHALL cost zero. Retained `exists` and `not` rows SHALL count once per surviving prefix.

#### Scenario: Product or retained batch crosses the remaining limit

- **WHEN** an independent predicate selects candidates or retains a batch of quantified prefixes
- **THEN** the matcher checks the entire row count before reserving output or extending or cloning prefixes
- **AND** a zero-size output can succeed at the exact limit

#### Scenario: Ordered matching reaches a productive candidate

- **WHEN** a scan or indexed join produces a row
- **THEN** the matcher checks admission before constructing that row and stops at the first rejected row
- **AND** earlier visit or evaluation errors retain precedence

#### Scenario: Local and cumulative constraints compete

- **WHEN** both limits reject the same admission
- **THEN** the per-pattern partial binding error wins
- **AND** a cumulative-only rejection or checked addition overflow reports ResourceLimitExceeded for bindings at the original rule and pattern index without a partial decision, policy selection or action callbacks

#### Scenario: Plans are reused for independent requests

- **WHEN** a cached plan is used with different runtime limits or multiple batch items
- **THEN** each execution starts at zero with its own ceiling and retains the existing visit, hit and decision semantics for accepted runs
