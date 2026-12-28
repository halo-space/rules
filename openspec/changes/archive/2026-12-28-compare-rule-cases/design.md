# Comparison boundary

## Frozen inputs

The host provides two local definitions and one validated case file. Each
version compiles once against the same fixed stubs, including any clocks or
external lookup results. Each execution receives its own copy of the same
ordered facts. Comparison accepts named inputs without assertions and also
validates an existing assertion suite. Expectations belong to check mode.
There is no live clock, external query, event delivery or automatic rollout.

## One pass

Add default Observer batch callbacks around policy selection. Expose only
borrowed rule IDs, binding names and zero-based original input positions.
No fact payloads, synthetic policy rewrites, extra matching, replay buffers
in the engine or changes to the existing per-hit or action notifications.
The pre-policy view is available after complete matching, even if selection
fails. Selection is available before any action. An earlier failure cannot
supply a completed view. The host bounds its own retained binding work.

## Review

Compare raw hits by rule and binding identity, then selected identities and
their order. Use successful action callbacks and compiled action descriptors
to retain cross-kind order. Compare rendered updates, events and commands
and final facts only when both decisions succeeded. Failed runs may contribute
completed observations but never partial decisions. Compare structured failures
including stage, code and source. A failed stage is unavailable, not an empty
list. Ignore incidental version metadata and work counters.

Provide ordered, bounded differences per case, including additions, removals
and changes. Never claim equality after a capture failure. Equal failures
are possible. Check mode remains the acceptance test. A comparison provides
evidence for a human or host release gate, not a correctness verdict.
