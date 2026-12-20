# Design

Statistics are result values consumed from `Decision::stats` and `Output::stats`. Their owning crate roots already re-export them, so the module path adds no capability. The module remains available internally to the crate. The schema version is an implementation detail of Rule IR compilation and is not present in a public method signature, so `schema` is private as well.

Other public modules remain because they own a distinct extension point or appear in a public signature. `flow::Context` is required by `Component`, `run` owns execution controls, `decision` owns the built-in node, and `error`, `observer`, `inspect`, `explain`, `json` and `schema` provide distinct boundary APIs.
