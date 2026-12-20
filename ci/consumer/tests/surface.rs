use flows::{
    BoxFuture, Component, Context, Emit, Factory, Message, Outcome, Plan, Registry, Route,
    Runner, decision, error::Code as FlowCode, flow::Context as NodeContext,
    run::{Cancellation, Options},
};
use rules::{
    Cache, Command, Compiler, Decision, Engine, Event, Fact, FactRef, Limits, Matched, Mode,
    Policy, Stats, Update, error::Code, error::Location, error::Phase, fact::Input,
    explain::Reason, inspect::Plan as InspectPlan, observer::Event as ObserverEvent,
    schema::Version,
};
use serde_json::{Value, json};
use std::sync::Arc;

fn input<T: Input>(value: T) {
    let _ = value.into_facts();
}

type RulesSurface<'a> = (
    Cache,
    Compiler,
    Decision,
    Engine,
    Event,
    FactRef,
    Limits,
    Matched,
    Mode,
    Policy,
    Stats,
    Update,
    Command,
    Code,
    Location,
    Phase,
    Reason,
    InspectPlan<'a>,
    ObserverEvent,
    Version,
);

type FlowSurface<'a> = (
    BoxFuture<'a>,
    Context,
    Emit,
    Message,
    Outcome,
    Plan,
    Registry,
    Route,
    Runner,
    FlowCode,
    NodeContext<'a>,
    Cancellation,
    Options,
);

#[test]
fn documented_rules_surface_compiles() {
    input(Fact::new("item", "1", json!({})));
    input(vec![Fact::new("item", "1", json!({}))]);
    let _: Option<RulesSurface<'static>> = None;
    let _: Option<Engine> = None;
}

#[test]
fn documented_flow_surface_compiles() {
    let _: Option<FlowSurface<'static>> = None;
    let _: Option<Arc<dyn Component>> = None;
    let _: Option<Arc<dyn Factory>> = None;
    let _: fn(&Value) = |_| {};
    let _ = decision::KIND;
}
