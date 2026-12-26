use rules::{Cache, Compiler, Engine, Fact, error::Code};
use serde_json::{Value, json};

use super::number;

fn definition(condition: &str) -> Value {
    json!({"schemaVersion":"1.0","id":"values","rules":[{
        "id":"check","when":[{"type":"row","as":"r","where":condition}],"then":[]
    }]})
}

fn row(x: &Value, y: &Value) -> Fact {
    Fact::new(
        "row",
        "1",
        json!({
            "x":x, "y":y, "items":[y],
            "left":{"v":[x]}, "right":{"v":[y]}, "objects":[{"v":[y]}]
        }),
    )
}

#[test]
fn adjacent_integers_remain_distinct_in_every_position() {
    let checks = [
        "r.x < r.y && r.y > r.x && r.x <= r.y && r.y >= r.x",
        "r.x != r.y && !(r.x == r.y)",
        "r.x not in r.items && !(r.x in r.items) && !list.contains(r.items, r.x)",
        "r.left != r.right && r.left not in r.objects && !list.contains(r.objects, r.left)",
        "r.y in r.items && r.right in r.objects && list.contains(r.objects, r.right)",
    ]
    .map(|expr| Engine::build(definition(expr)).unwrap());
    let wide = "9".repeat(1024);
    let next = format!("1{}", "0".repeat(1024));
    let neighbor = format!("{}8", "9".repeat(1023));
    for (a, b) in [
        ("9223372036854775808", "9223372036854775809"),
        ("18446744073709551615", "18446744073709551616"),
        ("18446744073709551616", "18446744073709551617"),
        (
            "170141183460469231731687303715884105727",
            "170141183460469231731687303715884105728",
        ),
        (
            "170141183460469231731687303715884105728",
            "170141183460469231731687303715884105729",
        ),
        (&neighbor, &wide),
        (&wide, &next),
    ] {
        let positive = row(&number(a), &number(b));
        let negative = row(&number(&format!("-{b}")), &number(&format!("-{a}")));
        for engine in &checks {
            for item in engine.batch([positive.clone(), negative.clone()]) {
                assert_eq!(item.unwrap().matched.len(), 1, "{a} < {b}");
            }
        }
    }
}

#[test]
fn integral_floats_match_only_the_represented_integer() {
    let equal = Engine::build(definition(
        "r.x == r.y && r.x in r.items && r.left == r.right",
    ))
    .unwrap();
    let larger = Engine::build(definition("r.x > r.y && r.x not in r.items")).unwrap();
    for (integer, next, float) in [
        (
            "18446744073709551616",
            "18446744073709551617",
            2.0_f64.powi(64),
        ),
        (
            "170141183460469231731687303715884105728",
            "170141183460469231731687303715884105729",
            2.0_f64.powi(127),
        ),
        (
            "10000000000000000303786028427003666890752",
            "10000000000000000303786028427003666890753",
            1e40,
        ),
    ] {
        let value = json!(float);
        for fact in [row(&number(integer), &value), row(&value, &number(integer))] {
            assert_eq!(equal.execute(fact).unwrap().matched.len(), 1);
        }
        assert_eq!(
            larger
                .execute(row(&number(next), &value))
                .unwrap()
                .matched
                .len(),
            1
        );
        let negative = number(&format!("-{integer}"));
        assert_eq!(
            equal
                .execute(row(&negative, &json!(-float)))
                .unwrap()
                .matched
                .len(),
            1
        );
    }
}

#[test]
fn compiled_payloads_retain_digits_in_text_values_and_cache_keys() {
    let cache = Cache::new(2).unwrap();
    let compiler = Compiler::new();
    let a = number("18446744073709551616");
    let b = number("18446744073709551617");
    let mut input = definition("r.x == target && r.x in [target]");
    for (target, hits) in [(&a, 1), (&b, 0), (&a, 1)] {
        input["payloads"] = json!([{"name":"target","value":target}]);
        let direct = compiler.compile(input.clone()).unwrap();
        let cached = compiler.compile_cached(input.to_string(), &cache).unwrap();
        let output = direct.execute(row(&a, &b)).unwrap();
        assert_eq!(output.matched.len(), hits);
        assert_eq!(cached.execute(row(&a, &b)).unwrap(), output);
    }
    assert_eq!(cache.len(), 2);
}

#[test]
fn invalid_float_only_fails_when_reached() {
    let item = row(&number("18446744073709551617"), &number("1e99999"));
    for condition in ["r.x in [r.x,r.y]", "list.contains([r.x,r.y], r.x)"] {
        let engine = Engine::build(definition(condition)).unwrap();
        assert_eq!(engine.execute(item.clone()).unwrap().matched.len(), 1);
    }
    for condition in ["r.x < r.y", "r.x == r.y", "r.x in [r.y,r.x]"] {
        let engine = Engine::build(definition(condition)).unwrap();
        let error = engine.execute(item.clone()).unwrap_err();
        assert_eq!(error.code(), Code::ExpressionEvaluation);
        assert_eq!(error.path(), Some("rules[0].when[0].where"));
    }
}
