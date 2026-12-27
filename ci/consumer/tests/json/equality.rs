use rules::{
    Engine, Fact,
    error::{Code, Phase},
};
use serde_json::{Value, json};

// In a search the candidate is the left operand of the equality check.
const CHECKS: [(&str, bool); 8] = [
    ("r.left == r.right", true),
    ("r.left != r.right", false),
    ("r.right in r.items", true),
    ("r.right not in r.items", false),
    ("list.contains(r.items, r.right)", true),
    ("r.right in [r.left]", true),
    ("r.right not in [r.left]", false),
    ("list.contains([r.left], r.right)", true),
];

fn engine(condition: &str) -> Engine {
    Engine::build(json!({"schemaVersion":"1.0","id":"objects","rules":[{
        "id":"check","when":[{"type":"row","as":"r","where":condition}],"then":[]
    }]}))
    .expect("valid comparison")
}

fn orders(object: &Value) -> [Value; 6] {
    ["amz", "azm", "maz", "mza", "zam", "zma"].map(|order| {
        Value::Object(
            order
                .chars()
                .map(|c| {
                    let name = c.to_string();
                    let value = object[&name].clone();
                    (name, value)
                })
                .collect(),
        )
    })
}

fn input(left: &Value, right: &Value) -> Fact {
    Fact::new(
        "row",
        "1",
        json!({"left":left,"right":right,"items":[left]}),
    )
}

#[test]
fn objects_keep_input_order_and_stop_at_the_first_difference() {
    let left = orders(&json!({"a":[1,2],"m":1,"z":true}));
    for (condition, positive) in CHECKS {
        let engine = engine(condition);
        for (other, equal) in [
            (json!({"a":[1.0,2],"m":1.0,"z":true}), true),
            (json!({"a":[0,null],"m":"bad","z":null}), false),
            (json!({"a":[1,2],"m":0,"z":null}), false),
        ] {
            for right in orders(&other) {
                for candidate in &left {
                    let row = input(candidate, &right);
                    let before = row.data.to_string();
                    let result = engine.execute(row).unwrap();
                    assert_eq!(
                        result.stats.hits,
                        usize::from(positive == equal),
                        "{condition}"
                    );
                    assert_eq!(result.facts[0].data.to_string(), before);
                }
            }
        }
    }
}

#[test]
fn objects_report_the_same_first_error_in_every_key_order() {
    let left = orders(&json!({"a":1,"m":false,"z":0}));
    for (condition, _) in CHECKS {
        let engine = engine(condition);
        let mut first = None;
        for other in [
            json!({"a":"bad","m":true,"z":2}),
            json!({"a":"bad","m":null,"z":false}),
        ] {
            for right in orders(&other) {
                for candidate in &left {
                    let error = engine.execute(input(candidate, &right)).unwrap_err();
                    assert_eq!(error.code(), Code::ExpressionEvaluation, "{condition}");
                    assert_eq!(error.rule_id(), Some("check"));
                    assert_eq!(error.path(), Some("rules[0].when[0].where"));
                    assert_eq!(error.location().unwrap().phase(), Phase::Match);
                    assert_eq!(
                        error.message(),
                        "cannot compare number and string for equality"
                    );
                    let wire = serde_json::to_vec(&error.info()).unwrap();
                    assert_eq!(*first.get_or_insert_with(|| wire.clone()), wire);
                }
            }
        }
    }
}

#[cfg(feature = "precision")]
#[test]
fn numbers_are_checked_only_at_their_ordered_position() {
    use super::precision::number;

    let invalid = number("1e99999");
    let wide = number("18446744073709551616");
    let next = number("18446744073709551617");
    let left = json!({"z":0,"a":wide});
    for (condition, positive) in CHECKS {
        let engine = engine(condition);
        let different = json!({"z":invalid,"a":next});
        let result = engine.execute(input(&left, &different)).unwrap();
        assert_eq!(result.stats.hits, usize::from(!positive), "{condition}");

        let reached = json!({"z":invalid,"a":wide});
        let error = engine.execute(input(&left, &reached)).unwrap_err();
        assert_eq!(error.code(), Code::ExpressionEvaluation, "{condition}");
        assert_eq!(error.message(), "invalid floating-point number");
        assert_eq!(error.path(), Some("rules[0].when[0].where"));
    }
}
