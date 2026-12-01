# Design

`State::rebuild_paths` continues to seed leading quantified frontiers, then
starts `visit_entry` only for Pattern position zero. `walk` already advances
through later Patterns in source order, so a complete path receives every
mode-one candidate, quantified witness/frontier transition, evaluation record,
dependency link, and terminal prefix from that single entry traversal.

When the entry is a leading `not`, its frontier is settled in candidate order
before downstream propagation. If it remains active, the same ordered walk
continues once from the next Pattern with an empty prefix. This covers
consecutive leading `not` Patterns and later mode-one candidates without
starting an independent entry for every Pattern position.

The previous per-Pattern entry loop remains available to lifecycle propagation
when a newly inserted Fact arrives at a later Pattern. Full rebuild and live
insert therefore share the same walk and storage semantics while using the
minimum entry set for their respective operations.

No records are deduplicated by changing their keys or order. Existing
`PropagationStates` prefix deduplication, `max_visits`, `max_bindings`,
`max_evaluations`, `max_frontiers`, dependency limits, strict error ordering,
and transaction rollback remain the controlling boundaries.
