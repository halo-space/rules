use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flows::{
    BoxFuture, Component, Error, Factory, Limits, Message, Outcome, Plan, Registry, Route,
    error::Code, flow::Context,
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

    fn execute<'a>(&'a self, _context: &'a Context<'a>, message: Message) -> BoxFuture<'a> {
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
    let plan = Plan::from_json(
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

    assert_eq!(plan.id(), "sample");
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
    Plan::from_json(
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
        let error = Plan::from_json(input, &registry).expect_err("invalid graph should fail");
        assert_eq!(error.code(), expected);
    }
}

#[test]
fn unknown_components_and_routes_are_rejected() {
    let registry = registry(Arc::new(AtomicUsize::new(0)));
    let unknown = Plan::from_json(
        r#"{"id":"x","entry":"a","nodes":[{"id":"a","kind":"missing"}]}"#,
        &registry,
    )
    .expect_err("unknown component should fail");
    assert_eq!(unknown.code(), Code::UnknownComponent);

    let route = Plan::from_json(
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
    let limits = Limits {
        max_nodes: 1,
        ..Limits::default()
    };
    let error = Plan::from_json_with_limits(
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
    Plan::from_json_with_limits(
        input,
        &registry,
        Limits {
            max_definition_bytes: input.len(),
            ..Limits::default()
        },
    )
    .expect("exact definition byte limit should compile");
    let error = Plan::from_json_with_limits(
        input,
        &registry,
        Limits {
            max_definition_bytes: input.len() - 1,
            ..Limits::default()
        },
    )
    .expect_err("one-past definition byte limit should fail");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert!(error.message().contains("definition bytes"));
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
        ),
        (
            r#"{"id":"x","entry":"a","nodes":[{"id":"a","kind":"test","config":{"value":1,"v\u0061lue":2}}]}"#,
            "value",
        ),
    ];

    for (input, key) in inputs {
        let error = Plan::from_json(input, &registry).expect_err("duplicate key should fail");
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
    Plan::from_json_with_limits(
        input,
        &registry,
        Limits {
            max_edges: 2,
            ..Limits::default()
        },
    )
    .expect("exact edge limit should compile");
    let error = Plan::from_json_with_limits(
        input,
        &registry,
        Limits {
            max_edges: 1,
            ..Limits::default()
        },
    )
    .expect_err("one-past edge limit should fail");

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
    let error = Plan::from_json(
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
    let error = Plan::from_json(input, &registry(Arc::clone(&count))).expect_err("duplicate edge");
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
    Plan::from_json(input, &registry(Arc::new(AtomicUsize::new(0)))).expect("distinct routes");
}

#[test]
fn structured_definitions_share_limits_and_factory_order() -> Result<(), Error> {
    let count = Arc::new(AtomicUsize::new(0));
    let registry = registry(count.clone());
    let value = serde_json::json!({"id":"flow","entry":"a","nodes":[
        {"id":"a","kind":"test","config":{"label":"中文\"\n"}}
    ]});
    let text = value.to_string();
    let limits = Limits {
        max_definition_bytes: text.len(),
        ..Limits::default()
    };
    let plan = Plan::from_value_with_limits(value.clone(), &registry, limits)?;
    assert_eq!(
        plan.id(),
        Plan::from_json_with_limits(&text, &registry, limits)?.id()
    );
    assert!(Plan::from_json_with_limits(format!(" {text}"), &registry, limits).is_err());
    let short = Limits {
        max_definition_bytes: text.len() - 1,
        ..limits
    };
    let error = Plan::from_value_with_limits(value.clone(), &registry, short).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert!(error.message().contains("definition bytes"));
    assert_eq!(count.load(Ordering::Relaxed), 2);
    let mut invalid = value;
    invalid["entry"] = "unknown".into();
    let reference = Plan::from_json(invalid.to_string(), &registry).unwrap_err();
    assert_eq!(Plan::from_value(invalid, &registry).unwrap_err(), reference);
    assert_eq!(count.load(Ordering::Relaxed), 2);
    Ok(())
}
