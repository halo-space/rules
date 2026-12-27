use std::hint::black_box;
use std::time::Instant;

use serde_json::json;

use super::{Hit, Memory, Refs};
use crate::runtime::bindings::Row;
use crate::{Compiler, Error, Fact};

#[test]
fn resolve() -> Result<(), Error> {
    let memory = Memory::new(vec![Fact::new("item", "invoice-0001", json!({"qty":7}))]);
    let handle = memory.candidate_handles("item")[0];
    for width in [1, 16, 128, 512] {
        let when = (0..width)
            .map(|i| json!({"type":"item","as":format!("x{}",i*37%width)}))
            .collect::<Vec<_>>();
        let plan = Compiler::new().plan(
            json!({
                "schemaVersion":"1.0","id":"commands","rules":[{
                    "id":"record","when":when,"then":[]
                }]
            })
            .into(),
        )?;
        let rule = &plan.rules()[0];
        let bindings = rule
            .when
            .iter()
            .fold(Row::default(), |row, p| row.extend(&p.binding)(handle));
        let hit = Hit { rule, bindings };
        let (batch, rounds) = if cfg!(debug_assertions) {
            (1, 3)
        } else {
            (256, 31)
        };
        let mut times = Vec::with_capacity(rounds);
        for i in 0..rounds + 3 {
            let start = Instant::now();
            for _ in 0..batch {
                let refs = Refs::new(black_box(&hit), black_box(&memory))?;
                assert_eq!(black_box(&refs).entries().len(), width);
            }
            let elapsed = start.elapsed().as_nanos();
            if i >= 3 {
                times.push(elapsed);
            }
        }
        times.sort_unstable();
        println!("refs\t{width}\t{batch}\t{}", times[rounds / 2]);
    }
    Ok(())
}
