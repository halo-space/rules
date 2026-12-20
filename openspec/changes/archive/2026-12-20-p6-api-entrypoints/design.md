# Design

`Engine` owns a compiled immutable plan and is the reusable execution object.
All callers use one of its construction methods and then call `execute`,
`execute_with_observer`, `explain`, or `batch`.

The free helpers are removed because they cannot express reuse, inspection,
observation, explanation, or caching and are exact one-line compositions of
existing methods. Explicit limit behavior remains available through
`Engine::from_json_with_limits` and `Engine::from_value_with_limits`.

The Flow crate keeps `BoxFuture`, `flow::Context`, and `decision::KIND` because
they are required by external component implementations or registration. The
`rules::json` functions remain the one shared parsing boundary used by both
crates, so duplicate-key and normalization behavior stays consistent.
