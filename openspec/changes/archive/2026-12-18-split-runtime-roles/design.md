# Design

Convert and validate inputs before the first observer callback. Separate the
plain, observed and explained paths with a private enum. Start only after
validation, notify all selected hits before actions and deliver exactly one
terminal notification around the entire run. Context holds the facts,
payloads and evaluation budget. A separate output collector accepts checked
items, derives counts from committed vectors and checks complete JSON framing
after assignments. No partial decision crosses the error boundary.

Make each expression scope borrow a budget. Use shared construction and
checking code for prepared payloads and runtime values. Keep their limits,
aggregate payload storage and cumulative callback counters distinct. Preserve
short circuiting, lazy variable reuse, error order and limit names.

Keep registration in decision, parse config separately, build once in Factory
and invoke the engine in Run. One error adapter preserves the rule cause for
configuration and execution without affecting ordinary message errors.

P5.4 is an impact review. Record Rust paths, serialized fields and the release
boundary without aliases or an unapproved public rename. Use the current
minimum in both manifests for an independent consumer build and test job.
Keep the development toolchain on stable.
