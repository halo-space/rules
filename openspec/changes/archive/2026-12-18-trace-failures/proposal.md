# Trace failures and clarify runtime metrics

## Why

A failed expression should identify its exact input. A host needs to distinguish the source of a join failure from its target and to observe async completion independently from ordered routing. Successful emitted events should identify their rule.

## What Changes

Address P4.1 through P4.6. Locate nested template failures and join inputs, emit rule IDs, add Flow observation, expose bounded failure steps and distinguish declared patterns from reached stages. This changes the candidate rule Event schema and explain error type. Do not add a compatibility representation. Leave normal execution results and scheduling intact apart from the added event field.
