use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use flows::{Error, Message, Registry, Runner, Vars, decision, error::Code, run::Options};
use futures_util::StreamExt;
use pollster::block_on;
use rules::{Compiler, Limits, Observer, Stats};
use serde_json::{Value, json};

use super::{cause, facts};

fn graph() -> Value {
    json!({"id":"host","entry":"check","nodes":[{
        "id":"check","kind":"decision","config":{"rules":{
            "id":"orders","schemaVersion":"1.0",
            "payloads":[{"name":"min","expression":"threshold()"}],
            "rules":[{"id":"accept","when":[{"type":"order","as":"o","where":"accept(o.amount, min)"}],"then":[]}]
        }}
    }]})
}

fn compiler(
    limits: &Limits,
    threshold: i64,
    calls: Arc<AtomicUsize>,
) -> Result<Compiler, rules::Error> {
    let mut compiler = Compiler::with_limits(*limits);
    compiler.register("threshold", 0, move |_| {
        calls.fetch_add(1, Ordering::Relaxed);
        Ok(json!(threshold))
    })?;
    compiler.register("accept", 2, |args| {
        let amount = args[0].as_i64().ok_or("invalid amount")?;
        let min = args[1].as_i64().ok_or("invalid threshold")?;
        Ok(json!(amount >= min))
    })?;
    Ok(compiler)
}

fn compile(factory: decision::Factory) -> Result<Runner, Error> {
    let mut registry = Registry::new();
    registry.register(decision::KIND, factory)?;
    Runner::build(graph(), &registry)
}

#[test]
fn missing_kind_skips_rule_preparation() -> Result<(), Box<dyn std::error::Error>> {
    let calls = Arc::new(AtomicUsize::new(0));
    let compiler = compiler(&Limits::default(), 10, calls.clone())?;
    let mut registry = Registry::new();
    registry.register(decision::KIND, decision::Factory::new(compiler))?;
    let mut value = graph();
    value["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"store","kind":"missing"}));
    value["edges"] = json!([{"from":"check","route":decision::MATCHED,"to":"store"}]);
    let error = Runner::build(value, &registry).unwrap_err();
    assert_eq!(error.code(), Code::UnknownComponent);
    assert_eq!(error.node(), Some("store"));
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    Ok(())
}

#[test]
fn each_factory_compiles_once_with_its_own_functions() -> Result<(), Box<dyn std::error::Error>> {
    let calls = Arc::new(AtomicUsize::new(0));
    let build = |min| -> Result<Runner, Box<dyn std::error::Error>> {
        let compiler = compiler(&Limits::default(), min, calls.clone())?;
        Ok(compile(decision::Factory::new(compiler))?)
    };
    let low = build(10)?;
    let high = build(100)?;
    for (runner, hits) in [(&low, 1), (&high, 0), (&low, 1)] {
        let output = block_on(runner.run(facts(50)))?;
        let payload = output.completions()[0].message().payload();
        assert_eq!(payload["matched"].as_array().unwrap().len(), hits);
    }
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    let error = compile(decision::Factory::default()).unwrap_err();
    assert_eq!(cause(&error).code(), rules::error::Code::ExpressionParse);
    Ok(())
}

#[test]
fn rule_limits_preserve_the_source_at_build_and_run() -> Result<(), Box<dyn std::error::Error>> {
    let calls = Arc::new(AtomicUsize::new(0));
    let build = |limits| compiler(limits, 10, calls.clone()).map(decision::Factory::new);
    let mut limit = Limits::default();
    limit.compile.max_rule_bytes = 1;
    let error = compile(build(&limit)?).unwrap_err();
    assert_eq!(
        (error.code(), error.node(), error.step()),
        (Code::InvalidConfiguration, Some("check"), None)
    );
    assert_eq!(cause(&error).location().unwrap().path(), "rule bytes");
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let mut limit = Limits::default();
    limit.run.max_facts = 0;
    let runner = compile(build(&limit)?)?;
    let error = block_on(runner.run(facts(50))).unwrap_err();
    assert_eq!(
        (error.code(), error.node(), error.step()),
        (Code::ComponentExecution, Some("check"), Some(1))
    );
    assert_eq!(error.path(), Some("payload[0]"));
    assert_eq!(cause(&error).path(), Some("facts[0]"));
    assert_eq!(cause(&error).location().unwrap().path(), "facts");
    Ok(())
}

#[derive(Debug, PartialEq)]
struct Record {
    tenant: String,
    hits: usize,
    failed: bool,
}

struct Audit {
    tenant: String,
    hits: usize,
    log: Arc<Mutex<Vec<Record>>>,
}

impl Audit {
    fn record(&self, failed: bool) {
        self.log.lock().unwrap().push(Record {
            tenant: self.tenant.clone(),
            hits: self.hits,
            failed,
        });
    }
}

impl Observer for Audit {
    fn on_hit(&mut self, _: &str) {
        self.hits += 1;
    }

    fn on_complete(&mut self, stats: &Stats) {
        assert_eq!(stats.selected, self.hits);
        self.record(false);
    }

    fn on_error(&mut self, _: &rules::Error) {
        self.record(true);
    }
}

#[test]
fn observer_state_is_local_to_each_invocation() -> Result<(), Box<dyn std::error::Error>> {
    let compiler = compiler(&Limits::default(), 10, Arc::default())?;
    let log = Arc::new(Mutex::new(Vec::new()));
    let records = log.clone();
    let factory = decision::Factory::new(compiler).with_observer(move |ctx| {
        assert_eq!((ctx.id(), ctx.step()), ("check", 1));
        Audit {
            tenant: ctx
                .vars()
                .get("tenant")
                .and_then(Value::as_str)
                .unwrap()
                .to_owned(),
            hits: 0,
            log: records.clone(),
        }
    });
    let runner = compile(factory)?;
    let invalid = Message::new(json!([{"type":"order","id":"x","data":{"amount":"bad"}}]));
    let items = [("a", facts(20)), ("b", invalid), ("a", facts(1))].map(|(tenant, message)| {
        (
            Vars::from(BTreeMap::from([("tenant".into(), json!(tenant))])),
            message,
        )
    });
    let options = Options::new().with_concurrency(2.try_into()?);
    let results = block_on(runner.batch(items, options)?.collect::<Vec<_>>());
    assert!(results[0].is_ok() && results[2].is_ok());
    let failure = cause(results[1].as_ref().unwrap_err());
    assert_eq!(failure.rule_id(), Some("accept"));
    assert_eq!(failure.path(), Some("rules[0].when[0].where"));
    assert_eq!(
        *log.lock().unwrap(),
        [
            Record {
                tenant: "a".into(),
                hits: 1,
                failed: false
            },
            Record {
                tenant: "b".into(),
                hits: 0,
                failed: true
            },
            Record {
                tenant: "a".into(),
                hits: 0,
                failed: false
            },
        ]
    );
    Ok(())
}
