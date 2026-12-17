## ADDED Requirements

### Requirement: bounded prepared payloads

The compiler SHALL limit the sum of compact JSON value bytes for prepared payloads using max_payload_bytes. The limit SHALL be part of the plan cache key.

#### Scenario: cached plan exceeds a stricter payload limit

- **WHEN** a caller requests a previously compiled plan with a smaller byte budget
- **THEN** the compiler rejects the first excess declaration before caching the result

### Requirement: bounded payload expansion

The compiler SHALL apply max_payload_bytes to intermediate expression arrays while constructing them. Computed payloads SHALL respect max_expression_depth across declarations, counting nested JSON containers in the result.

#### Scenario: expansion through earlier declarations

- **WHEN** a new expression wraps a previous array beyond the configured depth or exceeds the byte limit before a reduction
- **THEN** construction fails at that expression with a resource error
