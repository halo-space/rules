## ADDED Requirements

### Requirement: Preflight explicit Flow exits before factory resolution

For both text and structured definitions, the compiler SHALL check all
unhandled labels after graph structure and join validation and before looking
up component kinds. In either strict mode it SHALL reject empty or untrimmed
labels, duplicates within a node and labels used by that node's outgoing
edges. The first invalid label in node declaration and list order SHALL
produce InvalidDefinition with the node ID, nodes[i].unhandled[j] path and
no step. No factory SHALL be invoked for these errors.

#### Scenario: Invalid exit on a later node

- **WHEN** an earlier node has a missing registration or invalid configuration and a later node repeats an exit
- **THEN** report the second occurrence at the later node without calling any factory

#### Scenario: Earlier graph error

- **WHEN** a graph has both an invalid join and a conflicting exit
- **THEN** the join error wins and no factory runs

#### Scenario: Node-local labels

- **WHEN** a label is connected to multiple targets at its source and listed as unhandled at one of those targets
- **THEN** the incoming edges do not prevent the target from declaring that exit
- **AND** declaring the same exit at the source fails at its original list index

#### Scenario: Checks requiring a component

- **WHEN** the explicit exits pass structural validation and all kinds resolve
- **THEN** each built component is checked for duplicate declarations, unsupported edges, unknown explicit exits and missing strict coverage in that order
- **AND** unknown exits use input order and missing strict coverage uses component order
- **AND** any such failure prevents later factories from running
