# Flow inspection

## Boundaries

A single preparation path decodes text or owned JSON, reads the schema and validates the graph with compile limits. Both paths resolve every kind before checking any registered node. Construction continues to build and check one node at a time in source order.

Inspection can omit a registry for diagram editing. With a registry it reads only the registration kind. A bound handler has fixed routes and a library-defined configuration check. Inspection reuses that check and the existing route index. Registered factories, including rule nodes, are opaque. No factory, user handler, embedded rule compiler or host function runs during inspection. Deferred nodes can still fail during construction before an error visible in a later static node.

## Output

Return a typed, serializable view in definition order. Keep ordered graph edges, declared join order, explicit exits, and for checked nodes all declared routes and actual untargeted routes in declaration order. Borrow fixed labels from the registry. Discard configuration and source JSON. A checked terminal has empty routes. Unknown or deferred declarations remain distinguishable from an empty route set.

## Alternatives

Building throwaway components would run host code. A parallel schema or component-specific guesses could drift from real construction. A separate validation API would duplicate the same work. The graph result can be discarded when only validation is needed.
