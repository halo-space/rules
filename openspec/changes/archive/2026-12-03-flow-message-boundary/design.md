# Design

`flows::Limits` gains `max_message_bytes` with a finite default of 4 MiB. The
size is the UTF-8 byte length of the Serde JSON representation of one
`Message`, including both `payload` and `metadata`.

`Runner` checks the entry message before dispatch. It checks every message
returned by a component before dispatching emitted routes or recording a
completion. Route validation keeps its existing precedence, and a message is
checked before any queue or completion mutation. Fan-out reuses the same
validated value and keeps the existing pending-branch limit.

The message module owns serialization-based size validation. The runtime keeps
metadata unchanged and returns `ResourceLimitExceeded` with the resource name
`message bytes` when the boundary is exceeded.
