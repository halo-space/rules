## ADDED Requirements

### Requirement: Flow error context is idempotent

Adding the same node context more than once MUST NOT duplicate the node prefix
in the error message.

#### Scenario: dispatch error is wrapped by the runner

- **GIVEN** a dispatch error already includes its source node
- **WHEN** the Runner adds the node context while returning the error
- **THEN** the error contains one node prefix and the current step metadata
