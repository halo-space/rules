# Design

`Engine::check_batch` maps the input iterator through `Engine::check`. The
iterator is only pulled when the consumer asks for the next result. A caller
can stop after the first error or collect all admission results.

`Runner::check_batch` uses a lazy `stream::iter(...).map(...)` over messages and
maps each item through `Runner::check`. It checks message bytes and the initial
pending branch only. Variables are not included because they do not affect Flow
admission limits.

Execution batches keep their existing behavior. Engine execution performs the
same check inside each item. Flow execution creates one session per admitted
window item and retains ordered results, bounded pulling and independent item
errors.
