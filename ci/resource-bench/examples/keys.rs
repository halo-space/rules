//! Retained join keys. Run with serde_json/arbitrary_precision.
use rules::{Engine, Fact};
use serde_json::{Value, json};

#[path = "../src/meter.rs"]
mod meter;

const ROWS: usize = 1024;
const WIDTH: usize = 24;

#[derive(Clone, Copy, Debug)]
enum Case {
    Repeated,
    Shared,
    Distinct,
}

impl Case {
    fn columns(self, i: usize) -> (usize, usize) {
        match self {
            Self::Repeated => (0, 0),
            Self::Shared => (0, i),
            Self::Distinct => (i, i),
        }
    }
}

fn fields(case: Case, count: usize, row: usize) -> Result<Value, serde_json::Error> {
    let mut data = serde_json::Map::new();
    for column in 0..count {
        // In a miss only the final column fails against the middle row.
        let id = if row == ROWS && column + 1 < count {
            ROWS / 2
        } else {
            row
        };
        let (part, _) = case.columns(column);
        let text = format!("{}{part:02}{id:04}", "1".repeat(1022));
        data.insert(format!("k{column}"), serde_json::from_str(&text)?);
    }
    Ok(Value::Object(data))
}

fn run(case: Case, width: usize, target: usize) -> Result<(), Box<dyn std::error::Error>> {
    let condition = (0..width)
        .map(|i| {
            let (current, previous) = case.columns(i);
            format!("b.k{current} == a.k{previous}")
        })
        .collect::<Vec<_>>()
        .join(" && ");
    let engine = Engine::build(json!({
        "schemaVersion":"1.0", "id":"keys", "rules":[{
            "id":"join", "when":[
                {"type":"prefix","as":"a"},
                {"type":"row","as":"b","where":condition}
            ],"then":[]
        }]
    }))?;
    let (current, previous) = case.columns(width - 1);
    let mut facts = vec![Fact::new(
        "prefix",
        "p",
        fields(case, previous + 1, target)?,
    )];
    for i in 0..ROWS {
        facts.push(Fact::new(
            "row",
            i.to_string(),
            fields(case, current + 1, i)?,
        ));
    }

    meter::reset();
    let decision = engine.execute(facts)?;
    let alloc = meter::snapshot();
    let hits = usize::from(target < ROWS);
    assert_eq!(decision.stats.visits, 1 + ROWS + hits);
    assert_eq!(decision.stats.hits, hits);
    if hits == 1 {
        assert_eq!(decision.matched[0].bindings["b"].id, target.to_string());
    }
    println!(
        "{case:?}\t{width}\t{}\t{}\t{}\t{hits}",
        alloc.calls, alloc.peak_bytes, decision.stats.visits
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("case\twidth\tallocations\tpeak_bytes\tvisits\thits");
    run(Case::Repeated, 1, ROWS)?;
    run(Case::Distinct, 2, ROWS)?;
    for case in [Case::Repeated, Case::Shared, Case::Distinct] {
        run(case, WIDTH, ROWS)?;
        run(case, WIDTH, ROWS / 2)?;
    }
    Ok(())
}
