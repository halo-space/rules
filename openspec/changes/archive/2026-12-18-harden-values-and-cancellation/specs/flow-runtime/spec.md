## ADDED Requirements

### Requirement: Awaitable cooperative cancellation

A token SHALL notify all current waiters and resolve subsequent waits immediately. Dropping a waiter SHALL leave other waiters intact. Components SHALL be able to await the shared token through their invocation context.

#### Scenario: Waiting component

- **WHEN** cancellation fires during an asynchronous wait
- **THEN** the component can finish cooperatively and no later node starts
