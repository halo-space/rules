# Design

`Vars` owns the immutable business variable map supplied to one run. It is
used by `Runner::run_with` and by each `(Vars, Message)` item in `batch_with`.
`flow::Node` borrows one `Vars`, one `run::Options`, and the current node id and
step for the duration of a component call.

The names follow the responsibilities. `Vars` is data supplied by the caller,
while `Node` is execution metadata supplied by the runner. Components use
`Node::get`, `Node::vars`, `Node::node_id`, `Node::step`, `Node::cancelled` and
`Node::check`. The root `Vars` exposes `new`, `get`, `values` and conversion
from a `BTreeMap`.

The public names are changed directly. No alias keeps the ambiguous
`Context` names available.
