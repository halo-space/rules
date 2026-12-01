# Reuse unaffected incremental derived state

Affected-path lifecycle mutation currently clears every evaluation and frontier
for a selected path, then replays all live candidates. Preserve records whose
prefix and candidate do not depend on the changed FactHandle, invalidate only
the dependent records, rewind affected quantified cursors, and propagate the
changed entry locally.

The change remains internal to the test-only incremental matcher. It keeps the
public Engine backend and lifecycle API unchanged.
