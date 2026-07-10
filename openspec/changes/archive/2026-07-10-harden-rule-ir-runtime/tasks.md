# Tasks: Harden Rule IR Runtime

- [x] Update Rust baseline to 1.97.0.
- [x] Add strict RuleSet and Rule deserialization.
- [x] Reject missing and empty rule conditions.
- [x] Validate schema version and execution mode.
- [x] Respect disabled rules.
- [x] Implement one, exists, and not cardinality.
- [x] Validate expression references during compilation.
- [x] Compile action templates into the Plan.
- [x] Validate fact envelopes.
- [x] Preserve large integer comparison precision.
- [x] Preserve precision for mixed integer/floating-point comparison.
- [x] Reject equality comparison between different JSON types.
- [x] Make Typed patterns, actions, and policies strongly typed.
- [x] Make Plan the structure consumed directly by the runtime.
- [x] Preserve original rule sequence in action error paths.
- [x] Align current capability and wire-format documentation.
- [x] Add regression tests.
