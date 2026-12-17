## ADDED Requirements

### Requirement: Independent rule batches

Engine::batch SHALL evaluate one input per request, in input order, with separate execution limits, facts and results. A failed item SHALL NOT invalidate later items.

#### Scenario: Stop at first error

- **WHEN** a consumer collects results up to the first failure
- **THEN** no later input is evaluated

#### Scenario: Multiple facts

- **WHEN** an item contains several facts
- **THEN** those facts participate in a single decision isolated from other items
