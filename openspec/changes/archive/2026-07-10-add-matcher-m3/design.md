# Design: Matcher M3

## Scope

M3 supports condition-only matching:

```json
{
  "id": "high_risk_order",
  "when": [
    {
      "type": "order",
      "as": "order",
      "where": "order.amount >= 10000"
    }
  ],
  "then": []
}
```

## Matching Model

Runtime creates a simple working set from input facts:

```text
fact type -> facts
```

For each rule:

1. Start with one empty binding set.
2. For each pattern, find candidate facts by `type`.
3. Extend binding sets with `as -> fact`.
4. Evaluate `where` expression if present.
5. If at least one binding set remains, the rule is matched.

## Output

M3 writes rule matches to `Output.matched`:

```json
{
  "ruleId": "high_risk_order"
}
```

Binding details are intentionally not exposed yet.

## Future Work

- Hit policy ordering.
- Hit policy.
- Hit output.
- Action execution.
- Optimized alpha/beta networks.
