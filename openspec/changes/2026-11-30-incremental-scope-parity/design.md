# Design

`Index` retains the compiled payload definitions and each path terminal retains
the compiled var declarations. `State::load` evaluates payloads once
and stores the resulting values for the lifetime of the state.

Incremental predicate evaluation receives the path's payload values. It builds a
scope from those values, the previous cardinality-one bindings, and the current
candidate. It evaluates only the vars required by the condition and
their earlier var dependencies in declaration order before running
predicates. Action scopes continue to evaluate all vars. The
compiler rejects a var dependency on a binding that is not visible at the
point where the var is used. Alpha predicates that reference vars remain Join
predicates through the existing compiler classification, so cached alpha
results do not capture a candidate-dependent var value.
