# Design

`runtime::Context` owns checked increments for event, update, command, selected
hit, and action counters. Vector-backed counters compute the next length before
mutating the vector and assign the same checked value to `Stats`. Executor code
uses context methods instead of direct arithmetic.

`cache::State::tick` detects `u64::MAX` before advancing. It sorts entries by
their previous `used_at` value and then by the ordered cache key, assigns fresh
strictly increasing timestamps, and resumes the clock from the rebased range.
The cache key receives internal ordering implementations only for this stable
tie-breaker.
