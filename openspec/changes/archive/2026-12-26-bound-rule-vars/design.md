## Scope

Count compact JSON bytes for each value a slot must own. A root fact
projection, identity text, literal, newly computed array, host result or copy
from a local slot costs its encoded value. Immutable input references cost
zero. A bare alias shares its source. Neither keys nor internal slot metadata
are serialized as part of the value.

## Decisions

- A 32 MiB default matches the existing input and decision defaults while
  allowing several 8 MiB results. Hosts can lower it independently. Zero
  permits only borrowed results. This is a logical size limit, not a heap cap.
- Reuse checked compact encoding. Check the single value and all evaluation
  prerequisites first. Charge after evaluation but before taking ownership of
  a local projection. Never publish an unsuccessful store.
- Keep accounting with the slot table. Each candidate reset clears both the
  sparse write order and its charge. Each action creates a fresh table. Calls
  remain charged to the execution. Plan cache reuse cannot transfer usage.
- Report the source of the failing store even after its read frame was popped.
  Preserve errors raised earlier by inner expressions.

## Non-goals

No static payload changes, no host allocation accounting and no change to Flow
Vars. Temporary operand frames can accumulate before a result is stored. They
have a different lifetime and are tracked separately under P0.2.
