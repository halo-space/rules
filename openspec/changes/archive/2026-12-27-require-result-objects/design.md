## Boundaries

Use a private map-only reader before Serde decodes a result's declared fields.
Derive field handling and serialization from one declaration per record. Pass
through the original map access so nested errors retain their path and source
location. Do not collect the record into a generic JSON tree or reparse it.

The existing business value reader owns key and number handling. Restrict only
the outer shape of command arguments and event payloads. Keep update values
unrestricted and reuse the existing binding and fact readers. Keep the optional
decision version, public field types, declaration order and sorted binding names.

## Verification

Exercise text and intact structured input, standalone records and a bad second
element in a decision. Compare valid compact bytes and existing failures against
the working tree baseline across the precision and key-order feature matrix.
