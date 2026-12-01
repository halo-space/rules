# Design

The Rule IR keeps the external `schemaVersion` JSON key because it identifies
the document format. Internal code represents it as `schema::Version`, with
the schema module owning parsing and supported-version validation.

RuleSet `hitPolicy` becomes `policy`. Pattern `cardinality` becomes `mode` and
the internal `Cardinality` type becomes `Mode`. Rule `salience` becomes
`rank`. Decision updates and execution statistics use `updates`. Statistics
use the concise fields `rules`, `patterns`, `visits`, `bindings`, `hits`,
`actions`, `events`, and `commands`.

Flow execution context becomes `flow::Context`. Run controls live under the
`run` module as `run::Options` and `run::Cancellation`. `Emission` becomes
`Emit`. `Completion`, `Output`, `Registry`, `Runner`, `Component`, and `Plan`
keep their names.

Implementation modules use `foo.rs` with a `foo/` directory for submodules.
No `mod.rs` files are introduced. Files are split when a type owns a distinct
domain responsibility, while existing pipeline boundaries remain
`Raw -> Typed -> Compiled -> Plan`.
