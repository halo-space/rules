## Measurement

Count containers from the root of the payload and separately from each metadata
value. A scalar has depth zero. The Message envelope and metadata key map are
transport structures. A join adds one payload array and leaves metadata intact.
Use 127 levels, consistent with rules data. Stop at the first excessive
container, before serde encoding, fan-out cloning or join comparison. Measure
the complete envelope as before for byte budgets.

Keep the depth walk and disposal in a private Flow module. The separate
publishable crates need no new public JSON utilities. Centralize measurement
in Message so queue admission, completion and concurrent staging stay aligned.
Keep choice of routes, pending and completion counts, cancellation, group
failure order and join error attribution in the runner.

## Ownership

Constructors preserve input values. Borrowed preflight cannot consume them.
Message owns disposal even if the caller drops a future, a stream or the
remaining emissions before validation. Bound recursive traversal and use a
heap stack of child iterators for excessive trees, with no allocation on
ordinary disposal. Extraction transfers the original values to the caller.
Host conversions, arbitrary iterator storage, variables and operations that
hosts perform on unvalidated JSON are outside this admission contract.
