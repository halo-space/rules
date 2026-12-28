## Boundary

Only the optional field checker compares assignments. Validate the target, then inspect the whole value expression before comparing types. Keep the normal compile phase, source rule ID and action value path. Membership, equality and object validation keep their independent contracts.

## Representation

Record literal item hints once using the existing rule-local list slots. A variable alias copies a slot reference. Indexed reads select the stored item. Keep temporary assignment slots only until that action has been checked. Avoid expanding alias trees or recursively walking a chain of earlier variables. A list reused at different destination depths must be checked at each distinct depth.

## Known and dynamic values

An array of arrays exposes each known row. Empty rows provide no evidence about element type. Rows with no common item kind, unknown host results and untyped fields remain dynamic. A dynamic row must not suppress a separately known incompatible row. Preserve declared array dimensions, optional fields and strict explicit null assignment. Do not infer array lengths or validate input data.
