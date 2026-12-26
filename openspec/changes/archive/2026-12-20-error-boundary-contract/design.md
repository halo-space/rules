# Design

The framework reports a stable `Code` and contextual fields. A Flow decision
node wraps the original `rules::Error` as the standard error `source()`. A
normal component error has no implicit source because the component owns its
error value.

Control results are terminal for the current run. `Cancelled` means the caller
requested cooperative stop. `DeadlineExceeded` means the current deadline was
reached. Components that perform long work must observe `ctx.cancelled()` or
`ctx.check()` and return promptly.

`Runner::batch` yields one result per accepted input in input order. An item
error does not change the result type of other items. Cancellation and deadline
are reported per item. Dropping the stream stops pulling and drops unfinished
work. The framework never retries an item.

The host chooses recovery. Configuration, input, join and resource errors need
correction before another attempt. Component failures may be retried only when
the host knows the operation is safe and idempotent. Cancellation is not an
automatic retry signal. A deadline retry requires a new deadline and the same
idempotency decision.
