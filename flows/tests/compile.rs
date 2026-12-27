use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flows::{
    Component, Error, Factory, Limits, Message, Outcome, Registry, Route, Runner,
    error::Code,
    flow::{BoxFuture, Node},
};
use serde_json::Value;

struct Build {
    count: Arc<AtomicUsize>,
    reject: bool,
}

struct Complete {
    routes: Vec<Route>,
}

impl Factory for Build {
    fn build(&self, _config: &Value) -> Result<Arc<dyn Component>, Error> {
        self.count.fetch_add(1, Ordering::Relaxed);
        if self.reject {
            return Err(Error::new(
                Code::InvalidConfiguration,
                "configuration rejected",
            ));
        }
        Ok(Arc::new(Complete {
            routes: vec![Route::new("next")?, Route::new("alternate")?],
        }))
    }
}

impl Component for Complete {
    fn routes(&self) -> &[Route] {
        &self.routes
    }

    fn execute<'a>(&'a self, _context: &'a Node<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move { Ok(Outcome::Complete(message)) })
    }
}

fn registry(count: Arc<AtomicUsize>) -> Registry {
    let mut registry = Registry::new();
    registry
        .register(
            "test",
            Build {
                count,
                reject: false,
            },
        )
        .expect("test component registration should succeed");
    registry
}

#[test]
fn valid_graph_compiles() {
    let registry = registry(Arc::new(AtomicUsize::new(0)));
    let runner = Runner::build(
        r#"{
            "id":"sample",
            "entry":"a",
            "nodes":[
                {"id":"a","kind":"test"},
                {"id":"b","kind":"test"}
            ],
            "edges":[{"from":"a","to":"b","route":"next"}]
        }"#,
        &registry,
    )
    .expect("valid graph should compile");

    assert_eq!(runner.id(), "sample");
}

#[test]
fn duplicate_registration_preserves_the_first_factory() {
    let count = Arc::new(AtomicUsize::new(0));
    let mut registry = registry(Arc::clone(&count));
    let error = registry
        .register(
            "test",
            Build {
                count: Arc::new(AtomicUsize::new(0)),
                reject: true,
            },
        )
        .expect_err("duplicate kind should fail");

    assert_eq!(error.code(), Code::DuplicateComponent);
    Runner::build(
        r#"{"id":"sample","entry":"a","nodes":[{"id":"a","kind":"test"}]}"#,
        &registry,
    )
    .expect("the original factory should remain registered");
    assert_eq!(count.load(Ordering::Relaxed), 1);
}

#[test]
fn invalid_graphs_fail_before_execution() {
    let registry = registry(Arc::new(AtomicUsize::new(0)));
    let cases = [
        (
            r#"{"id":"x","entry":"a","nodes":[{"id":"a","kind":"test"},{"id":"a","kind":"test"}]}"#,
            Code::DuplicateNode,
        ),
        (
            r#"{"id":"x","entry":"a","nodes":[{"id":"a","kind":"test"},{"id":"b","kind":"test"}]}"#,
            Code::UnreachableNode,
        ),
        (
            r#"{"id":"x","entry":"a","nodes":[{"id":"a","kind":"test"},{"id":"b","kind":"test"}],"edges":[{"from":"a","to":"b","route":"next"},{"from":"b","to":"a","route":"next"}]}"#,
            Code::Cycle,
        ),
    ];

    for (input, expected) in cases {
        let error = Runner::build(input, &registry).expect_err("invalid graph should fail");
        assert_eq!(error.code(), expected);
    }
}

#[test]
fn unknown_components_and_routes_are_rejected() {
    let registry = registry(Arc::new(AtomicUsize::new(0)));
    let unknown = Runner::build(
        r#"{"id":"x","entry":"a","nodes":[{"id":"a","kind":"missing"}]}"#,
        &registry,
    )
    .expect_err("unknown component should fail");
    assert_eq!(unknown.code(), Code::UnknownComponent);

    let route = Runner::build(
        r#"{"id":"x","entry":"a","nodes":[{"id":"a","kind":"test"},{"id":"b","kind":"test"}],"edges":[{"from":"a","to":"b","route":"other"}]}"#,
        &registry,
    )
    .expect_err("unsupported edge route should fail");
    assert_eq!(route.code(), Code::UnsupportedRoute);
}

#[test]
fn node_limit_is_checked_before_factories_build() {
    let count = Arc::new(AtomicUsize::new(0));
    let registry = registry(Arc::clone(&count));
    let mut limits = Limits::default();
    limits.compile.max_nodes = 1;
    let error = Runner::build_with(
        r#"{"id":"x","entry":"a","nodes":[{"id":"a","kind":"test"},{"id":"b","kind":"test"}],"edges":[{"from":"a","to":"b","route":"next"}]}"#,
        &registry,
        limits,
    )
    .expect_err("one-past node limit should fail");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(count.load(Ordering::Relaxed), 0);
}

#[test]
fn definition_byte_limit_is_checked_before_factories_build() {
    let count = Arc::new(AtomicUsize::new(0));
    let registry = registry(Arc::clone(&count));
    let input = r#"{"id":"x","entry":"a","nodes":[{"id":"a","kind":"test"}]}"#;
    let mut limits = Limits::default();
    limits.compile.max_definition_bytes = input.len();
    Runner::build_with(input, &registry, limits)
        .expect("exact definition byte limit should compile");
    limits.compile.max_definition_bytes = input.len() - 1;
    let error = Runner::build_with(input, &registry, limits)
        .expect_err("one-past definition byte limit should fail");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert!(error.message().contains("definition bytes"));
    assert_eq!(count.load(Ordering::Relaxed), 1);
}

#[test]
fn raw_utf8_limit_precedes_duplicates_and_factory_calls() {
    let count = Arc::new(AtomicUsize::new(0));
    let registry = registry(Arc::clone(&count));
    let mut limits = Limits::default();
    let text = String::from(
        r#"{"id":"flow","entry":"a","nodes":[{"id":"a","kind":"test","config":{"label":"订单📦"}}]}"#,
    );
    let duplicate = text.replace(r#""label":"#, r#""l\u0061bel":0,"label":"#);
    for input in [&text, &duplicate] {
        let max = input.len() - 1;
        limits.compile.max_definition_bytes = max;
        assert!(input.chars().count() < max);
        let error = Runner::build_with(input, &registry, limits).unwrap_err();
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(error.info().path(), Some("$"));
        assert_eq!((error.node(), error.step()), (None, None));
        assert_eq!(
            error.message(),
            format!(
                "resource limit 'definition bytes' exceeded: maximum {max}, actual {}",
                input.len()
            )
        );
        assert_eq!(
            Runner::build_with(input.as_str(), &registry, limits).unwrap_err(),
            error
        );
        assert_eq!(
            Runner::build_with(input.clone(), &registry, limits).unwrap_err(),
            error
        );
    }
    limits.compile.max_definition_bytes = duplicate.len();
    let error = Runner::build_with(&duplicate, &registry, limits).unwrap_err();
    assert_eq!(error.code(), Code::InvalidJson);
    assert_eq!(error.path(), Some("nodes[0].config.label"));
    assert!(error.message().contains("duplicate JSON object key"));
    assert_eq!(
        Runner::build_with(duplicate, &registry, limits).unwrap_err(),
        error
    );
    assert_eq!(count.load(Ordering::Relaxed), 0);

    limits.compile.max_definition_bytes = text.len();
    Runner::build_with(&text, &registry, limits).expect("exact byte limit");
    assert_eq!(count.load(Ordering::Relaxed), 1);
}

#[test]
fn duplicate_json_keys_are_rejected_before_factories_build() {
    let count = Arc::new(AtomicUsize::new(0));
    let registry = registry(Arc::clone(&count));
    let inputs = [
        (
            r#"{"id":"x","entry":"a","id":"y","nodes":[{"id":"a","kind":"test"}]}"#,
            "id",
            "id",
        ),
        (
            r#"{"id":"x","entry":"a","nodes":[{"id":"a","kind":"test","config":{"value":1,"v\u0061lue":2}}]}"#,
            "value",
            "nodes[0].config.value",
        ),
    ];

    for (input, key, path) in inputs {
        let error = Runner::build(input, &registry).expect_err("duplicate key should fail");
        assert_eq!(error.path(), Some(path));
        assert_eq!(error.code(), Code::InvalidJson);
        assert!(
            error
                .message()
                .contains(&format!("duplicate JSON object key `{key}`"))
        );
    }
    assert_eq!(count.load(Ordering::Relaxed), 0);
}

#[test]
fn edge_limit_accepts_exact_and_rejects_one_past() {
    let registry = registry(Arc::new(AtomicUsize::new(0)));
    let input = r#"{
        "id":"edges",
        "entry":"a",
        "nodes":[
            {"id":"a","kind":"test"},
            {"id":"b","kind":"test"},
            {"id":"c","kind":"test"}
        ],
        "edges":[
            {"from":"a","to":"b","route":"next"},
            {"from":"b","to":"c","route":"next"}
        ]
    }"#;
    let mut limits = Limits::default();
    limits.compile.max_edges = 2;
    Runner::build_with(input, &registry, limits).expect("exact edge limit should compile");
    limits.compile.max_edges = 1;
    let error =
        Runner::build_with(input, &registry, limits).expect_err("one-past edge limit should fail");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
}

#[test]
fn factory_errors_include_the_node() {
    let mut registry = Registry::new();
    registry
        .register(
            "test",
            Build {
                count: Arc::new(AtomicUsize::new(0)),
                reject: true,
            },
        )
        .expect("registration should succeed");
    let error = Runner::build(
        r#"{"id":"x","entry":"bad","nodes":[{"id":"bad","kind":"test"}]}"#,
        &registry,
    )
    .expect_err("factory rejection should fail compilation");

    assert_eq!(error.code(), Code::InvalidConfiguration);
    assert!(error.message().contains("node 'bad'"));
}

#[test]
fn duplicate_edges_fail_before_building_components() {
    let count = Arc::new(AtomicUsize::new(0));
    let input = r#"{
        "id":"duplicate","entry":"a",
        "nodes":[{"id":"a","kind":"test"},{"id":"b","kind":"test"}],
        "edges":[
            {"from":"a","to":"b","route":"next"},
            {"from":"a","to":"b","route":"next"}
        ]
    }"#;
    let error = Runner::build(input, &registry(Arc::clone(&count))).expect_err("duplicate edge");
    assert_eq!(error.code(), Code::InvalidDefinition);
    assert_eq!(error.node(), Some("a"));
    assert_eq!(count.load(Ordering::Relaxed), 0);
}

#[test]
fn different_routes_can_reach_the_same_target() {
    let input = r#"{
        "id":"shared","entry":"a",
        "nodes":[{"id":"a","kind":"test"},{"id":"b","kind":"test"}],
        "edges":[
            {"from":"a","to":"b","route":"next"},
            {"from":"a","to":"b","route":"alternate"}
        ]
    }"#;
    Runner::build(input, &registry(Arc::new(AtomicUsize::new(0)))).expect("distinct routes");
}

#[test]
fn structured_definitions_share_limits_and_factory_order() -> Result<(), Error> {
    let count = Arc::new(AtomicUsize::new(0));
    let registry = registry(count.clone());
    let value = serde_json::json!({"id":"flow","entry":"a","nodes":[
        {"id":"a","kind":"test","config":{"label":"中文\"\n"}}
    ]});
    let text = value.to_string();
    let mut limits = Limits::default();
    limits.compile.max_definition_bytes = text.len();
    let runner = Runner::build_with(value.clone(), &registry, limits)?;
    assert_eq!(
        runner.id(),
        Runner::build_with(&text, &registry, limits)?.id()
    );
    assert!(Runner::build_with(format!(" {text}"), &registry, limits).is_err());
    let mut short = limits;
    short.compile.max_definition_bytes = text.len() - 1;
    let error = Runner::build_with(value.clone(), &registry, short).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert!(error.message().contains("definition bytes"));
    assert_eq!(count.load(Ordering::Relaxed), 2);
    let mut invalid = value;
    invalid["entry"] = "unknown".into();
    let reference = Runner::build(invalid.to_string(), &registry).unwrap_err();
    assert_eq!(Runner::build(invalid, &registry).unwrap_err(), reference);
    assert_eq!(count.load(Ordering::Relaxed), 2);
    Ok(())
}

#[test]
fn constructor_runs_once_per_node_and_reports_configuration_errors() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = Registry::new();
    let count = Arc::clone(&calls);
    registry.register("task", move |config: &Value| {
        count.fetch_add(1, Ordering::Relaxed);
        let label = config
            .as_str()
            .ok_or_else(|| Error::new(Code::InvalidConfiguration, "expected a route"))?;
        Ok(Complete {
            routes: vec![Route::new(label)?],
        })
    })?;
    let mut graph = serde_json::json!({
        "id":"pair", "entry":"a",
        "nodes":[{"id":"a","kind":"task","config":"next"},{"id":"b","kind":"task"}],
        "edges":[{"from":"a","to":"b","route":"next"}]
    });
    let error = Runner::build(graph.clone(), &registry).expect_err("missing config");
    assert_eq!(error.node(), Some("b"));
    assert_eq!(error.step(), None);
    assert_eq!(error.code(), Code::InvalidConfiguration);
    assert_eq!(calls.load(Ordering::Relaxed), 2);

    graph["nodes"][1]["config"] = "done".into();
    let runner = Runner::build(graph, &registry)?;
    drop(registry);
    let other = runner.clone();
    assert_eq!(other.id(), "pair");
    let output = pollster::block_on(runner.run(Message::new(7)))?;
    drop(runner);
    assert_eq!(output, pollster::block_on(other.run(Message::new(7)))?);
    assert_eq!(calls.load(Ordering::Relaxed), 4);
    Ok(())
}
