# Rust Engineering Guidelines

These repository rules are the source of truth for Rust work in `rules`. They
override broader workspace defaults when the requirements differ.

## Project Baseline

- Use Rust 1.97.0 and Edition 2024.
- Keep the crate library-first and preserve the public API shape
  `Engine::from_json(rule_json)?.execute(facts)?` unless an accepted OpenSpec
  change explicitly revises it.
- Use Edition 2024 module files such as `runtime.rs` and `runtime/matcher.rs`.
  Do not create `mod.rs` files.
- Start architecture and behavior changes with OpenSpec and run strict
  validation before implementation.
- Make early design changes directly. Do not add compatibility aliases, dual
  representations, deprecated shims, or migration-only branches unless a
  released compatibility contract requires them.
- Use ASCII by default. Introduce non-ASCII text only when the file and domain
  require it.

## Model Valid States

Make invalid states unrepresentable when a type has mutually exclusive modes or
fields whose legal values depend on one another. Prefer types that let the
compiler enforce the invariant over comments, boolean conventions, and runtime
assertions.

### Use Enums for Domain Modes

Avoid boolean mode arguments whose meaning is known only at the call site.

```rust
// Avoid: `true` and `false` hide domain meaning.
fn match_quantified(expected: bool) {}

match_quantified(true);
```

Use an enum when the values are named domain alternatives.

```rust
enum Quantifier {
    Exists,
    Not,
}

fn match_quantified(quantifier: Quantifier) {
    match quantifier {
        Quantifier::Exists => {}
        Quantifier::Not => {}
    }
}
```

This applies to execution modes, lifecycle phases, strategies, and other
mutually exclusive states. A boolean remains appropriate for an independent
yes/no fact such as `is_empty` or `found`.

### Group Correlated Fields

Avoid structs whose validity depends on keeping a boolean or `Option` in sync
with another field.

```rust
// Avoid: callers can construct combinations with no defined meaning.
struct Lookup {
    shape: Option<KeyShape>,
    buckets: HashMap<Key, Vec<usize>>,
}
```

Represent each legal combination explicitly.

```rust
enum LookupState {
    Empty,
    Ready {
        shape: KeyShape,
        buckets: HashMap<Key, Vec<usize>>,
    },
}
```

Common warning signs include correlated `bool + Option`, `Option + collection`,
multiple optional fields that must appear together, and state tags stored
separately from state-specific data.

### Keep Valid Optional Data Optional

Do not mechanically replace every boolean or `Option`.

- Keep `Option<T>` when absence is a valid state independent of neighboring
  fields.
- `Result<Option<T>, E>` is valid when success-without-a-value has distinct
  semantics, such as selecting an optimization fallback.
- Optional fields in raw deserialization types are valid before validation and
  normalization establish stronger invariants.
- Use booleans for independent binary observations and properties.

The goal is to remove impossible combinations, not to maximize enum usage.

### Validate State Transitions

- Use exhaustive `match` expressions for domain state enums.
- Keep state-specific data inside the variant that owns it.
- Normalize weaker input representations at the boundary before runtime code
  depends on them.
- Add focused tests for each state and important transition, including empty,
  fallback, and error paths.
- Preserve established ordering, short-circuiting, limits, ownership, and error
  behavior when strengthening an internal type.

## Naming and Modules

- Use `snake_case` for functions, methods, modules, and local bindings.
- Use `PascalCase` for structs, enums, traits, and enum variants.
- Use `SCREAMING_SNAKE_CASE` for constants.
- Prefer concise domain names. Do not repeat the containing module or type role
  in every name when qualification already supplies that context.
- Add an abstraction only when it owns a real invariant, removes meaningful
  duplication, or matches an established project boundary.

## Errors and Unsafe Code

- Return typed `Result` errors and use `?` for propagation in library code.
- Do not use `unwrap()` or `expect()` in production library paths when failure
  can be represented. They remain acceptable in tests when the message states
  the tested invariant.
- Every `unsafe` block MUST have an adjacent `// SAFETY:` comment that explains
  why all safety requirements hold.

## Verification

Before completing a Rust change, run:

```bash
RUSTUP_TOOLCHAIN=stable cargo fmt --all -- --check
RUSTUP_TOOLCHAIN=stable cargo clippy --all-targets -- -D warnings
RUSTUP_TOOLCHAIN=stable cargo test
RUSTDOCFLAGS='-D warnings' RUSTUP_TOOLCHAIN=stable cargo doc --no-deps
openspec validate --all --strict
git diff --check
```
