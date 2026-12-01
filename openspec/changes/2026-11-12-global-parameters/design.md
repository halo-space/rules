# Design

Payloads are normalized and compiled into the immutable `Plan`. Literal values
are represented as expression literals; expression payloads are parsed once at
compile time and evaluated in declaration order at execution start. A payload
expression may reference only earlier payloads. The resulting values are copied
into each runtime `Scope` before fact bindings are added.

The action target parser continues to reject writes to the payload namespace by
requiring an existing fact binding at the start of every assignment target.
