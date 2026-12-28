# Control boundaries

## Clock and signal

Use one absolute std::time::Instant from Options for the whole request.
After a call suspends, register a runtime-independent delay for the remaining
time. Recheck the absolute clock on poll. Use a shared timer driver, without a
thread per call or a dependency on the host executor. Do not start a timer
on a ready call or on a call without a deadline.

Keep the token sticky and independent. A suspended call also registers for
explicit cancellation, even when the component never polls Node::cancelled.
When cancellation wakes a component before expiry it may finish cooperatively
in that poll. If still pending, drop it. Never poll suspended work again once
expiry is observed. Check the token first when both controls are visible.
Ready component errors keep their precedence and successful returns are
checked again at commit.

## Lifecycle

Wrap an invocation, not a group or the whole runner. Report a control failure
as a finished invocation with its node and logical step. Preserve admission,
group staging, FIFO commit, batch ordering and the existing terminal observer.
Release timers, listeners and component futures on completion or abandonment.
An externally dropped future has no guaranteed final callback.

## Host

A wake requests a poll. Synchronous work, a blocked executor and the host's
detached tasks cannot be preempted. The host supplies per-operation timeouts,
limits concurrent requests, cancels external I/O, handles retries and reconciles
effects. The library schedules no component work outside its parent future.
