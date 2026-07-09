# Design: Action Executor M5

## Runtime Flow

```text
Engine::execute
  -> matcher
  -> hits
  -> policy
  -> executor
  -> output
```

## Supported Actions

### assign

```json
{
  "type": "assign",
  "target": "order.riskLevel",
  "value": "'high'"
}
```

M5 evaluates `value`, writes it to the bound fact, and appends an
`updatedFacts` record.

### event

```json
{
  "type": "event",
  "event": "RiskDetected",
  "payload": {
    "orderId": "{{order.id}}"
  }
}
```

M5 evaluates payload templates and appends an event.

### invoke

`invoke` is parsed and validated as an action type, but execution returns
`InvokeActionNotRegistered` until an action registry is added.

## Hit Bindings

Matcher records bindings as:

```text
binding name -> fact index
```

This avoids borrowing facts across runtime stages and lets executor mutate the
selected facts safely.

## Future Work

- Action registry.
- Function registry.
- Rich template rendering.
- Action error policy.
