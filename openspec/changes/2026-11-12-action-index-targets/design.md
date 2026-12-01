# Design: Support indexed action targets

Action targets use dot fields and non-negative numeric indexes. Intermediate
objects and arrays must already exist; indexes must be in range. The final
object field may be new, while an indexed final element must already exist.
Missing or incompatible segments return `ActionTargetNotFound`.
