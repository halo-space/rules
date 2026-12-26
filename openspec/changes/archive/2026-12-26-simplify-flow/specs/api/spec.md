## MODIFIED Requirements

### Requirement: Flow Plan follows the same construction shape

The Flow crate SHALL expose `Runner::build` and `Runner::build_with`, accepting text
or owned values through the shared source conversion. It SHALL remove the
separate Plan wrapping step and JSON and Value constructor names without changing graph validation or
resource-limit behavior.

#### Scenario: Flow receives either representation

- **WHEN** a caller builds a plan from text or an owned value
- **THEN** both paths apply the same graph limits, component construction and
  duplicate-key behavior already defined by the JSON boundary

#### Scenario: A runner outlives the registry

- **WHEN** the caller builds and clones a runner and drops the registry
- **THEN** either handle exposes the graph id and executes without rebuilding components
