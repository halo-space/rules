# Design

Each error type remains responsible for its own runtime behavior. `Error::info`
creates an owned `error::Info` value with no references to runtime state. The
snapshot derives `Serialize` and `Deserialize`, so a host can send it through
JSON, RPC or a message envelope and reconstruct the same diagnostic fields.

Rules `Info` contains `code`, `message`, `path`, `ruleId` and `location`.
Flow `Info` contains `code`, `message`, `node`, `step`, an optional nested rules
`source`, and optional join provenance. Codes use snake case and object fields
use camel case. Optional fields stay present as `null` in the default Serde
representation, which makes the envelope shape explicit.

No `retryable` flag is added. Retryability depends on the host operation,
external side effects and idempotency key, so encoding it in a generic error
snapshot would violate the framework boundary.
