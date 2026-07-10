# Design: Harden Rule IR Runtime

## Strict Loading

JSON syntax errors return `JsonInvalid`. Structural and semantic errors return
`SchemaInvalid`. Unknown fields are rejected at every currently supported
RuleSet, Rule, Pattern, and Action boundary.

Missing or empty `when` is invalid. The runtime does not currently expose an
unconditional-rule form.

## Supported Semantics

- `mode`: `stateless` only.
- `schemaVersion`: `1.0` only.
- Pattern cardinality: `one`, `exists`, and `not`.
- Rule `enabled`: disabled rules are validated but omitted from the Plan.
- `imports`, `globals`, `localParams`, Agenda groups, activation groups, and
  `noLoop: true`: rejected until implemented.

`exists` and `not` use their pattern binding only while evaluating the pattern.
They do not expose a concrete fact binding to later patterns or actions.

## Compile-Time Expressions

The compiler validates every expression root against bindings visible at that
point in the rule. References to later or unknown bindings fail compilation.

Event payload and invoke args are recursively compiled into typed templates in
the Plan. Runtime execution evaluates AST nodes and does not parse templates.

## Runtime Input

Facts require non-empty `type` and `id` fields and object-shaped `data`. Invalid
facts return `FactInvalid` before matching or action execution.

Integer-to-integer ordered comparisons use exact signed/unsigned comparisons.
Mixed integer/floating-point comparisons preserve the exact integer operand
instead of converting both operands to `f64`. Floating-point-to-floating-point
comparisons retain JSON floating-point behavior. Equality between different
JSON types is an evaluation error; there is no implicit conversion.

## Internal Pipeline

`Typed` contains typed patterns, actions, cardinality, and hit policy rather
than raw JSON values. `Compiled` adds expression and template ASTs. `Plan` owns
the final rule-set identity, typed policy, and compiled rules consumed by the
runtime.
