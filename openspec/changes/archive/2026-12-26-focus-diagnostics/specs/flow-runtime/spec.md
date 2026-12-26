## ADDED Requirements

### Requirement: Optional Flow diagnostics

Flow SHALL construct observer notifications only when an observer is present. Explained calls SHALL use plan-owned node names and a single step log. Ordinary and observed runs SHALL NOT allocate that history.

#### Scenario: Concurrent observation and explanation

- **WHEN** an observer accompanies an explained run with out-of-order returns
- **THEN** finish notifications retain actual return order, steps retain logical order and each invocation appears once

#### Scenario: Dispatch fails

- **WHEN** a group starts and later fails a staging or dispatch check
- **THEN** the explanation retains all started invocations without any partial output
