# Design

`Records` keeps reverse links for evaluations and frontiers. The dependency
index gains checked removal operations so a lifecycle mutation can remove all
records that read a changed `FactHandle` without scanning unrelated keys.

An update or retract invalidates evaluations whose candidate or prefix contains
the handle, removes dependent frontiers, and rewinds open or later-stopped
frontiers at the handle's ordered candidate position. A retract restarts each
affected prefix from the rewound Pattern. An update routes the live handle
through each matching Pattern entry, so changed predicates and lookup keys
rebuild only the affected branches. An insert keeps existing records and routes
the new handle through the same entry list.

When a path has multiple quantified prefixes, a frontier is rewound only when
the changed handle remains eligible for that prefix after the lookup mutation.
This keeps an unrelated prefix's stopped witness and candidate cursor intact
while still handling fallback scans and lookup-key changes conservatively.

Record changes run inside a State-owned undo log. Every removed, replaced, or
new evaluation, frontier, and Alpha result is logged once. A failed propagation
restores the exact prior maps, reverse links, usage totals, Memory, and lookup
buckets. Successful operations commit the log without retaining stale records.

The existing full path replay remains the cold-load path. Snapshot ordering,
candidate visit accounting, strict errors, quantified witness order, and live
state limits remain unchanged.
