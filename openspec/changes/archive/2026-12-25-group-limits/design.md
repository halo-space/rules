## Decision

The host creates one Limits per crate. Compiler::with_limits and Plan::build_with remain the only configurable construction paths. Public limits::Compile and limits::Run have independent defaults. The runtime receives only Run. Compile implements Hash for rules, removing a second field mapping. Any compile setting partitions plans. A run-only change never partitions them.

## Evaluation

A compile group covers definitions, parsing, static values and static calls. A run group covers input, runtime values and calls, matching and output. Keep max_calls, max_call_bytes and max_args_bytes in both groups so the host can restrict static and dynamic work separately. Each group supplies its own depth when checking callback results before serialization. The result depth diagnostic identifies the function. Defaults remain finite and unchanged. Hosts previously tuning both phases should set both explicitly.

## Flow

Only the graph compiler reads definition bytes, node and edge ceilings. The plan retains the run ceilings. Options requests a concurrency width within those ceilings. Registered decision factories keep their independent rule compiler.
