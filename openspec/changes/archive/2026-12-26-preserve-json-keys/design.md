# Literal keys and numeric tokens

## Boundary

The JSON reader must distinguish actual object members from the synthetic
single-member map a numeric token can present through Serde. Member spelling
alone is insufficient. Isolate the serde_json key protocol, use its typed key
deserialization path for real names and parse numeric payloads as Number
without an intermediate float. Build objects while checking decoded
duplicates, then keep the existing normalization, size and depth checks.

## Definitions

Rule fields carrying untyped data must keep the same interpretation as the
reader. Graph components own their configuration. Give factories the original
normalized value, and let the decision compiler handle its own rule data.
Avoid global substitutions, placeholder keys and extra public parsing APIs.
The cache continues to hash normalized compact JSON.

## Verification

Compare hand-built values against raw and escaped text for special names,
multiple keys and nested arrays. Use real decimals and large integers beside
objects, and run the consumer with and without precision and order preservation.
Retain strict duplicate, size, depth, schema and error-path behavior.
