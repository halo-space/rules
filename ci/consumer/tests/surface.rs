use flows::{
    Component, Emit, Factory, Message, Outcome, Registry, Route, Runner, Vars, decision,
    error::Code as FlowCode,
    flow::{BoxFuture, Node},
    run::{Cancellation, Options},
};
use rules::{
    Cache, Command, Compiler, Decision, Engine, Event, Fact, FactRef, Limits, Matched, Mode,
    Policy, Stats, Update,
    error::Code,
    error::Location,
    error::Phase,
    explain::Reason,
    fact::{Check, Input},
    inspect::Plan as InspectPlan,
    observer::Event as ObserverEvent,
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
);

type FlowSurface<'a> = (
    BoxFuture<'a>,
    Vars,
    Emit,
    Message,
    Outcome,
    flows::run::Input,
    flows::run::View<'a>,
    flows::inspect::Graph<'a>,
    flows::inspect::Node<'a>,
    flows::inspect::Edge,
    flows::inspect::Check<'a>,
    Registry,
    Route,
    Runner,
    FlowCode,
    Node<'a>,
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
fn fact_parts_preserve_the_wire_format_and_original_buffers() {
    let wire = json!({"type":"order","id":"a1","data":{"key":"value"}});
    let fact: Fact = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(serde_json::to_value(&fact).unwrap(), wire);
    let buffers = (
        fact.fact_type.as_ptr(),
        fact.id.as_ptr(),
        fact.data["key"].as_str().unwrap().as_ptr(),
    );

    let (kind, id, data) = fact.into_parts();
    assert_eq!(kind.as_ptr(), buffers.0);
    assert_eq!(id.as_ptr(), buffers.1);
    assert_eq!(data["key"].as_str().unwrap().as_ptr(), buffers.2);
    assert_eq!(
        serde_json::to_value(Fact::new(kind, id, data)).unwrap(),
        wire
    );
}

#[test]
fn preflight_borrows_facts_and_groups() -> Result<(), rules::Error> {
    fn check(engine: &Engine, input: impl Check) -> Result<(), rules::Error> {
        engine.check(input)
    }

    let engine = Engine::build(json!({"schemaVersion":"1.0","id":"items","rules":[]}))?;
    let items = [
        Fact::new("item", "1", json!({})),
        Fact::new("item", "2", json!({})),
    ];
    check(&engine, &items[0])?;
    check(&engine, &items)?;
    check(&engine, &items[..])?;
    check(&engine, &[])?;
    engine.check_batch([&items]).collect::<Result<(), _>>()?;
    engine.check_batch(&items).collect::<Result<(), _>>()?;
    let groups = [Vec::from(items), Vec::new()];
    engine.check_batch(&groups).collect::<Result<(), _>>()?;
    engine
        .check_batch(groups.iter().map(Vec::as_slice))
        .collect::<Result<(), _>>()?;
    let results = engine.batch(groups).collect::<Result<Vec<_>, _>>()?;
    assert_eq!(results[0].facts.len(), 2);
    assert_eq!(results[1].facts.len(), 0);
    Ok(())
}

#[test]
fn compiler_owns_definition_checks_and_limits() -> Result<(), rules::Error> {
    let input = json!({"schemaVersion":"1.0","id":"orders","rules":[]});
    let cache = Cache::new(1)?;
    let compiler = Compiler::new();
    compiler.validate(input.clone())?;
    let direct = Engine::build(input.clone())?;
    let cached = compiler.compile_cached(input.to_string(), &cache)?;
    assert_eq!(direct.limits(), cached.limits());

    let mut limits = Limits::default();
    limits.run.max_facts = 1;
    let strict = Compiler::with_limits(limits);
    let warm = strict.compile_cached(input.clone(), &cache)?;
    assert_eq!(cache.len(), 1);
    let run: rules::limits::Run = warm.limits();
    assert_eq!(run, limits.run);
    let facts = vec![
        Fact::new("item", "1", json!({})),
        Fact::new("item", "2", json!({})),
    ];
    let error = warm.check(&facts).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(
        error,
        strict.compile(input)?.check(facts.as_slice()).unwrap_err()
    );
    assert_eq!(direct.execute(facts.clone())?, cached.execute(facts)?);
    Ok(())
}

#[test]
fn documented_flow_surface_compiles() {
    let _: Option<FlowSurface<'static>> = None;
    let _: Option<Arc<dyn Component>> = None;
    let _: Option<Arc<dyn Factory>> = None;
    let _: fn(&Value) = |_| {};
    let _ = decision::KIND;
}

#[test]
fn flow_graph_and_run_limits_are_independent() -> Result<(), flows::Error> {
    let mut registry = Registry::new();
    registry.bind("done", [], |_, msg| {
        Box::pin(async move { Ok(Outcome::Complete(msg)) })
    })?;
    let graph = json!({"id":"sample","entry":"a","nodes":[{"id":"a","kind":"done"}]});
    let mut limits = flows::Limits::default();
    limits.compile.max_nodes = 1;
    limits.run.max_pending = 0;
    let runner = Runner::build_with(graph.clone(), &registry, limits)?;
    let run: flows::limits::Run = runner.limits();
    assert_eq!(run, limits.run);
    let err = runner.check(&Message::new(1)).expect_err("pending limit");
    assert_eq!(err.code(), FlowCode::ResourceLimitExceeded);
    assert!(err.message().contains("pending"));

    limits.compile.max_nodes = 0;
    limits.run = flows::limits::Run::default();
    let err = Runner::build_with(graph, &registry, limits).expect_err("node limit");
    assert_eq!(err.code(), FlowCode::ResourceLimitExceeded);
    assert!(err.message().contains("nodes"));
    Ok(())
}

#[test]
fn flow_constructor_and_variable_inputs_work_outside_the_workspace()
-> Result<(), Box<dyn std::error::Error>> {
    struct Echo;

    impl Echo {
        fn new(config: &Value) -> Result<Self, flows::Error> {
            if !config.is_null() {
                return Err(flows::Error::new(
                    FlowCode::InvalidConfiguration,
                    "unexpected config",
                ));
            }
            Ok(Self)
        }
    }

    impl Component for Echo {
        fn routes(&self) -> &[Route] {
            &[]
        }

        fn execute<'a>(&'a self, ctx: &'a Node<'a>, msg: Message) -> BoxFuture<'a> {
            Box::pin(async move {
                ctx.check()?;
                assert_eq!((ctx.id(), ctx.step()), ("end", 1));
                assert_eq!(ctx.vars().get("tenant"), Some(msg.payload()));
                assert_eq!(ctx.vars().values().len(), 1);
                Ok(Outcome::Complete(msg))
            })
        }
    }

    let mut registry = Registry::new();
    registry.register("echo", Echo::new)?;
    let graph = r#"{"id":"hello","entry":"end","nodes":[{"id":"end","kind":"echo"}]}"#;
    let runner = Runner::build(graph, &registry)?;
    drop(registry);
    assert_eq!(runner.id(), "hello");
    let vars = Vars::from(std::collections::BTreeMap::from([(
        "tenant".into(),
        json!("A"),
    )]));
    let message = Message::new("A");
    runner.check((&vars, &message))?;
    let input = (vars, message);
    runner.check(&input)?;
    let output = pollster::block_on(runner.run(input.clone()))?;
    let explained = pollster::block_on(runner.explain(input, Options::new()))?;
    assert_eq!(output.stats().steps, explained.steps.len());
    assert_eq!(output, explained.output);
    Ok(())
}

#[test]
fn borrowed_flow_batches_can_be_moved_into_execution() -> Result<(), flows::Error> {
    use flows::run::{Check, Input, View};
    use futures_util::{StreamExt, TryStreamExt};
    use pollster::block_on;

    fn check(
        runner: &Runner,
        inputs: impl IntoIterator<Item = impl Check>,
    ) -> Result<(), flows::Error> {
        block_on(runner.check_batch(inputs).try_collect())
    }

    let mut registry = Registry::new();
    registry.bind("echo", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    let mut limits = flows::Limits::default();
    limits.run.max_vars_bytes = 0;
    let graph = json!({"id":"batch","entry":"n","nodes":[{"id":"n","kind":"echo"}]});
    let runner = Runner::build_with(graph, &registry, limits)?;
    let messages = [Message::new(1), Message::new(2)];
    check(&runner, &messages)?;
    let vars = Vars::from(std::collections::BTreeMap::from([("key".into(), json!(1))]));
    let [first, second] = messages;
    let pairs = [(vars, first), (Vars::new(), second)];
    let expected = runner.check(&pairs[0]).unwrap_err();
    assert_eq!(check(&runner, &pairs), Err(expected.clone()));
    let parts = pairs.iter().map(|(vars, message)| (vars, message));
    assert_eq!(check(&runner, parts), Err(expected.clone()));
    let inputs = pairs.map(Input::from);
    check(
        &runner,
        [View::from(&inputs[0].message), View::from(&inputs[1])],
    )?;
    let checked = block_on(runner.check_batch(&inputs).collect::<Vec<_>>());
    assert_eq!(checked, [Err(expected), Ok(())]);
    let run = runner.batch(inputs, Options::new())?;
    let results = block_on(run.map(|result| result.map(drop)).collect::<Vec<_>>());
    assert_eq!(checked, results);
    Ok(())
}

#[test]
fn observer_adapters_and_callbacks_have_distinct_roles() -> Result<(), rules::Error> {
    struct Log;
    impl flows::Observer for Log {
        fn on_start(&self, _: flows::observer::Call<'_>) {}
    }
    let _options = Options::new().with_observer(Arc::new(Log));

    let engine = Engine::build(json!({"schemaVersion":"1.0","id":"sample","rules":[]}))?;
    let mut log = rules::observer::Collector::new();
    let _: &dyn rules::Observer = &log;
    let decision = engine.execute_with_observer(Vec::<Fact>::new(), &mut log)?;
    assert_eq!(
        log.events().last(),
        Some(&ObserverEvent::Complete {
            stats: decision.stats
        })
    );
    Ok(())
}

#[test]
fn retained_ids_do_not_require_borrowing_the_plan() -> Result<(), rules::Error> {
    use rules::observer::Rule;

    #[derive(Default)]
    struct Audit(Vec<Arc<str>>);

    impl rules::Observer for Audit {
        fn on_rule(&mut self, notice: Rule<'_>) {
            let (Rule::Hit(id) | Rule::Action(id, _)) = notice;
            self.0.push(Arc::clone(id));
        }
    }

    let engine = Engine::build(json!({"schemaVersion":"1.0","id":"shop","rules":[{
        "id":"price","when":[{"type":"order","as":"o"}],
        "then":[{"type":"assign","target":"o.total","value":"7"}]
    }]}))?;
    let order = || Fact::new("order", "o1", json!({}));
    let mut audit = Audit::default();
    engine.execute_with_observer(order(), &mut audit)?;
    let mut log = rules::observer::Collector::new();
    engine.execute_with_observer(order(), &mut log)?;
    drop(engine);
    let [
        ObserverEvent::Start { .. },
        ObserverEvent::Hit { rule_id: hit },
        ObserverEvent::Action {
            rule_id: action,
            action_index: 0,
        },
        ObserverEvent::Complete { .. },
    ] = log.events()
    else {
        panic!("expected a hit and one action");
    };
    assert_eq!(hit.as_ref(), "price");
    assert_eq!(audit.0.len(), 2);
    assert!(Arc::ptr_eq(hit, action));
    assert!(audit.0.iter().all(|id| Arc::ptr_eq(id, hit)));
    Ok(())
}

#[test]
fn variable_bytes_use_the_inner_map_and_report_the_entry() -> Result<(), Box<dyn std::error::Error>>
{
    let graph = r#"{"id":"vars","entry":"start","nodes":[{"id":"start","kind":"echo"}]}"#;
    let mut registry = Registry::new();
    registry.bind("echo", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    let vars: Vars = serde_json::from_str(r#"{"variables":{"tenant":"a\nb"}}"#)?;
    let bytes = r#"{"tenant":"a\nb"}"#.len();
    let mut limits = flows::Limits::default();
    limits.run.max_vars_bytes = bytes;
    let runner = Runner::build_with(graph, &registry, limits)?;
    assert_eq!(runner.limits().max_vars_bytes, bytes);
    pollster::block_on(runner.run((vars.clone(), Message::new(1))))?;

    limits.run.max_vars_bytes -= 1;
    let runner = Runner::build_with(graph, &registry, limits)?;
    let input = flows::run::Input::from((vars, Message::new(1)));
    runner.check(&input.message)?;
    let error = runner.check(&input).expect_err("one byte over");
    assert_eq!(
        runner.check(flows::run::View::from(&input)),
        Err(error.clone())
    );
    assert_eq!(error, pollster::block_on(runner.run(input)).unwrap_err());
    let wire = serde_json::to_vec(&error.info())?;
    let info: flows::error::Info = serde_json::from_slice(&wire)?;
    assert_eq!(info, error.info());
    assert_eq!(info.code(), FlowCode::ResourceLimitExceeded);
    assert_eq!((info.node(), info.step()), (Some("start"), Some(1)));
    assert!(info.message().contains("variable bytes"));
    assert!(!info.message().contains("tenant"));
    Ok(())
}

#[test]
fn output_limit_matches_the_returned_json() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::new();
    registry.bind("echo", [], |_, message| {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    })?;
    let graph = r#"{"id":"a\nb","entry":"end","nodes":[{"id":"end","kind":"echo"}]}"#;
    let input: Message = serde_json::from_str(
        r#"{"payload":{"$serde_json::private::Number":"42","n":18446744073709551617},"metadata":{"tenant":"北"}}"#,
    )?;
    let mut limits = flows::Limits::default();
    assert_eq!(limits.run.max_output_bytes, 32 * 1024 * 1024);
    let output = pollster::block_on(Runner::build(graph, &registry)?.run(input.clone()))?;
    let bytes = serde_json::to_vec(&output)?.len();
    limits.run.max_output_bytes = bytes;
    let runner = Runner::build_with(graph, &registry, limits)?;
    assert_eq!(runner.limits().max_output_bytes, bytes);
    assert_eq!(pollster::block_on(runner.run(input.clone()))?, output);
    limits.run.max_output_bytes -= 1;
    let runner = Runner::build_with(graph, &registry, limits)?;
    runner.check(&input)?;
    let error = pollster::block_on(runner.run(input)).expect_err("one byte over");
    let info: flows::error::Info = serde_json::from_slice(&serde_json::to_vec(&error.info())?)?;
    assert_eq!(info, error.info());
    assert_eq!(info.code(), FlowCode::ResourceLimitExceeded);
    assert_eq!(info.path(), Some("$"));
    assert!(info.message().contains("output bytes"));
    Ok(())
}
