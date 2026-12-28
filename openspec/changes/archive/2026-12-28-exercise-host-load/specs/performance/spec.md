## ADDED Requirements

### Requirement: Host load and fault exercises

The host SHALL provide bounded, locally replayable workloads for Rules and Flow
with explicit sample provenance. It SHALL NOT add admission queues, retries,
write deduplication, rollout controls or measurement dependencies to the runtime.

#### Scenario: Capacity and cold start

- **WHEN** the host supplies a width and expansion distribution
- **THEN** the exercise verifies wide binding results and precise budget rejections
- **AND** measures empty-cache compilation plus execution separately from warm reuse

#### Scenario: Bursts and slow dependencies

- **WHEN** the host injects simultaneous arrivals, suspended work and transient errors
- **THEN** the exercise verifies bounded concurrency, ordered drain, rejection accounting, timeout, cancellation and recovery without duplicate commits

#### Scenario: Roll back a failed candidate

- **WHEN** a new version fails after admission
- **THEN** new requests resume on the prior version, in-flight work retains its admitted version and retired handles are released after drain
- **AND** the host verifies replay suppression and reports recovery latency

#### Scenario: Review results

- **WHEN** all exercises complete
- **THEN** a versioned host report distinguishes synthetic and host-supplied distributions, successful latency percentiles, per-process peak RSS, backlog, rejection and write integrity
- **AND** optional host limits may flag measured failures without imposing universal machine performance thresholds
- **AND** invalid configurations, timed-out workers or incomplete evidence cannot yield a passing report
