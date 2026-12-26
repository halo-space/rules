# Compiler evidence

## Version selection

Keep `ci/check.py minimum` a manifest-only query. Compare all three numeric
components of both declarations. Use Cargo in the isolated consumer with
its build environment to identify the compiler, including compiler overrides.
Keep the release suffix. A prerelease of the requested minimum cannot stand
in for that release. A missing or malformed version fails closed.

## Reporting

The Rust block records `declared`, `minimum`, `running` and `comparison`.
Only after the consumer and all requested tests succeed, add `minimum_run`.
An exact match gets `passed`. A higher version gets `not_run`. Count only
the API, JSON and error tests, without a second count of the same tests.
The report covers one source, one package pair and one compiler. It does
not incorporate results from another report, a prior run or workspace tests.

## CI

The minimum job selects the declared release and requires it explicitly
for the local consumer. A mismatch fails even if a newer release satisfies
the ordinary lower bound. The workspace runs all targets and features on
the same selected toolchain as a separate gate. The stable checks, candidate
checks and registry consumers all retain the same reporting rules.
