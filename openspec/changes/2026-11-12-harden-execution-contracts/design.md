# Design: Harden execution contracts and runtime diagnostics

## Execution transaction

`Engine::execute` creates one private `Context`. Matcher output is immutable
for the duration of the execution. Actions run against a staged copy of the
context and are committed only when every selected hit and action succeeds.
The public method returns only a complete `Decision` or an error. Events,
invocations, updates, and facts are therefore never observable as a partial
success.

The current action visibility rule remains explicit: actions in a selected hit
observe assignments made by earlier actions, while matching has already been
completed against the input snapshot.

## Structured diagnostics

`Error` gains an optional `location` containing a stable phase and a JSON-like
path. Compiler paths identify `rules[i].when[j]` or `rules[i].then[j]`;
runtime paths identify the selected rule and action. Resource-limit errors keep
the resource name, maximum, and attempted value in the message and location.

## Limits

`Limits` gains aggregate boundaries for rule count, pattern count, action
count, fact bytes, event count, invocation count, and decision bytes. The
compiler checks rule, pattern, and action counts before building compiled
state. Runtime checks facts before memory construction and checks output
collections before appending. `Decision` serialization is measured before it
is returned.

## Statistics

`Decision` exposes deterministic `ExecutionStats` containing rules considered,
patterns evaluated, candidate visits, bindings produced, hits produced,
selected hits, actions executed, events produced, invocations produced, and
updated facts. Counters are execution-local and do not affect matching order.

## Error behavior

Errors remain typed and return through `Result`. An action failure aborts the
execution and discards the staged context. Existing error codes remain stable
where their meaning is unchanged; the new metadata is additive within the
revised early-stage API.
