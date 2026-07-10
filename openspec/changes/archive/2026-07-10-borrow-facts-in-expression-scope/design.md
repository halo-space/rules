# Design: Borrowed Fact Expression Scope

## Scope Sources

Expression Scope owns binding names and stores one of two source kinds:

```rust
enum Source<'a> {
    Value(Value),
    Fact(&'a Fact),
}
```

Owned Values support expression unit tests and future non-Fact variables.
Borrowed Facts are used by Matcher and Executor. Scope does not outlive the
facts it references.

## Fact Path Resolution

Fact roots retain the existing projection contract:

- `<binding>.id` reads the Fact envelope ID;
- `<binding>.type` reads the Fact envelope type;
- `<binding>.data...` starts from canonical Fact data;
- `<binding>.<field>...` starts from that field in object Fact data;
- missing fields resolve to null;
- traversal through a non-object returns the existing evaluation error.

Envelope `id`, `type`, and `data` take precedence over same-named flattened
business fields, matching the previous object projection.

When the Path contains fields, traversal borrows intermediate JSON values and
clones only the final value returned by expression evaluation. A root-only Path
materializes the legacy projected object because the whole binding is itself
the requested result.

## Runtime Ownership

Matcher creates borrowed Fact Scope entries for Alpha and Join predicates.
Executor creates the same borrowed entries before evaluating an action, then
drops the borrow before mutating Context facts. Action sequencing remains
unchanged: later actions observe changes made by earlier assign actions.

Fact path resolution belongs to the expression Scope/evaluator boundary.
Matcher no longer exports a projection helper to Executor.

## Scope

Expression results remain owned `serde_json::Value` values. This change avoids
copying entire input facts to construct Scope; it does not introduce a borrowed
public result type or change template rendering.
