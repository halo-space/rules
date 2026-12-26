# One admission path for borrowed and owned batches

## Ownership

Use a sealed `run::Check` item bound, following the rule preflight pattern.
Every `Into<run::Input>` item keeps its existing conversion, performed once
on request. Built-in borrowed forms delegate directly through `run::View`.
The synchronous `Runner::check` and execution signatures stay unchanged.
There is no conversion from borrowed messages to owned input, no additional
batch method, and no host extension point for bypassing admission.

## Scheduling and limits

Map the source stream one item at a time. The stream may hold the source
iterator but only results leave each check. Returning an error does not end
the stream. Dropping it does not pull or convert further items. Reuse the
existing entry admission and diagnostics for pending slots, payload and
metadata depth, message and buffer bytes, variable depths and variable bytes.
A later execution validates its actual input again. Immutable message length
caching is unchanged. Do not start components, poll controls or allocate a
batch execution window.

## Evidence

Exercise retained values with deep JSON, mixed outcomes, comparison to
single checks and execution, custom owned conversions, and early stream drop.
Compare host allocation counts against cloning per item without imposing a
machine-specific threshold.
