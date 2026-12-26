## Implementation

- [x] Share the depth checks and disposal logic between Message and Vars.
- [x] Validate variable roots in execution and lazy batch preflight without changing message accounting or existing error precedence.
- [x] Test depth boundaries, error context, callbacks, lazy consumption and safe disposal including unpolled work.
- [x] Document ownership, admission order and release impact, and update the issue list.
- [x] Verify the workspace, package contracts, isolated reproducer and specifications.
