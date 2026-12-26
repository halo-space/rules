## MODIFIED Requirements

### Requirement: engine construction has finite default limits

Engine::build and both compilation paths on Compiler::new() SHALL use the same finite compilation and execution limits.

#### Scenario: Default construction

- **WHEN** a valid rule within default limits is compiled directly or using a caller-owned cache
- **THEN** execution uses default limits without additional configuration
