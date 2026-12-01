# Deduplicate complete path rebuild propagation

Reduce the repeated work in incremental affected-path rebuilds. The current
rebuild starts propagation once for every Pattern stage, even though a complete
path can derive every later stage from its entry propagation. Rebuilding once
from the entry preserves the settled state while removing duplicate walks over
the same prefixes and candidate records.

The change remains internal to the test-only incremental matcher. It does not
alter live insertion routing or the public Engine backend.
