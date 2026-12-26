# Named records

The shared JSON decoder handles syntax, duplicate keys, depth, bytes and key
ordering. It cannot tell which business arrays represent records. Keep the
object requirement local to each definition schema and reuse its error paths.

For rules, validate the root, payload declarations, rules, variables, patterns
and actions before evaluating static expressions. Report the containing rule ID
only when it is provided as a named string. An object with an unknown action
tag keeps its existing action diagnostic.

For Flow, validate the graph, nodes and edges before registration lookup and
factory calls. Only a component owns the schema of its config. The decision
factory delegates its embedded rule definition to the rule compiler and wraps
the relative path once.

Reject the entire non-object record at its own path. Never use positional
members as identifiers or append an inferred field. Keep valid nested values
opaque and avoid creating a second JSON tree. No general ban on arrays belongs
in json::decode.
