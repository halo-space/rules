## MODIFIED Requirements

### Requirement: Public API has one owner per responsibility

The published rules crate SHALL expose rule execution, facts, decision records, errors and observation through intentional modules. The published Flow crate SHALL expose graph construction, component registration, message execution, run controls and output through intentional modules. Flow Plan SHALL be internal. Registry SHALL own component registration and Runner SHALL be the public handle to the compiled graph.

#### Scenario: External consumer uses the documented surface

- **WHEN** an independent crate uses a Fact, Engine, Decision, Command, Update, error::Code, fact::Input, Registry, Runner and run::Input
- **THEN** it compiles without importing implementation modules
- **AND** internal matcher, compiler and scheduler modules are not required
