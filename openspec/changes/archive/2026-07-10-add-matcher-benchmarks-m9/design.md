# Design: Matcher Benchmarks M9.3.1

## Measurement Boundary

Each benchmark SHALL construct its Engine before Criterion starts an iteration.
Facts are prebuilt and cloned in Criterion's batch setup, outside the timed
routine. The timed routine contains:

```text
Engine::execute(owned facts) -> Output
```

This includes execution-local Context/Memory construction, matching, policy,
executor traversal, and Output construction. It excludes JSON rule compilation
and fixture cloning.

## Dataset Sizes

Every benchmark group uses candidate counts:

```text
100 / 1,000 / 10,000
```

Criterion throughput is reported as candidate facts processed. Fixtures are
deterministic and contain no random generation.

## Scenarios

### Alpha Filter

One `order` pattern evaluates a current-binding-only boolean condition. Half of
the orders match.

Expected work: one Alpha evaluation per order, or `O(N)`.

### Indexed Beta Equality Join

A fixed set of users joins orders through string identifiers:

```text
order.userId == user.id && order.active == true
```

String keys satisfy the M9.3 lookup boundary. Each order belongs to one user and
half of the orders pass the residual Alpha predicate.

Expected matcher work: build `N` lookup keys and evaluate approximately `N`
selected Join candidates, or `O(N + U)` for fixed user count.

### Ordered Fallback Join

The same logical relationship uses numeric business keys:

```text
order.userKey == user.key && order.active == true
```

Numeric keys intentionally fall outside the current lookup implementation and
exercise ordered scanning.

Expected equality work: approximately `U * N`, with `U` fixed for direct
comparison against the indexed scenario.

### Quantified Alpha Scans

- `exists` places the only matching candidate last.
- `not` provides no matching candidate.

Both force a full candidate scan and validate `O(N)` quantified behavior.

## Benchmark Stability

- Engines and fixture definitions are reused across iterations.
- Batch setup uses a small-input batch size because the facts vector is owned by
  each execution.
- Commands set `CRITERION_HOME=target/criterion` so Criterion does not invoke a
  nested `cargo metadata` while Cargo 1.97 holds its package-cache lock.
- Results are passed through `black_box`.
- Benchmarks do not assert wall-clock thresholds; hardware-dependent values are
  tracked as Criterion baselines by developers or CI artifacts.
- Correctness remains covered by normal unit and integration tests.

## Observability Boundary

M9.3.1 does not add counters to matcher, Memory, Output, or public APIs. Detailed
runtime tracing remains deferred to the planned fastrace integration. Expected
candidate work is documented from the deterministic fixture shape.
