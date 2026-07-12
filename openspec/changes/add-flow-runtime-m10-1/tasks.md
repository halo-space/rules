## 1. Specification and Workspace

- [x] 1.1 Strictly validate the M10.1 OpenSpec proposal, design, and delta specs.
- [x] 1.2 Add the `flows` workspace member without changing the root `rules` package API.
- [x] 1.3 Add focused crate documentation for the orchestration and decision boundaries.

## 2. Definition and Compilation

- [x] 2.1 Add private JSON definition types for entry, nodes, labelled edges, and configuration.
- [x] 2.2 Add caller-owned component factories and duplicate-safe registration.
- [x] 2.3 Compile component configurations and ordered index-based adjacency into immutable plans.
- [x] 2.4 Reject invalid IDs, references, reachability, cycles, unsupported routes, and plan limits.

## 3. Execution

- [x] 3.1 Add owned messages, immutable execution context, routes, emissions, and explicit outcomes.
- [x] 3.2 Add executor-neutral async components and deterministic FIFO scheduling.
- [x] 3.3 Add ordered fan-out, terminal results, runtime route validation, and isolated runs.
- [x] 3.4 Enforce overflow-safe pending, step, and completion limits without partial output.

## 4. Decision Adapter

- [x] 4.1 Add the typed `decision` factory and compile inline Rule IR into `rules::Engine`.
- [x] 4.2 Route serialized rule output through `matched` and `unmatched` outcomes.
- [x] 4.3 Preserve node context when Fact input, rule compilation, or rule execution fails.

## 5. Coverage and Documentation

- [x] 5.1 Test graph validation, factory validation, route declarations, and exact plan limits.
- [x] 5.2 Test deterministic routing, fan-out, terminal behavior, run isolation, and runtime limits.
- [x] 5.3 Test matched, unmatched, and invalid-input decision behavior.
- [x] 5.4 Add a complete example showing a decision node routing to host components.
- [x] 5.5 Update architecture and implementation-plan documentation with the delivered boundary.

## 6. Verification

- [x] 6.1 Run workspace formatting, Clippy, tests, and documentation with warnings denied.
- [x] 6.2 Run strict validation for all OpenSpec changes and specs.
- [x] 6.3 Run `git diff --check` and review file and function responsibilities and naming.
