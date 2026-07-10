# Change: Harden Rule IR Runtime

## Why

The runtime accepted unsupported or misspelled JSON fields and normalized a
missing `when` to an empty pattern list. This could turn an invalid conditional
rule into an unconditional hit. Several documented semantics also remained
unchecked or were deferred until execution.

## What Changes

- Pin the project baseline to Rust 1.97.0.
- Reject unknown JSON Rule IR fields and missing required fields.
- Validate schema version, execution mode, rule options, and non-empty `when`.
- Respect disabled rules.
- Support `one`, `exists`, and `not` pattern cardinality.
- Validate expression references during compilation.
- Compile event and invoke templates into the Plan.
- Validate fact envelopes before matching.
- Preserve integer precision in ordered comparisons.
- Align documentation with the current Fact and Output JSON contracts.

## Impact

- Invalid documents now fail during `Engine::from_json` instead of silently
  changing behavior.
- Unsupported stateful, globals, local params, and Agenda options are rejected.
- Valid M1-M6 APIs remain unchanged.
