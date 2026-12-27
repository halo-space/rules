# Binding identity on input

## Scope

One private model adapter reads the ordered fact-reference maps of Matched
and Command. Both fields keep their type and derived serialization. Each
record has its own namespace. Distinct decoded strings stay distinct and
different names may refer to the same fact.

## Order and diagnostics

Read the original string key with a Serde seed that checks the destination
map's entry. Reject an occupied name in the key callback before decoding its
value. That callback gives path-aware deserializers the actual member name.
Insert the next typed FactRef into a vacant entry only after it decodes
successfully. The first invalid reference keeps its original field path and
wins over any subsequent duplicate.

Use the existing structured deserializer for intact values. An earlier
conversion to a generic JSON object can lose duplicate keys irreversibly.
Do not introduce a second public decoding entry point or change FactRef.

## Validation

Compare raw JSON and escaped names on standalone records and complete
decisions. Exercise identical and conflicting references, malformed values,
invalid first references, independent maps, non-ASCII keys, ordered output
bytes, and the external consumer feature matrix.
