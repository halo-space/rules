# Check action slots before evaluation

## Why

Output counts are currently checked on append. With zero updates, the first
assign can call a registered function and change working memory before it
fails. Events and commands can also spend template and callback budgets
after their output limit has been reached.

## What Changes

- Check one update, event or command slot when its action is reached.
- Preserve the ordering of prior errors, selected hits and successful actions.
- Derive counts from appended items and keep byte checks independent.
- Clarify that evaluating an invoke argument may call a registered pure
  function, while dispatching the emitted command belongs to the host.

## Impact

An exhausted count takes precedence over errors inside the same action.
Public Rust signatures, JSON fields, limit names and defaults stay unchanged.
