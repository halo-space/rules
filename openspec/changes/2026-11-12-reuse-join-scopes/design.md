# Design: Reuse matcher scopes across candidate scans

`Scope` owns a map from binding names to borrowed Fact references. For a mixed
condition, the previous binding set is stable while candidate Facts are
scanned. The matcher constructs that base map once, inserts the current
candidate binding, evaluates predicates, then removes the current binding.

Pure Alpha conditions keep their existing path and do not allocate a Join
scope. Quantified scans use the same reuse rule independently for each incoming
binding. Scope cleanup happens after every candidate, including candidates that
return false or an evaluation error, before the error is propagated.

The optimization is accepted only if the existing scan oracle tests and the
fallback Criterion benchmark preserve ordering and strict error behavior.
