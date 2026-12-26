use std::hint::black_box;
use std::time::Instant;

use serde_json::json;

use crate::expression::{Budget, Expr, Scope, evaluate, parser};
use crate::{Compiler, Error, Fact, Limits};

#[test]
fn switches() -> Result<(), Error> {
    for (count, reads) in [
        (1, 1),
        (32, 1),
        (1024, 0),
        (1024, 1),
        (1024, 8),
        (32, 32),
        (1024, 1024),
    ] {
        measure(count, reads)?;
    }
    Ok(())
}

fn measure(count: usize, reads: usize) -> Result<(), Error> {
    let limits = Limits::default();
    let vars = (0..count)
        .map(|i| json!({"name":format!("v{i}"),"expression":"o.qty"}))
        .collect::<Vec<_>>();
    let plan = Compiler::new().plan(
        json!({
            "schemaVersion":"1.0","id":"slots","rules":[{
                "id":"test","vars":vars,"when":[{"type":"order","as":"o"}],"then":[]
            }]
        })
        .into(),
    )?;
    let paths = (count - reads..count)
        .map(|i| parser::path(&format!("v{i}"), &limits.compile).map(Expr::Path))
        .collect::<Result<Vec<_>, _>>()?;
    let budget = Budget::run(&limits.run);
    let orders = [1, 2].map(|n| Fact::new("order", n.to_string(), json!({"qty":n})));
    let (width, rounds) = if cfg!(debug_assertions) {
        (4, 3)
    } else {
        (128, 31)
    };
    let mut scopes = (0..width)
        .map(|_| {
            let mut scope = Scope::new(&budget);
            scope.bind_vars(plan.rules()[0].vars.as_deref());
            scope.insert_fact("o", &orders[0]);
            scope
        })
        .collect::<Vec<_>>();
    let mut times = Vec::with_capacity(rounds);
    for i in 0..rounds + 3 {
        // Populate independent scopes before timing the switch alone.
        for scope in &scopes {
            for path in &paths {
                assert_eq!(evaluate(path, scope)?, orders[i % 2].data["qty"]);
            }
        }
        let next = &orders[(i + 1) % 2];
        let start = Instant::now();
        for scope in &mut scopes {
            black_box(scope).insert_fact("o", next);
        }
        let nanos = start.elapsed().as_nanos();
        if i >= 3 {
            times.push(nanos);
        }
    }
    times.sort_unstable();
    println!("switch\t{count}\t{reads}\t{width}\t{}", times[rounds / 2]);
    Ok(())
}
