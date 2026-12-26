# Design

`json::Source` represents either owned text or an owned `serde_json::Value`.
`json::decode(source, max_bytes)` is the only public JSON utility. Text is
checked for duplicate decoded keys before serde can discard them. Both input
forms then use the same depth, compact-size and recursive object ordering path.

The function returns `rules::Error`, with invalid syntax and duplicate keys
classified at the JSON boundary. Flow maps that error once to its own error
code. The rules compiler keeps its existing rule-byte location and schema
mapping through private helpers, so public API consolidation does not move
schema validation into the JSON module.

The public source enum owns its input to avoid borrowed values crossing the
boundary. `From<&str>`, `From<String>` and `From<Value>` keep call sites short.
