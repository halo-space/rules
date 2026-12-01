# Design: Add optional path access

`Path` stores one optional marker per segment. The parser accepts `?.field`,
`?[index]`, and `?["key"]` after a path segment. Evaluation uses the marker
only when the current value cannot accept the requested segment; it returns
JSON null instead of an evaluation error. Missing values already resolve to
null and remain missing to presence predicates.

Any path containing an optional segment is excluded from equality Join lookup
extraction because lookup indexes require a strict field path.
