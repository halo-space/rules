# Flow deadline and cancellation

Add an execution-level control contract to the Flow Runner. Callers can pass a
deadline and a shared cancellation token; the runner checks both at node
boundaries and returns structured errors without dispatching more work.
