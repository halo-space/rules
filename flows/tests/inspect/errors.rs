use flows::{Error, Limits, Registry, Runner, error::Code, inspect, limits::Compile};
use serde_json::{Value, json};

use super::{graph, registry};

fn same(input: &Value, registry: &Registry, compile: Compile) -> Error {
    let limits = Limits {
        compile,
        ..Limits::default()
    };
    let error = Runner::build_with(input.clone(), registry, limits).unwrap_err();
    let value_error = inspect::graph_with(input.clone(), registry, compile).unwrap_err();
    assert_eq!(error.info(), value_error.info());
    assert_eq!(error, value_error);
    let text = input.to_string();
    let built = Runner::build_with(&text, registry, limits).unwrap_err();
    let inspected = inspect::graph_with(&text, registry, compile).unwrap_err();
    assert_eq!(built.info(), inspected.info());
    assert_eq!(built, inspected);
    // Raw text and compact JSON have distinct byte accounting diagnostics.
    assert_eq!(
        (error.code(), error.node(), error.path()),
        (built.code(), built.node(), built.path())
    );
    error
}

#[test]
fn graph_errors_precede_missing_registrations_even_without_a_registry() {
    let registry = Registry::new();
    for (pointer, value) in [
        ("/nodes/2/kind", json!(false)),
        ("/nodes/0/id", json!("left")),
        ("/entry", json!("absent")),
        ("/edges/0/to", json!("missing")),
        ("/edges/0/to", json!("split")),
        ("/edges/1/to", json!("result")),
        (
            "/edges/3",
            json!({"from":"result", "route":"done", "to":"split"}),
        ),
        ("/nodes/0/join/1", json!("right")),
        ("/nodes/2/unhandled", json!(["skip", "skip"])),
        ("/nodes/2/unhandled", json!(["go"])),
    ] {
        let mut input = graph();
        *input.pointer_mut(pointer).unwrap() = value;
        let error = same(&input, &registry, Compile::default());
        assert_ne!(error.code(), Code::UnknownComponent);
        assert_eq!(error, inspect::graph(input, None).unwrap_err());
    }
    for text in ["{", r#"{"nodes":[],"nodes":[]}"#, "[]"] {
        assert_eq!(
            inspect::graph(text, None).unwrap_err(),
            Runner::build(text, &registry).unwrap_err()
        );
    }
}

#[test]
fn compile_limits_and_raw_text_admission_match_construction() -> Result<(), Error> {
    let registry = registry()?;
    let input = graph();
    let text = input.to_string();
    let exact = Compile {
        max_definition_bytes: text.len(),
        max_nodes: 4,
        max_edges: 4,
    };
    inspect::graph_with(input.clone(), &registry, exact)?;
    let padded = format!(" {text}");
    let limits = Limits {
        compile: exact,
        ..Limits::default()
    };
    assert_eq!(
        inspect::graph_with(&padded, None, exact).unwrap_err(),
        Runner::build_with(&padded, &registry, limits).unwrap_err()
    );
    for compile in [
        Compile {
            max_nodes: 3,
            ..exact
        },
        Compile {
            max_edges: 3,
            ..exact
        },
        Compile {
            max_definition_bytes: text.len() - 1,
            ..exact
        },
    ] {
        let error = same(&input, &registry, compile);
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!(
            error,
            inspect::graph_with(input.clone(), None, compile).unwrap_err()
        );
    }
    Ok(())
}

#[test]
fn all_kinds_resolve_before_any_handler_checks() -> Result<(), Error> {
    let registry = registry()?;
    let mut input = graph();
    input["nodes"][0]["config"] = json!({"bad": 1});
    input["nodes"][3]["kind"] = json!("missing");
    let error = same(&input, &registry, Compile::default());
    assert_eq!(error.code(), Code::UnknownComponent);
    assert_eq!(error.node(), Some("right"));
    assert_eq!(error.path(), Some("nodes[3].kind"));
    input["nodes"][2]["unhandled"] = json!(["go"]);
    let error = same(&input, &registry, Compile::default());
    assert_eq!(error.path(), Some("nodes[2].unhandled[0]"));
    Ok(())
}

#[test]
fn bound_config_routes_and_strict_coverage_use_build_diagnostics() -> Result<(), Error> {
    let mut registry = registry()?;
    registry.bind("repeated", ["done", "done"], |_, _| panic!())?;
    for (pointer, value, path) in [
        ("/nodes/0/kind", json!("repeated"), "nodes[0].config"),
        ("/nodes/1/config", json!([]), "nodes[1].config"),
        ("/edges/0/route", json!("typo"), "edges[0].route"),
        (
            "/nodes/2/unhandled/1",
            json!("typo"),
            "nodes[2].unhandled[1]",
        ),
    ] {
        let mut input = graph();
        *input.pointer_mut(pointer).unwrap() = value;
        input["strict"] = json!(true);
        let error = same(&input, &registry, Compile::default());
        assert_eq!(error.path(), Some(path));
    }
    let mut input = graph();
    input["strict"] = json!(true);
    let error = same(&input, &registry, Compile::default());
    assert_eq!(error.path(), Some("nodes[2].unhandled"));
    input["nodes"][2]["unhandled"] = json!(["skip", "other", "failed"]);
    assert!(inspect::graph(input.clone(), &registry)?.strict);
    Runner::build(input, &registry)?;
    Ok(())
}

#[test]
fn fixed_handlers_have_identical_acceptance_and_first_error() -> Result<(), Error> {
    let registry = registry()?;
    for strict in [false, true] {
        for kind in ["start", "missing", "task"] {
            for route in ["go", "invalid", "skip"] {
                for config in [Value::Null, json!({}), json!(true)] {
                    for exits in [
                        json!([]),
                        json!(["skip"]),
                        json!(["skip", "other", "failed"]),
                        json!(["failed", "go"]),
                        json!(["typo"]),
                        json!(["skip", "skip"]),
                    ] {
                        let mut input = graph();
                        input["strict"] = json!(strict);
                        input["nodes"][2]["kind"] = json!(kind);
                        input["nodes"][2]["config"] = config.clone();
                        input["nodes"][2]["unhandled"] = exits;
                        input["edges"][1]["route"] = json!(route);
                        let preview = inspect::graph(input.clone(), &registry);
                        let runner = Runner::build(input.clone(), &registry);
                        assert_eq!(preview.err(), runner.err(), "{input}");
                    }
                }
            }
        }
    }
    Ok(())
}
