# Design

`run::Options` is caller-owned and contains an optional `Instant` deadline and
an optional cloneable `run::Cancellation`. Existing `run` and `run_with`
continue to use default options. `run_with_options` checks control state before
each node and after the component future completes, so a node that is already
running is allowed to finish but no later node is dispatched.

Cancellation and deadline failures use dedicated public error codes and retain
the current node and attempted step when a node is known. The token uses an
atomic flag and does not require an async runtime.
