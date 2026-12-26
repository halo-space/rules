## ADDED Requirements

### Requirement: Small execution paths avoid redundant temporary allocations

The runtime SHALL evaluate simple scalar comparisons without allocating a
stack per candidate. Internal hits SHALL borrow plan-owned binding names.
Admitting the entry message of a Flow SHALL not require allocating a separate
backlog. Optimizations SHALL preserve public results, limit accounting and
diagnostics.

#### Scenario: An expression becomes more complex

- **WHEN** nested expressions or multiple fact bindings exceed inline storage
- **THEN** evaluation preserves lazy variables, short-circuit order, the first error path and all binding identities

#### Scenario: A linear flow branches

- **WHEN** the entry message expands to several ready items
- **THEN** the same FIFO order, per-message and aggregate reservations, completion order and cancellation checks apply

### Requirement: Performance comparisons keep the workload fixed

Changes targeting measured execution costs SHALL compare the same workloads
and build profiles, report allocation and latency changes separately and
distinguish peak live allocation bytes from process peak RSS.

#### Scenario: A measured improvement is recorded

- **WHEN** a maintainer documents a before and after resource comparison
- **THEN** the host, sample boundaries, command, aggregation and limitations are stated
- **AND** the measurement does not add runtime observability fields or a machine-specific performance gate
