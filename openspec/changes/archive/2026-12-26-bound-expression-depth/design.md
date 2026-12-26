## Parsing

Use a loop with pending operations and delimiters on a heap-backed stack.
An operand consumes a literal or path, or opens a prefix, group, array or
call. A completed operand reduces pending prefixes and binary operations
before a lower or equal precedence operator. A delimiter finishes a group
or collects one item. Empty lists still check nesting. Function names are
resolved on opening, arity on closing. Path subscripts remain path segments.

## Limits

Keep a syntactic depth counter independent of pending binary operators.
Parentheses add nesting without making nodes. A literal contributes one
level to the tree, and operators and collections add a level above their
deepest child. Enforce the same effective maximum on both so recursive
analysis, cloning and drop cannot inherit an arbitrary depth. The ceiling
of 127 is a language boundary independent of the JSON decoder, even though
the numeric values coincide. Avoid mutating limits used by other phases.

Preserve early byte and token checks, then node count before tree depth.
Use the existing limit names and keep the source location on errors.
No pre-scan, additional worker threads, larger host stacks or dependencies.

## Verification

Compare existing and revised parser behavior on small valid and malformed
expressions. Exercise the default and raised limits on a small worker stack,
including cached compilation, mixed operators, calls, arrays, unary chains,
long binary trees and templates. Check recovery after a rejected input.
