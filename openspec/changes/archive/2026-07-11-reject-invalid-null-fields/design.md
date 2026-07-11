# Design: Reject Invalid Null Fields

## Boundary Representation

Keep Raw fields as `Option<T>` after deserialization because absence remains a
valid input state. Add a serde field helper with this behavior:

- missing property: use `Option::None` through `#[serde(default)]`;
- present valid value: deserialize `T` and store `Some(T)`;
- present null: deserialize as the declared `T`, which rejects null for
  string, boolean, and integer fields.

For optional JSON object fields such as event payload and invoke args, the
helper preserves a present `Value::Null` as `Some(Value::Null)`; existing
object validation then rejects it. This keeps structural type checks in the
normalization boundary.

## Nullable Fields

`agendaGroup` and `activationGroup` continue using normal `Option<String>`
deserialization. Their schema explicitly permits string or null, and non-null
values remain rejected as unsupported runtime options.

All other optional scalar fields are optional but non-null:

- RuleSet: `version`, `name`, `description`, `mode`, `hitPolicy`;
- Rule: `name`, `description`, `enabled`, `salience`, `noLoop`;
- Pattern: `where`, `cardinality`;
- Action: `payload`, `args`.

## Error Contract

Explicit null in a non-null field fails during Rule IR deserialization or
normalization with `InvalidSchema`. Rule-nested failures retain the active rule
ID when they pass through the existing Pattern/Action input boundary.

## Guardrails

- Missing fields retain all existing defaults.
- Explicit null remains accepted only where the schema says `string/null`.
- No public Rust types or Engine APIs change.
- No matcher, expression, action execution, caching, or resource-limit behavior
  changes for valid input.
