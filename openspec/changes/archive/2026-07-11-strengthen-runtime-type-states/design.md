# Design: Strengthen Runtime Type States

## Quantified Matching Mode

Add a private matcher enum with only the modes accepted by quantified matching:

```rust
enum Quantifier {
    Exists,
    Not,
}
```

`match_alpha_quantified` and `match_quantified` accept `Quantifier` rather than
an `expected: bool`. Call sites therefore state domain intent directly, and the
functions cannot accidentally receive the unrelated cardinality `one` mode.

The result is selected with an exhaustive match over `Quantifier`. A local
boolean may still record whether a candidate was found because that boolean is
an independent observation, not a mode with hidden meaning.

## Join Lookup State

Keep lookup descriptors on `JoinLookup` and move the correlated shape and
buckets into one private state enum:

```rust
enum LookupState {
    Empty,
    Ready {
        shape: KeyShape,
        buckets: HashMap<JoinKey, Vec<usize>>,
    },
}
```

`Empty` represents a successfully built lookup over zero candidates. `Ready`
always contains both the non-optional key shape and its buckets. The type can no
longer represent missing shape with populated buckets or present shape without
the associated bucket collection.

`JoinLookup::build` handles an empty candidate slice before key construction.
For a non-empty slice, it builds the first candidate key to establish the shape,
then validates and inserts the remaining candidates. Candidate visits retain
their existing order and budget accounting.

`JoinLookup::candidates` returns the empty slice immediately for `Empty`, without
probing previous bindings. `Ready` builds a probe key, validates its shape, and
returns the matching bucket as before.

## Valid Optional State

`JoinLookup::build` continues to return `Result<Option<JoinLookup>, Error>`:

- `Err` means resource-limit or runtime failure.
- `Ok(None)` means lookup optimization is unavailable and ordered scanning must
  be used.
- `Ok(Some(JoinLookup { state: Empty, .. }))` means optimization is valid and
  proves there are no candidates.

These meanings are independent and valid, so collapsing this `Option` would
lose an intentional fallback state rather than remove an invalid one.

## Rust Guidelines

Add a repository `AGENTS.md` that points to `docs/rust-guidelines.md`. The
guidelines establish the project baseline and require invalid states to be made
unrepresentable when fields or mode flags are correlated. They also document
where booleans and `Option` remain appropriate, so this principle is applied by
judgment instead of mechanical rewriting.

## Semantic Guardrails

- No public API or Rule IR changes.
- No compatibility aliases or dual representations.
- No change to matching, binding, Hit, or action order.
- No change to predicate short-circuiting or strict expression errors.
- No change to candidate-visit accounting or other limits.
- No change to ordered-scan fallback or execution-local ownership.
