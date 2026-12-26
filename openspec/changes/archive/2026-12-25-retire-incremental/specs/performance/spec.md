## ADDED Requirements

### Requirement: Preserve matcher history

The project SHALL keep historical comparison datasets, boundaries and measurements with a reference to the old source revision. Active benchmark targets SHALL use the supported execution path.

#### Scenario: Revisit the experiment

- **WHEN** a reader checks cold and warm measurements
- **THEN** the documentation distinguishes historical commands from runnable scan benchmarks

## REMOVED Requirements

### Requirement: Incremental evaluation gate

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.
