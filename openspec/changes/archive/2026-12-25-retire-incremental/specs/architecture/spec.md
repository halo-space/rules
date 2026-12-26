## MODIFIED Requirements

### Requirement: Independent scan storage

Execution SHALL reuse the dense fact vector with execution-local type and equality indexes. The crate SHALL have one stateless matcher and no revision slots, cross-run mutation state or internal benchmark backend.

#### Scenario: Reuse an engine

- **WHEN** an engine processes two different inputs in sequence
- **THEN** only the compiled plan and configuration are reused and each input retains its own order

## REMOVED Requirements

### Requirement: candidate index and state have separate owners

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: unsupported shapes are rejected explicitly

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: incremental matcher remains non-production

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: ordered rule paths preserve Pattern order

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: prefix state is execution-owned

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: quantified state is execution-owned

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.
