# Reject unknown error fields

## Why

Misspelled optional fields such as `ruleID` and `sourcee` currently disappear on read. A valid-looking snapshot can lose the only rule or cause needed to investigate a failure. No discriminator distinguishes an unknown future field from a typo.

## What Changes

- **BREAKING** Require named objects with exactly the declared field vocabulary for rules and Flow error snapshots and their nested records.
- Continue accepting older snapshots that omit optional fields. Preserve field order, omission, nulls and existing error sources on write.
- Keep version negotiation and host extensions outside the framework snapshot. Upgrade readers before emitting new fields.

## Impact

Affects the error contract, rules and Flow Serde readers, documentation and external contract tests. No changes to execution, error creation or emitted JSON.
