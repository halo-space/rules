# Ordered object fields

Use the default JSON map's lexicographic string order for decoded keys, without case folding, escaping or locale rules. First compare the sizes and key sets. Only then visit corresponding values, fully comparing the current subtree before the next key. A difference stops the pair, a reached error stops the expression. Membership compares the current candidate to the needle and never swaps their diagnostic types.

Keep array and list iteration in the existing evaluator. A private object cursor chooses the ordered side when either map already provides ascending keys. Preserve operand orientation when iterating the right map. If both maps are unordered, sort borrowed keys from one map in a scratch buffer, leaving the original maps untouched. Reuse capacity across members and discard any pending work before the next candidate.

Traversal frames stay proportional to active depth. The separate key buffer is empty on default maps. In the unordered case it scales with the keys on the active path, never the entire search history. This avoids scanning an unordered object repeatedly to find the next key or copying a JSON subtree. Shape mismatches need no sorting. Do not pre-evaluate any sibling or reorder operands, budgets, list elements or host calls.
