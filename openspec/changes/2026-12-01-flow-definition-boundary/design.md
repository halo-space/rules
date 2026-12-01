# Design

`flows::Limits` gains `max_definition_bytes` with a finite default of 4 MiB.
`Plan::from_json_with_limits` checks the UTF-8 byte length before parsing the
definition, so an oversized input cannot allocate definition structures or
invoke a component factory. The existing resource-limit error carries the
resource name `definition bytes` and the configured maximum.

Flow compilation uses a private serde visitor that builds a JSON value while
tracking object keys. A key repeated in any object, including nested component
configuration, returns the existing `InvalidJson` error code. The visitor is
kept inside `flows` so the orchestration crate owns its input policy without
coupling to the rules compiler's private parser.
