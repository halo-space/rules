# Array equality

## Evaluation

Leave expression scheduling and the collection of evaluated items unchanged.
Finish the left operand, reserve its pending bytes, then evaluate the right
operand. Keep logical byte and depth checks for each occurrence even when two
items borrow the same input. Preserve eager failures and outer boolean skips.

## Comparison

Reuse the membership comparator for pairs involving completed literal arrays.
Compare shape before children, stop at the first difference or reached type
error, and preserve left and right order. Use the ordinary iterative comparison
for JSON pairs, including object ordering and exact numeric behavior. Negate
only the successful result for inequality. Do not force lazy variables early,
cache comparison results or assume identical references are always comparable.

## Measurement

Use an independent host tool. Measure allocation calls and peak additional
live bytes separately from uninstrumented latency. Include repeated fields,
nested data, mismatching lengths, direct JSON arrays, scalar and membership
controls. Run paired samples on the same machine and record tradeoffs.
