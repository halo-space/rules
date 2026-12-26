## ADDED Requirements

### Requirement: Flow definitions require named records

The runner SHALL require a JSON object for the graph and each node and edge before graph validation and component creation. It SHALL leave the schema of each config to its component.

#### Scenario: Positional graph record

- **WHEN** a graph, node or edge is supplied as an array via text or a structured value
- **THEN** both build paths fail with `InvalidJson` at `$`, `nodes[i]` or `edges[i]` without inferring a node ID or execution step
- **AND** no component factory runs and the error snapshot preserves the path

#### Scenario: Embedded rule record

- **WHEN** a decision component receives a positional record inside its rule definition
- **THEN** Flow reports `InvalidConfiguration` under the node's `config.rules` with the node ID and no step
- **AND** the serialized cause retains the relative rule path, compile phase and original rule code

#### Scenario: Valid arrays in a graph

- **WHEN** a component accepts an array config or the graph includes valid join or unhandled lists
- **THEN** the graph record checks preserve those lists and pass config through to the factory
