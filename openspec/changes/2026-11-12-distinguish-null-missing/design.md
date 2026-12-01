# Design: Distinguish null and missing expression paths

The parser recognizes the three functions as one-argument builtins. Their
argument SHALL be a path expression, so the compiler can inspect the original
path instead of losing presence information after normal value evaluation.

`exists(path)` returns true when the path resolves to an existing field,
including an explicit JSON null. `is_missing(path)` returns true only when the
path or one of its parent fields is absent. `is_null(path)` returns true only
when the path exists and its value is JSON null. Envelope paths (`id`, `type`,
and `data`) follow the same rules.

Ordinary path evaluation remains unchanged: missing paths evaluate as JSON null
and therefore `path == null` remains true for both missing and explicit null.
New predicates are the supported way to distinguish them.
