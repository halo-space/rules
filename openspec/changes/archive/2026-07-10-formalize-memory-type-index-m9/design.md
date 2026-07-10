# Design: Memory Type Index M9

## Ownership

```text
Engine::execute
  -> Context
     -> Memory
        -> facts: Vec<Fact>
        -> facts_by_type: HashMap<String, Vec<usize>>
  -> matcher reads Memory
  -> executor updates fact data through Context
```

Memory is created once for each execution and dropped with the Context. It is
not stored in `Plan`, `Engine`, or `Cache`.

## Index

Each type maps to positions in the fact vector. Positions preserve input order
and remain the identifiers used by hit bindings and action execution.

```text
user  -> [0, 3]
order -> [1, 2]
```

A missing type returns an empty candidate slice without allocating.

## Mutation Invariant

Matching uses the input snapshot. Selected actions execute later and may update
fact data through `assign`, but Rule IR validation prevents assignment to fact
`type` and `id`. Therefore the type index remains valid for the full execution.
Actions do not trigger rematching.

## Algorithm Boundary

This change formalizes ownership of the type index that the M3 matcher already
built locally. It does not introduce Alpha condition caching, Beta join indexes,
incremental matching, Rete, or Phreak behavior. Those remain later M9 steps.
