use rules::{
    Cache, Compiler, Fact, Limits,
    error::{Code, Phase},
};
use serde_json::{Value, json};

use super::{rejected, rule};

const MAX: usize = 127;
const NESTING: &str = "expression parser nesting";
const TREE: &str = "expression AST depth";
const CONDITION: &str = "rules[0].when[0].where";

fn compiler(depth: usize) -> Compiler {
    let mut limits = Limits::default();
    limits.compile.max_expression_depth = depth;
    Compiler::with_limits(limits)
}

fn wrap(open: &str, close: &str, n: usize) -> String {
    format!("{}true{}", open.repeat(n), close.repeat(n))
}

fn limit(c: &Compiler, input: Value, path: &str, resource: &str, max: usize) {
    let error = rejected(c, &input.to_string());
    assert_eq!(c.compile(input).unwrap_err(), error);
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.path(), Some(path));
    let location = error.location().unwrap();
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), resource);
    assert!(
        error
            .message()
            .contains(&format!("maximum {max}, attempted {}", max + 1))
    );
    let info = error.info();
    assert_eq!(info.path(), Some(path));
    assert_eq!(info.location(), Some(location));
}

#[test]
fn parser_depth_includes_redundant_groups() {
    for depth in [1, 4, 16, 64, MAX, usize::MAX] {
        let c = compiler(depth);
        let max = depth.min(MAX);
        c.validate(rule(&wrap("(", ")", max))).unwrap();
        limit(&c, rule(&wrap("(", ")", max + 1)), CONDITION, NESTING, max);
    }
    let c = compiler(0);
    limit(&c, rule("true"), CONDITION, TREE, 0);
    limit(&c, rule("[]"), CONDITION, NESTING, 0);
}

#[test]
fn nested_syntax_uses_bounded_worker_stack() {
    std::thread::Builder::new()
        .stack_size(1024 * 1024)
        .spawn(|| {
            let c = compiler(1_202);
            for (open, close) in [
                ("(", ")"),
                ("!", ""),
                ("-", ""),
                ("[", "]"),
                ("exists(", ")"),
            ] {
                c.validate(rule(&wrap(open, close, MAX - 1))).unwrap();
                limit(&c, rule(&wrap(open, close, 1_200)), CONDITION, NESTING, MAX);
            }
            limit(&c, rule(&wrap("true && ", "", 1_200)), CONDITION, TREE, MAX);
        })
        .expect("spawn parser worker")
        .join()
        .expect("worker should return normally");
}

#[test]
fn tree_depth_counts_nodes_but_not_siblings_or_groups() {
    let c = compiler(usize::MAX);
    for (open, close) in [
        ("!", ""),
        ("[", "]"),
        ("string.trim(", ")"),
        ("true || ", ""),
    ] {
        c.validate(rule(&wrap(open, close, MAX - 1))).unwrap();
        limit(&c, rule(&wrap(open, close, MAX)), CONDITION, TREE, MAX);
    }
    let items = vec!["(1)"; 500].join(",");
    compiler(2).validate(rule(&format!("[{items}]"))).unwrap();
    limit(&compiler(1), rule("[[]]"), CONDITION, NESTING, 1);
    let mut c = compiler(1);
    c.register("ready", 0, |_| Ok(json!(true))).unwrap();
    c.validate(rule("ready()")).unwrap();
    limit(&c, rule("(ready())"), CONDITION, NESTING, 1);
}

#[test]
fn rejected_inputs_do_not_pollute_the_cache() {
    let c = compiler(usize::MAX);
    let cache = Cache::new(1).unwrap();
    let valid = rule(&wrap("!", "", MAX - 1));
    let engine = c.compile_cached(valid.clone(), &cache).unwrap();
    let bytes = cache.bytes();
    let error = c
        .compile_cached(rule(&wrap("(", ")", 1_200)), &cache)
        .unwrap_err();
    assert_eq!(error.rule_id(), Some("check"));
    assert_eq!(error.path(), Some(CONDITION));
    assert_eq!((cache.len(), cache.bytes()), (1, bytes));
    let item = Fact::new("item", "1", json!({}));
    let expected = engine.execute(item.clone()).unwrap();
    assert_eq!(expected.matched.len(), 1);
    assert_eq!(
        c.compile_cached(valid, &cache)
            .unwrap()
            .execute(item)
            .unwrap(),
        expected
    );
}

#[test]
fn all_expression_sites_report_the_original_field() {
    let c = compiler(usize::MAX);
    let source = wrap("(", ")", 1_200);
    let mut input = rule("true");
    input["payloads"] = json!([{"name":"flag","expression":source}]);
    limit(&c, input, "payloads[0].expression", NESTING, MAX);
    let mut input = rule("true");
    input["rules"][0]["vars"] = json!([{"name":"flag","expression":source}]);
    limit(&c, input, "rules[0].vars[0].expression", NESTING, MAX);
    let mut input = rule("true");
    input["rules"][0]["then"] = json!([{"type":"assign","target":"i.flag","value":source}]);
    limit(&c, input, "rules[0].then[0].value", NESTING, MAX);
    let mut input = rule("true");
    input["rules"][0]["then"] = json!([{"type":"event","event":"test",
        "payload":{"items":[0,format!("value={{{{ {source} }}}}")]}}]);
    limit(&c, input, "rules[0].then[0].payload.items[1]", NESTING, MAX);
}

#[test]
fn precedence_and_delimiters_preserve_evaluation_order() {
    let c = Compiler::new();
    for expr in [
        "!!true || false && 1 / 0 > 0",
        "10 - 3 - 2 == 5 && 8 / 4 / 2 == 1",
        "1 + 2 * 3 == 7 && (1 + 2) * 3 == 9",
        "1 < 2 == true && 1 + 2 not in [0, 1 * 2]",
        "list.contains([0, -(-3), 1 + 4], 6 / 2)",
        "list.length([[], [1], [1, 2]]) == 3",
        "i.arr?.[0] in [true, false] && !false",
    ] {
        let engine = c.compile(rule(expr)).unwrap();
        let out = engine
            .execute(Fact::new("item", "1", json!({"arr":[true]})))
            .unwrap();
        assert_eq!(out.matched.len(), 1, "{expr}");
    }
    for expr in [
        "(",
        "()",
        "1 not 2",
        "[,]",
        "[1,]",
        "[1)",
        "1 +",
        "list.length(1,)",
        "list.length()",
    ] {
        let error = rejected(&c, &rule(expr).to_string());
        assert_eq!(error.code(), Code::ExpressionParse, "{expr}");
        assert_eq!(error.path(), Some(CONDITION));
    }
}
