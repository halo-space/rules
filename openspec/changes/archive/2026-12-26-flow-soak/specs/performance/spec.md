## ADDED Requirements

### Requirement: Repeated Flow runs have a host-side regression suite

The repository SHALL exercise repeatable sequences through the public Flow
API in the normal test suite and support an extended offline run. Checks
SHALL use deterministic state and lifetime assertions, without production
instrumentation or timing thresholds.

#### Scenario: A runner is reused after failure or cancellation

- **WHEN** the host alternates success, partial failure and cancellation across repeated runs
- **THEN** subsequent work with fresh controls observes only its own input, metadata, variables, counters and pending work
- **AND** dropping a waiting batch releases its in-flight tasks and cancellation listeners

#### Scenario: A batch spans an active version change

- **WHEN** a host replaces its runner after a batch has started
- **THEN** the admitted batch uses the previous version and new requests use the replacement
- **AND** clearing the rule cache does not invalidate either handle
- **AND** the host verifies the old component releases its bound engine after drain and the last old handle is dropped
