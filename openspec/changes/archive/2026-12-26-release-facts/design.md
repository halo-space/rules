# Fact ownership

`Fact` can be built with public fields and can outlive any engine. Put its
cleanup at the ownership boundary. Pulling the rest of an iterator for cleanup
would trigger custom code and could hang on an infinite source. Wrapping only
checked input would still miss dropped iterators and borrowed checks.

Keep tree disposal in `json::depth`. Use bounded stack space on ordinary values
and an explicit iterator stack for deep containers. Space for deferred children
must scale with depth, not sibling count. Do not serialize or clone during drop.
Admission only validates requested facts and preserves its first error.

Implement `Fact::into_parts` to transfer type, id and data in that order without
copying. Raw values removed from the fact, replaced through its public fields
or held by custom sources remain the caller's responsibility. Recursive clone,
debug output and encoding of untrusted raw JSON are outside the drop guarantee.
