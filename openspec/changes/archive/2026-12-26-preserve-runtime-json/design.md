# Runtime JSON ownership

Use `json::field` as a Serde callback on a single JSON field. It reuses the
definition reader and its key classifier without reparsing text, sorting
objects or applying document budgets. `json::decode` remains the bounded
document API. Flow owns its string-keyed variable and metadata maps and reads
each value through the adapter. Duplicate decoded names are errors.

Rules apply the adapter at facts, events, updates and commands. Decision
composition needs no special decoding. Flow reads the message while the
original deserializer can still distinguish literal keys from numeric tokens.
The derived internally tagged enum buffers untyped data and loses this signal.
Preserve the wire tag, route validation and existing output structure.

Test direct JSON text, owned and borrowed structured data, exact numbers,
escaped and repeated keys, both completion variants and a full decision
through Flow. Check default, ordered, precise and combined consumers.
