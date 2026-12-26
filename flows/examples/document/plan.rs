use flows::{Emit, Error, Outcome, Registry, Route, Runner, error::Code};
use serde_json::json;

use super::stage;

const STAGES: [&str; 4] = ["parse", "chunk", "embed", "store"];

pub(super) fn build(steps: usize) -> Result<Runner, Error> {
    let stages = STAGES
        .get(..steps)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::new(Code::InvalidConfiguration, "expected 1 to 4 steps"))?;
    let mut registry = Registry::new();
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for (index, &name) in stages.iter().enumerate() {
        nodes.push(json!({"id": name, "kind": name}));
        let next = if let Some(target) = stages.get(index + 1) {
            edges.push(json!({"from": name, "route": "next", "to": target}));
            Some("next")
        } else {
            None
        };
        registry.bind(name, next, move |ctx, message| {
            Box::pin(async move {
                let message = stage::run(ctx.id(), message)?;
                match next {
                    Some(route) => Ok(Outcome::Emit(vec![Emit::new(Route::new(route)?, message)])),
                    None => Ok(Outcome::Complete(message)),
                }
            })
        })?;
    }
    Runner::build(
        json!({
            "id": "document", "strict": true, "entry": stages[0],
            "nodes": nodes, "edges": edges
        }),
        &registry,
    )
}
