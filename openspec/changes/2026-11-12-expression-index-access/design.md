# Design: Add expression index access

`Path` gains typed segments: identifier fields, numeric array indexes, and
quoted object keys. The parser accepts indexes after a root or field segment
and requires a closing bracket. Numeric indexes must be non-negative integers.

Value evaluation traverses objects for field/key segments and arrays for index
segments. Missing keys, out-of-range indexes, and indexing through null return
ordinary `null`; indexing a scalar returns an expression evaluation error. The
presence predicates classify missing and explicit null using the same traversal.

The existing compiled equality lookup representation remains field-only. A
path containing an index is still fully valid for expression evaluation but is
not extracted into a Beta lookup optimization.
