# Design: Stable Reference Diagnostics

AST traversal already follows expression evaluation structure from left to
right. Reference inspection keeps a `HashSet` only for membership/deduplication
and appends each root to a `Vec` on its first encounter.

The ordered `Vec<String>` is the returned inspection result. Compiler
validation scans it in order and reports the first disallowed root. Alpha/Join
classification checks whether any ordered root belongs to an exposed binding;
it does not depend on set iteration.

This preserves source-oriented diagnostics without introducing an external
ordered-set dependency. Repeated references appear once at their first
position.
