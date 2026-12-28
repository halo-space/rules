# Wake suspended Flow calls

## Why

A component can return Pending forever without scheduling another poll.
Entry and dispatch checks then miss both a deadline and explicit cancellation.
A 30 ms deadline remained pending even on a manual poll after 130 ms.

## What changes

- Watch suspended component futures for an absolute deadline and a shared
  cancellation signal, including branches and ordered batch items.
- Keep the host in charge of the executor, I/O timeout and external effects.
- Provide a runnable example and check lifecycle, ordering and cleanup.

## Impact

A suspended component can now be dropped at a control boundary. Components
must be safe to drop. No new public options, error codes or JSON fields.
