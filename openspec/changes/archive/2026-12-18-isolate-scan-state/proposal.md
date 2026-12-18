# Isolate scan state and measure shared work

## Why

Compiling a rule repeatedly copies every payload name. Ordinary executions pay
for incremental mutation history. Eviction scans the entire plan cache while
holding its mutex. Faster branch admission could change observable side effects.

## What Changes

Address P3.1 through P3.4. Borrow definition names, separate ordinary facts
from revisions, move three incremental-only limits out of the public Limits
type and measure eviction and scheduling choices. Preserve decision semantics
and the documented group boundary for side effects.
