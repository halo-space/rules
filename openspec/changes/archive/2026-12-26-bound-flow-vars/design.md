## Scope

Keep business variables local to an invocation. Only structural safety is
in scope. Hosts currently budget variable count and bytes. This change does
not charge variables to a message, branch, join or completion.

## Admission

Preserve the existing width check and initial message reservation. Check each
variable root independently after the reservation and before cancellation,
step checks or component callbacks. Attach the entry node and step one to
admission errors. Batch preflight checks each requested input lazily. A
borrowed Message has no variables. Execution still uses the terminal error
hook, and explanation records no steps on rejected admission.

## Ownership

Keep the input values and their Serde representation intact. A private depth
module owns the common ceiling and bounded-stack disposal algorithm. Each
owner drops its own roots, even when an iterator is never consumed. Ordinary
values use normal disposal. Deep values use a heap stack of iterators, one
per open container. Raw JSON owned by caller conversions and any manual
clone, formatting or serialization of unchecked values remain host concerns.
