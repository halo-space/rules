use std::sync::{Arc, Mutex};

use flows::{
    Completion, Emit, Error, Message, Observer, Outcome, Registry, Route, Runner,
    error::Code,
    inspect::{self, Check},
    observer::Call,
    run::Options,
};
use serde_json::{Value, json};

fn graph() -> Value {
    json!({"id":"routes","entry":"start","strict":true,
        "nodes":[
            {"id":"start","kind":"step","unhandled":["z"]},
            {"id":"b","kind":"step","unhandled":["y","z"]},
            {"id":"a","kind":"step","unhandled":["y","x","z"]},
            {"id":"c","kind":"step","unhandled":["x","z","y"]},
            {"id":"end","kind":"step","unhandled":["x","y","z"]}
        ],
        "edges":[
            {"from":"start","route":"x","to":"b"},
            {"from":"start","route":"y","to":"c"},
            {"from":"start","route":"x","to":"a"},
            {"from":"b","route":"x","to":"end"}
        ]
    })
}

fn registry() -> Result<Registry, Error> {
    let mut registry = Registry::new();
    registry.bind("step", ["z", "y", "x"], |node, message| {
        Box::pin(async move {
            let label = match node.id() {
                id if message.payload() == id => "unknown",
                "start" => {
                    return Ok(Outcome::Emit(vec![
                        Emit::new(Route::new("x")?, message.clone()),
                        Emit::new(Route::new("y")?, message.clone()),
                        Emit::new(Route::new("z")?, message),
                    ]));
                }
                "b" if message.payload() == "exit" => "y",
                _ => "x",
            };
            Ok(Outcome::Emit(vec![Emit::new(Route::new(label)?, message)]))
        })
    })?;
    Ok(registry)
}

#[derive(Default)]
struct Trace(Mutex<Vec<(usize, String, usize)>>);

impl Observer for Trace {
    fn on_route(&self, call: Call<'_>, route: &Route, count: usize) {
        self.0
            .lock()
            .unwrap()
            .push((call.step, route.to_string(), count));
    }
}

#[test]
fn shared_labels_keep_independent_exits_and_order() -> Result<(), Box<dyn std::error::Error>> {
    let registry = registry()?;
    let graph = graph();
    let preview = inspect::graph(graph.clone(), &registry)?;
    for (node, expected) in preview.nodes.iter().zip([
        &["z"][..],
        &["z", "y"],
        &["z", "y", "x"],
        &["z", "y", "x"],
        &["z", "y", "x"],
    ]) {
        let Check::Checked { routes, exits } = &node.check else {
            panic!("expected fixed routes")
        };
        assert_eq!(
            routes.iter().map(Route::as_str).collect::<Vec<_>>(),
            ["z", "y", "x"]
        );
        assert_eq!(
            exits.iter().map(|r| r.as_str()).collect::<Vec<_>>(),
            expected
        );
    }
    let runner = Runner::build(graph, &registry)?;
    drop(registry);
    for width in [1, 3] {
        let trace = Arc::new(Trace::default());
        let options = Options::new()
            .with_observer(trace.clone())
            .with_concurrency(width.try_into()?);
        let out = pollster::block_on(runner.explain(Message::new("ok"), options))?;
        let steps: Vec<_> = out.steps.iter().map(|step| step.node.as_ref()).collect();
        assert_eq!(steps, ["start", "b", "a", "c", "end"]);
        let exits: Vec<_> = out
            .output
            .completions()
            .iter()
            .map(|item| match item {
                Completion::Unhandled { node, route, .. } => (node.as_str(), route.as_str()),
                Completion::Complete { .. } => panic!("expected unhandled"),
            })
            .collect();
        assert_eq!(
            exits,
            [("start", "z"), ("a", "x"), ("c", "x"), ("end", "x")]
        );
        let log = trace.0.lock().unwrap();
        let events: Vec<_> = log.iter().map(|(s, r, n)| (*s, r.as_str(), *n)).collect();
        assert_eq!(
            events,
            [
                (1, "x", 2),
                (1, "y", 1),
                (1, "z", 0),
                (2, "x", 1),
                (3, "x", 0),
                (4, "x", 0),
                (5, "x", 0)
            ]
        );
    }
    let out = pollster::block_on(runner.run(Message::new("exit")))?;
    assert_eq!(out.stats().steps, 4);
    assert!(
        matches!(&out.completions()[1], Completion::Unhandled{node,route,..} if node=="b" && route.as_str()=="y")
    );
    Ok(())
}

#[test]
fn unknown_emissions_retain_the_node_and_step() -> Result<(), Error> {
    let runner = Runner::build(graph(), &registry()?)?;
    for (step, id) in [(1, "start"), (2, "b"), (3, "a")] {
        let error = pollster::block_on(runner.run(Message::new(id))).unwrap_err();
        assert_eq!(
            (error.code(), error.node(), error.step()),
            (Code::UnsupportedRoute, Some(id), Some(step))
        );
    }
    Ok(())
}

#[test]
fn a_later_node_still_checks_its_config_edges_and_coverage() -> Result<(), Error> {
    let registry = registry()?;
    let mut input = graph();
    input["nodes"][1]["config"] = json!({"bad":true});
    input["edges"][3]["route"] = json!("wrong");
    input["nodes"][1]["unhandled"] = json!(["other", "unknown"]);
    for (path, label) in [
        ("nodes[1].config", "configuration"),
        ("edges[3].route", "wrong"),
        ("nodes[1].unhandled[0]", "other"),
        ("nodes[1].unhandled", "'z'"),
    ] {
        let error = Runner::build(input.clone(), &registry).unwrap_err();
        assert_eq!(
            error.info(),
            inspect::graph(input.to_string(), &registry)
                .unwrap_err()
                .info()
        );
        assert_eq!(error.node(), Some("b"));
        assert_eq!(error.path(), Some(path));
        assert!(error.message().contains(label), "{error}");
        match path {
            "nodes[1].config" => input["nodes"][1]["config"] = Value::Null,
            "edges[3].route" => input["edges"][3]["route"] = json!("x"),
            _ => input["nodes"][1]["unhandled"] = json!([]),
        }
    }
    Ok(())
}
