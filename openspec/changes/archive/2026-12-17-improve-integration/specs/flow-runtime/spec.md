## ADDED Requirements

### Requirement: Function registration

The registry SHALL accept reusable async callbacks with declared routes and borrowed invocation context. Function and factory registrations SHALL share kind validation, route contracts and runtime diagnostics.

#### Scenario: Function and factory use the same kind

- **WHEN** the second registration is attempted
- **THEN** it fails with DuplicateComponent and the original binding remains usable

#### Scenario: Configured function

- **WHEN** a function node supplies config other than omitted, null or an empty object
- **THEN** plan construction fails with InvalidConfiguration at that node

#### Scenario: Function fails during execution

- **WHEN** an async callback returns an error
- **THEN** the runner supplies the node and one-based step as for other components

### Requirement: Host-selected document stages

The document example SHALL run exactly the selected nonempty prefix of parse, chunk, embed and store. It SHALL preserve the caller's document identity and metadata.

#### Scenario: Stop after chunking

- **WHEN** the host configures parse and chunk for a document with request and tenant metadata
- **THEN** the second node completes with the same identity and metadata and neither embed nor store runs
