# Design

Examples are standalone host-facing programs. Each example creates or receives facts and messages, invokes the published framework API, and prints a result that a host could persist or dispatch. No example adds a business service to the framework.

The API review compares root re-exports with documented use cases, checks that public modules expose intentional extension points, and leaves implementation modules private. Changes to exported names require a focused consumer test.

The project uses three numeric version components in every crate version. Feature and behavior changes increment the middle component when appropriate, fixes increment the last component, and no release uses a two-component version.
