# Change: Reject Invalid Null Fields

## Why

Canonical JSON Rule IR distinguishes an omitted optional field from a field
whose declared type does not include null. The current serde `Option<T>`
representation accepts explicit null as absence, so invalid values such as
`mode: null`, `enabled: null`, `where: null`, and `payload: null` can
bypass strict schema validation.

Only fields explicitly declared nullable, currently `agendaGroup` and
`activationGroup`, should accept null.

## What Changes

- Deserialize optional non-null Rule IR fields with a missing-field default that
  rejects explicit null.
- Preserve intentional null support for `agendaGroup` and `activationGroup`.
- Reject null event payload and invoke args rather than treating them as absent.
- Add table-driven validation coverage across rule-set, rule, pattern, and
  action fields.
- Clarify the Canonical Rule IR field table and current public Hit output.

## Impact

- Affected code: Raw Rule IR and Pattern/Action input deserialization.
- Affected tests and docs: strict validation tests and Rule IR documentation.
- Valid Rule IR, public API, matcher, expression, policy, action, cache, and
  output semantics do not change.
- No compatibility representation is retained because schema `1.0` remains
  under early development.
