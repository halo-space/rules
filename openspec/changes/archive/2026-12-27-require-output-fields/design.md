# Flow output boundary

Use the existing Flow record reader for map admission. Let Serde check required fields, repeated names, unknown names and value types against the named fields. Deserialize the nested Stats and the original sequence of Completion records directly. A second generic JSON tree would obscure source positions, duplicate keys and arbitrary-precision number tokens.

Each record owns its own field contract. The output requires id, stats and completions. The counters require steps, emits and completions. The former completions is a list and the latter is a count. Do not infer counters, validate execution history or close the payload and metadata namespaces.

Preserve the first error reached in input order. A path-aware reader identifies an unknown key before consuming its value, a positional record at its container and a malformed counter at its field. Missing and repeated fields retain the containing path and field name in the diagnostic. Preserve indices and source positions as nested errors propagate.

Compare compact output bytes across field permutations and feature combinations against the pre-change implementation. Verify unknown, missing, duplicate and malformed fields from text and intact structured values. Keep all validation in the reader so the runner and output byte budget remain untouched.
