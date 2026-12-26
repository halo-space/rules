## MODIFIED Requirements

### Requirement: Engine is the single rules execution entry point

The rules crate SHALL expose rule execution on Engine and configurable construction on Compiler. Engine::build SHALL delegate to default compilation. Free functions for one-shot execution SHALL NOT be exposed.

#### Scenario: Explicit limits remain available

- **WHEN** a caller needs non-default resource limits
- **THEN** Compiler::with_limits(limits) supplies them for validation and both compilation paths before Engine execution
