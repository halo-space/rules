# Design

`vars` are parsed as ordered `{name, expression}` declarations and
compiled into `compiled::Rule`. Pattern and action reference validation accepts
var names in addition to payloads and visible Fact bindings. A predicate that
references a var is treated as a Join predicate so its value is
computed in the full binding scope and is not incorrectly shared by the alpha
cache.

At runtime, vars are evaluated in declaration order after payloads and Fact
bindings have been inserted into a scope. They are removed before the next
candidate uses the reusable scope. Action scopes evaluate the same declarations
from the selected Hit bindings. Assignment targets still require a Fact
binding, so vars cannot be mutated.
