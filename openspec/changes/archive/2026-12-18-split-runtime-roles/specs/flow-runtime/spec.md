## ADDED Requirements

### Requirement: Decision error provenance

Decision registration, configuration parsing, construction and invocation SHALL be separate responsibilities. Compilation and execution failures SHALL retain their original rules error as a typed cause.

#### Scenario: Build and runtime failures

- **WHEN** a decision rule fails at compile time or invocation time
- **THEN** the Flow error identifies the node, supplies a step only for invocation, and preserves the underlying rule code, path and phase
