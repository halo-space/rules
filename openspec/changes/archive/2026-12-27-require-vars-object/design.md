## Wire boundary

Keep Vars responsible for storing, checking and dropping the ordered map.
A private map-only reader owns the envelope. A derived struct accepts positional
arrays even with unknown fields denied. Read the original map directly, reject
unknown names as keys and reject a second variables member before its value.
Construct Vars from the decoded map without cloning or reparsing business data.

## Business boundary

Delegate the contents to the existing fields reader. Preserve literal number
markers, escaped names, feature-dependent number precision, sorted variable
names and duplicate locations. A variable named variables is legal.

## Admission

Decoding an intact structured input does not run admission. The default JSON
text limit includes the two outer containers. Local admission still checks
127 levels per value before measuring the compact nonempty map once. The outer
envelope remains excluded from that charge. An empty table costs zero bytes.
Keep the existing depth-aware cleanup of unchecked values.

## Verification

Compare the prior and new decoders across text, streams, borrowed and owned
values with default, ordered, arbitrary-precision and combined features.
Cover duplicates, first errors, transport depth, local depth, exact and
exceeded map byte limits and empty inputs.
