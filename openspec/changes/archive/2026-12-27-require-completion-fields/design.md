## Wire boundary

Keep the enum and its serializer in output/completion.rs. Isolate the map reader
in output/completion/wire.rs. A derived tagged enum buffers message content and
can obscure literal number-marker keys. Read each field from the original map,
with Message and Route owning their existing validation. Avoid a second JSON
tree and do not change field order or the output budget.

## Error order

Reject unknown and repeated names as they arrive. Check a present route using
Route even if the tag is later. Null is a present invalid route. Report a
conflict between a valid route and complete at the field that establishes it.
When the route is first, the conflicting type is the first point at which the
variant is known. A missing required field has no key in the stream, so report
the containing record and name the missing field. Leave message subpaths intact.

## Verification

Reproduce the accepted malformed shapes and imprecise route paths before the
change. Compare both variants across all field permutations under default,
ordered, arbitrary-precision and combined JSON features. Check text, streams,
owned and borrowed values, nested indices, escaped and duplicate keys, invalid
labels, business keys, number precision and compact wire order.
