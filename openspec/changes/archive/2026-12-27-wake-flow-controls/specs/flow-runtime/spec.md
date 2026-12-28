## ADDED Requirements

### Requirement: Wake suspended invocations

Flow SHALL enforce an absolute deadline and explicit cancellation when
a component suspends, even without a component wake. Each started invocation
SHALL release its future and waits on return, interruption or abandonment.
An expired deadline SHALL NOT signal the cancellation token.

#### Scenario: A component never wakes

- **WHEN** an executor polls a run to Pending and the deadline elapses
- **THEN** the executor is woken and the suspended call fails with DeadlineExceeded at its node and step without polling the component again
- **AND** a run with no deadline still wakes on explicit cancellation and fails with Cancelled if the component remains pending

#### Scenario: Both controls and ready results

- **WHEN** both controls are observed at the same check
- **THEN** Cancelled wins, while admission errors still precede controls
- **AND** a ready component error keeps its priority over the subsequent commit check

#### Scenario: Concurrent calls and reporting

- **WHEN** an admitted group contains a pending call at expiry
- **THEN** interrupted invocations finish with their control errors, existing staging and logical error priorities apply and no subsequent node starts
- **AND** the observer receives one final run error and explanation contains only started calls

#### Scenario: An earlier branch has already succeeded

- **WHEN** a later sibling stalls until deadline and no explicit cancellation wins
- **THEN** after the group staging check the earliest failed reply in logical order supplies the error location, without blaming the completed branch for a blocked dispatch

#### Scenario: Ordered batch

- **WHEN** a shared absolute deadline elapses while a batch has pending items
- **THEN** settled results keep their positions, pending and later admitted items check the same deadline and the stream remains lazy
- **AND** dropping a stream releases in-flight calls without cancelling the shared token
