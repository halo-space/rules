## Validation order

Keep JSON, schema, limit, graph and join checks in their existing order.
Then inspect nodes in declaration order and each unhandled list by source
index, independent of entry, edge order and strict mode. Check the label
using the same nonempty trimmed rule as Route. Reject a matching outgoing
edge or a repeated label on the same node. Incoming edges and other nodes'
routes are independent. Keep the node ID and nodes[i].unhandled[j] path.

## Ownership

Graph validation owns checks that use only definition data. Use borrowed
labels and per-node membership checks without scanning all edges for each
exit. Preserve original order for diagnostics and avoid retaining validation
state in the plan. All registrations must still resolve before construction.

The route compiler needs the built component. Keep duplicate component
routes, unsupported edge labels, unknown explicit exits and strict coverage
in that order. Report the first unknown exit by input position and missing
strict coverage in component declaration order. Stop before the next factory.

## Verification

Compare text and structured definitions in both modes. Count host factory
calls for invalid late nodes, competing errors and retries. Check code,
message, path, node, lack of execution step, error snapshot round trips,
connected fan-out and unchanged successful routing.
