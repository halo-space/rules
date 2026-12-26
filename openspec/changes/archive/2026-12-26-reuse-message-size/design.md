# Message measurement

Message owns an immutable payload and metadata map. A successful compact
encoding after both depth checks establishes its exact byte count and safe
ordinary disposal. Store only that count in a private thread-safe slot.
Clones preserve it. Exclude it from serialization, deserialization,
equality and debug output. Extraction consumes the message. Reassembly,
including joins, starts with no measurement.

Compare the count with the caller's limit at every use. If a new ceiling
is smaller than a known length, run the bounded writer to retain the
original first-excess byte diagnostic. Never record partial counts, errors,
admission decisions, reservations or runner limits. Preflight and execution
each perform their own admission. Group staging and buffer reservations
continue to count all messages, including each fan-out copy.

Only fully measured messages can skip the disposal depth walk. Unchecked,
rejected, cancelled and unconsumed data retain the bounded disposal path.
No shared table, address identity test or background work is required.

Use a transparent envelope over the serializable parts. This also ensures
that Serde in-place deserialization replaces the whole message on success.
Skipping only the size field while updating individual payload or metadata
fields in place could retain a stale measurement, even on a failed decode.
