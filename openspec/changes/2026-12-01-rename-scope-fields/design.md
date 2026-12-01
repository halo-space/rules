# Design

`payloads` replaces the RuleSet `globals` field and compiled payload type.
`vars` replaces the Rule `localParams` field and compiled var type.
The rename is applied to public JSON input, internal Rust names, limits,
diagnostic paths, examples, and documentation. No compatibility aliases are
accepted.
