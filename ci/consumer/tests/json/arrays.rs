use rules::{Decision, Engine, Error, Fact, error::Code};
use serde_json::{Value, json};

fn compare(expr: &str, data: &Value) -> Result<Decision, Error> {
    Engine::build(json!({"schemaVersion":"1.0","id":"arrays","rules":[{
        "id":"check","when":[{"type":"row","as":"r","where":expr}],"then":[]
    }]}))?
    .execute(Fact::new("row", "a", data.clone()))
}

#[test]
fn literal_and_input_arrays_agree_across_nested_boundaries() {
    let data = json!({
        "rows":[[{"z":true,"a":[1,2]},"a"],["row",1.0]],
        "item":{"a":[1.0,2],"z":true},
        "name":" a "
    });
    for op in ["==", "!="] {
        let expected = compare(&format!("r.rows {op} r.rows"), &data).unwrap();
        assert_eq!(expected.stats.hits, usize::from(op == "=="));
        let literal = "[[r.item,r.id],[r.type,1]]";
        let other = "[[r.item,string.trim(r.name)],['row',0+1]]";
        for (left, right) in [(literal, other), (literal, "r.rows"), ("r.rows", literal)] {
            let expr = format!("{left} {op} {right}");
            assert_eq!(compare(&expr, &data).unwrap(), expected, "{expr}");
        }
    }
}

#[test]
fn only_reached_type_errors_report_the_original_operand_order() {
    let data = json!({"items":[1,["a",true]],"num":[1],"text":["a"]});
    for op in ["==", "!="] {
        for other in ["[]", "[null]", "[0,null]", "[1,['b',0]]"] {
            let expr = format!("r.items {op} {other}");
            assert_eq!(
                compare(&expr, &data).unwrap().stats.hits,
                usize::from(op == "!=")
            );
        }
        for (left, right, kinds) in [
            ("[1,[r.id,0]]", "r.items", "number and boolean"),
            ("r.items", "[1,[r.id,0]]", "boolean and number"),
            ("[r.id]", "r.num", "string and number"),
            ("[1]", "r.text", "number and string"),
            ("[1]", "r.id", "array and string"),
            ("false", "[]", "boolean and array"),
        ] {
            let error = compare(&format!("{left} {op} {right}"), &data).unwrap_err();
            assert_eq!(error.code(), Code::ExpressionEvaluation);
            assert_eq!(error.path(), Some("rules[0].when[0].where"));
            assert_eq!(
                error.message(),
                format!("cannot compare {kinds} for equality")
            );
        }
    }
}

#[cfg(feature = "precision")]
#[test]
fn wide_numbers_and_invalid_tokens_keep_their_comparison_order() {
    use super::precision::number;

    let data = json!({
        "a": number("18446744073709551616"),
        "b": number("18446744073709551617"),
        "bad": number("1e99999")
    });
    for op in ["==", "!="] {
        let expr = format!("[r.a,r.bad] {op} [r.b,r.bad]");
        assert_eq!(
            compare(&expr, &data).unwrap().stats.hits,
            usize::from(op == "!=")
        );
        let expr = format!("[r.a,r.bad] {op} [r.a,r.bad]");
        let error = compare(&expr, &data).unwrap_err();
        assert_eq!(error.message(), "invalid floating-point number");
    }
}
