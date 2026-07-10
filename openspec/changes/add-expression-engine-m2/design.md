# Design: Expression Engine M2

## Scope

M2 builds the smallest useful expression engine for rule conditions.

Supported examples:

```text
order.amount >= 10000
order.status == 'paid'
order.amount >= 10000 && order.status == 'paid'
!(user.level == 'blocked')
```

## Pipeline

```text
source string
  -> tokens
  -> AST
  -> eval with scope
  -> JSON value
```

## AST

The AST contains:

- `Literal`
- `Path`
- `Unary`
- `Binary`

M2 does not include function calls or arithmetic.

## Evaluation Scope

The evaluator receives a JSON-backed scope:

```text
binding name -> serde_json::Value
```

For example, `order.amount` reads the `amount` property from the JSON value
bound to `order`.

## Type Rules

- Logical operators require booleans.
- Ordered comparisons require both sides to be numbers or both sides to be
  strings.
- `==` and `!=` compare scalar JSON values directly.
- Missing object fields evaluate to `null`.
- Accessing a field on a non-object value is an evaluation error.

## Future Work

- Compile pattern `where` expressions in the rule compiler.
- Add matcher integration.
- Add pure expression functions when function-call syntax is introduced.
- Add templates for action payloads.
- Add arrays, objects, indexing, and safe navigation.
