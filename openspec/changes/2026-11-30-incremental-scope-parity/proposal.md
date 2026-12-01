# Incremental scope parity

Make the internal incremental matcher use the same payload and var
scope semantics as the primary matcher.

The incremental backend must evaluate payloads once per state and evaluate each
rule's vars in declaration order for every candidate scope.
