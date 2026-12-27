use flows::{Registry, Runner, error::Code as FlowCode};
use rules::{
    Cache, Compiler,
    error::{Code, Phase},
    json::decode,
};

fn check(text: &str, path: &str, position: &str) {
    let json = decode(text, text.len()).unwrap_err();
    assert_eq!(json.code(), Code::InvalidJson);
    let compiler = Compiler::new();
    let cache = Cache::new(1).unwrap();
    let rule = compiler.compile_cached(text, &cache).unwrap_err();
    assert_eq!(rule.code(), Code::InvalidSchema);
    assert_eq!(rule, compiler.validate(text.to_owned()).unwrap_err());
    assert_eq!(rule, compiler.compile(text).unwrap_err());
    assert!(cache.is_empty());

    for error in [json, rule] {
        assert_eq!(error.path(), Some(path));
        assert!(error.message().ends_with(position), "{error}");
        let info = error.info();
        assert_eq!(info.path(), Some(path));
        let location = info.location().unwrap();
        assert_eq!(location.phase(), Phase::Compile);
        assert_eq!(location.path(), path);
        let wire = serde_json::to_vec(&info).unwrap();
        assert_eq!(
            serde_json::from_slice::<rules::error::Info>(&wire).unwrap(),
            info
        );
    }

    let registry = Registry::new();
    let flow = Runner::build(text, &registry).unwrap_err();
    assert_eq!(flow, Runner::build(text.to_owned(), &registry).unwrap_err());
    assert_eq!(flow.code(), FlowCode::InvalidJson);
    assert_eq!(flow.path(), Some(path));
    assert!(flow.message().contains(position), "{flow}");
    let info = flow.info();
    assert_eq!(info.path(), Some(path));
    assert_eq!(
        (info.node(), info.step(), info.source()),
        (None, None, None)
    );
    let wire = serde_json::to_vec(&info).unwrap();
    assert_eq!(
        serde_json::from_slice::<flows::error::Info>(&wire).unwrap(),
        info
    );
}

#[test]
fn escaped_names_retain_the_second_key_position_before_its_value() {
    let leaf = r#"  "qty":1,"\u0071ty""#;
    for (start, path) in [
        (
            r#"{"rules":[{},{"then":[{},{"payload":{"lines":[0,{"#,
            "rules[1].then[1].payload.lines[1].qty",
        ),
        (r#"{"nodes":[{},{"config":{"#, "nodes[1].config.qty"),
        (
            r#"{"nodes":[{"config":{"rules":{"rules":[{"then":[{"args":{"#,
            "nodes[0].config.rules.rules[0].then[0].args.qty",
        ),
        (r#"[{"a.b":{"":{"#, r#"[0]["a.b"][""].qty"#),
    ] {
        let position = format!("at line 3 column {}", leaf.len());
        for suffix in ["", ":@", ":2}"] {
            check(&format!("{start}\r\n\n{leaf}{suffix}"), path, &position);
        }
    }
}

#[test]
fn literal_number_markers_and_quoted_keys_keep_their_own_paths() {
    for (line, path) in [
        (
            r#""$serde_json::private::Number":18446744073709551617,"\u0024serde_json::private::Number""#,
            r#"["$serde_json::private::Number"]"#,
        ),
        (r#""a\"b":0,"a\u0022b""#, r#"["a\"b"]"#),
        (r#""价":0,"\u4ef7""#, r#"["价"]"#),
        (r#""\ud83d\ude00":0,"😀""#, r#"["😀"]"#),
    ] {
        let text = format!("{{\n{line}:2}}");
        check(&text, path, &format!("at line 2 column {}", line.len()));
    }
}
