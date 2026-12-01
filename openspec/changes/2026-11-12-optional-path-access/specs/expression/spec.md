## ADDED Requirements

### Requirement: expressions support optional path access

The expression engine SHALL support `?.` before field and index segments.

#### Scenario: optional field suppresses scalar access error

- GIVEN `user.profile` is a string
- WHEN the expression evaluates `user.profile?.email`
- THEN it returns null
- AND `user.profile.email` remains an evaluation error

#### Scenario: optional index suppresses shape errors

- GIVEN `order.items` is null
- WHEN the expression evaluates `order.items?[0]`
- THEN it returns null
