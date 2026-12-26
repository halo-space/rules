# Flow compilation order

## Resolution

Keep input limits, decoding, graph checks and join validation ahead of
registry access. Borrow one factory per node in declaration order. Stop at
the first missing kind, reporting the node id without a runtime step. The
temporary list is bounded by the existing node limit. No factory is cloned
or looked up again, and the runner retains no borrow of the registry.

## Construction

Pair each resolved factory with the corresponding node and outgoing edges.
Call the factory with that node's configuration and immediately index routes
using the returned component. A failure stops later construction. A host
factory can reject configuration and choose routes dynamically, so this
stage cannot promise zero calls or rollback. No new host hook is needed.
