# Design

## Representation

`json::Source<'a>` distinguishes `Text(Cow<'a, str>)` and `Value(Value)`.
Borrow `&str` and `&String` and move a supplied `String` or `Value`. The
conversion is infallible and does not duplicate the text. All entry points
accept the same conversions. Only the input lifetime changes.

## Admission and diagnostics

Compare the original UTF-8 byte length with the caller's ceiling before
parsing. At equality, proceed with strict parsing, decoded key uniqueness,
depth, compact byte accounting and normalization. Owned values continue to
skip raw length and text parsing. The compiler checks the source before
cache lookup. The graph adapter preserves the raw definition error at `$`
and the shared decoder preserves the existing JSON and rule limit names.
Plans, cache entries and error envelopes own their retained data.

## Evidence

Run the same host allocation probe on both implementations. Prepare short
and large oversize inputs outside the measured window. Verify that the error
diagnoses the full original size and that no allocation scales with it.
Test exact boundaries, UTF-8, competing JSON errors, warm caches and factories.
