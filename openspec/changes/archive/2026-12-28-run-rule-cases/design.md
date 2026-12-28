# Rule cases

## Responsibility

The tool loads local files, validates the suite, registers fixed function
responses, compiles the actual rule text and checks actual decisions or
errors. It has no production callbacks, event handlers or command dispatch.
The host owns scenario selection, business data validation and the fidelity
of the stubs. Version comparisons, coverage, Flow and I/O simulation are
separate work. No change to rule JSON, engine execution or published APIs.

## Contract

A suite contains optional stubs and nonempty cases with unique names, facts
and an expectation. Parse bounded JSON, reject ambiguous or empty assertions
and malformed records before preparing static payloads. Stubs may return
a constant JSON value or a fixed failure for a registered name and arity.
Use a fresh compiler using default limits. One invocation uses one set of stubs.

Success cases opt into at least one of matched, updates, events and commands.
Omission skips that channel. An empty array asserts absence. Compare each
declared list in full, including order and repetitions. Matched accepts an
ordered list of selected rule IDs or full Matched records. Other channels
use the public decision records. The runner may identify an update's owner
from successful hit order and the compiled assignment counts.

An error expectation is exclusive. Require a stable code and distinguish
execution from explicitly expected compilation failures. Optionally constrain
the rule ID, phase and source path. Invalid fixtures and stub registration
failures cannot satisfy an expected engine error.

## Diagnostics

Retain the first difference per case in a fixed channel order. Locate array
indexes and escaped object keys, distinguish missing from null, and include
the responsible rule where available. Limit previews of differing values.
Run later cases even after mismatches. Return a JSON summary and separate
statuses for success, unmet expectations and input/tool failures.
