# Design

Engine::validate and Compiler::validate run the same compilation as construction, including disabled rules and payload preparation. Engine::inspect builds a deterministic read-only view from compiled expressions, action templates and targets. Retain payload dependencies during preparation and just IDs and source positions for disabled rules.

Engine::explain uses the normal matcher, policy and action path once. Allocate a summary only on request, recording one row per declared rule and one count per reached pattern. Distinguish disabled rules, missing facts, failed predicates or joins, negation and policy suppression, including partial first selection. Reuse Decision for selected bindings and results. No candidate values or trace per visit.

Compiler owns limits and function definitions. Register trusted synchronous Send + Sync callbacks over borrowed JSON arguments with a fixed arity. Resolve functions into immutable plan references. Reject invalid names, built-in overrides and duplicates. Custom compilers do not share the default plan cache. Default and Flow compilation remain built-in only.

Count only actual custom invocations. Limit calls and cumulative compact result bytes separately for each compilation and each run, defaulting to 100000 calls and 4 MiB. Check returned container depth. Share one run budget across rules, conditions, lazy vars, assignments and templates. Callback failures are expression errors. Hosts guarantee purity, bounded work and memory inside the callback. The engine cannot sandbox Rust code.
