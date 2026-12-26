# Bound owned JSON in rules

## Why

Definition decoding checks depth, but rule admission uses recursive JSON
serialization on arbitrary owned data. A rejected batch item can also drop
a deeply nested sibling. Host results have a similar failure path. An assign
can combine a valid parent path and value into an excessively deep fact.

## What Changes

- Bound fact data and rule expression values to 127 JSON containers.
- Keep configured expression limits independent of fact admission.
- Dispose of rejected, untrusted owned data without recursive destruction.
- Check the combined depth at the target before assignment.

## Impact

Rules may reject previously accepted, deeply nested values. Existing limits,
error types, phase names, callbacks and public signatures are retained. Flow
message ownership and indexed evaluation are separate issues.
