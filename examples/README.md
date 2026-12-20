# Examples

Start with `complete_workflow`. It separates Rule JSON, Facts, and Rust host code
and demonstrates the complete compile-to-decision lifecycle. The smaller examples
are focused references for individual public capabilities.

| Example | Covers |
|---|---|
| `complete_workflow` | Rules/Facts files, Limits, Plan Cache, multi-Fact composite Join, `exists`/`not`, actions, and Decision consumption |
| [`batch`](batch.rs) | Compile a JSON value directly and run independent order decisions with per-item error handling |
| [`order_business`](order_business.rs) | Order risk, discount assignment and host command output |
| `basic` | `Engine::from_json`, `Fact`, and `Engine::execute` |
| `expression` | Arithmetic, membership, and built-in pure functions |
| [`explain`](explain.rs) | Validate a definition, inspect dependencies, compare reached stages and handle a failed comparison |
| [`functions`](functions.rs) | Register a pure function, set limits and reuse it in a payload and a pattern |
| `scopes` | payloads, vars, and action output |
| `presence` | Safe paths plus the difference between missing and null |
| `observer` | Execution lifecycle events for metrics and tracing |
| `errors` | Compile-time references and structured action diagnostics |
| `operators` | Every unary and binary expression operator |
| `joins` | Multi-Fact matching and composite equality Join lookup |
| `mode` | `exists` and `not` pattern mode |
| `policy` | `all`, `first`, `priority`, and `unique` |
| `actions` | `assign`, `event`, and command-producing `invoke` |
| `cache` | Caller-owned Plan cache and execution isolation |
| `limits` | Explicit execution resource limits and errors |

Run one example from the repository root:

```bash
RUSTUP_TOOLCHAIN=stable cargo run --example complete_workflow
RUSTUP_TOOLCHAIN=stable cargo run --example basic
RUSTUP_TOOLCHAIN=stable cargo run --example batch
RUSTUP_TOOLCHAIN=stable cargo run --example order_business
RUSTUP_TOOLCHAIN=stable cargo run --example operators
RUSTUP_TOOLCHAIN=stable cargo run --example explain
RUSTUP_TOOLCHAIN=stable cargo run --example functions
RUSTUP_TOOLCHAIN=stable cargo run --example scopes
RUSTUP_TOOLCHAIN=stable cargo run --example presence
RUSTUP_TOOLCHAIN=stable cargo run --example observer
RUSTUP_TOOLCHAIN=stable cargo run --example errors
RUSTUP_TOOLCHAIN=stable cargo run --example joins
RUSTUP_TOOLCHAIN=stable cargo run --example mode
RUSTUP_TOOLCHAIN=stable cargo run --example policy
RUSTUP_TOOLCHAIN=stable cargo run --example actions
```

Compile every example:

```bash
RUSTUP_TOOLCHAIN=stable cargo test --examples
```
