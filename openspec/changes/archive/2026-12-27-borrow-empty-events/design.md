# Empty event admission

## Boundaries

Action payloads and arguments already require objects. Represent their roots as fields, with omission and an empty object both yielding zero fields. Preserve nested templates, explicit invalid inputs, paths and inspection.

Action output owns admission and commit. Check the event count before preparing any record. Borrow the selected rule ID and event name, serialize ruleId, name and payload in the existing order, then materialize owned strings only after successful charging. An empty event is its own complete record. A populated event still previews the empty envelope before rendering fields with a fresh scope.

The executor retains selection and action order, successful action notifications and exactly one terminal callback. Final decision framing, stats and facts still undergo a separate full byte check. Do not memoize escaped byte lengths or aggregate similar events, which could change the first failing write or callback order.

## Measurement

Keep the meter in the host. Compare allocation counts and live peaks separately from uninstrumented time. Use control runs without events and with rendered payloads, include both early count and byte failures, and isolate scope, preview and copying using temporary builds. No machine-specific gates.
