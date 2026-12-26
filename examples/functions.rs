use rules::{Compiler, Fact, Limits};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut limits = Limits::default();
    limits.compile.max_calls = 1;
    limits.run.max_calls = 100;
    limits.compile.max_call_bytes = 128;
    limits.run.max_call_bytes = 4096;
    let mut compiler = Compiler::with_limits(limits);
    compiler.register("sku.normalize", 1, |args| {
        let code = args[0].as_str().ok_or("expected a string")?;
        Ok(json!(code.trim().replace('-', "").to_ascii_uppercase()))
    })?;

    let engine = compiler.compile(
        r#"{
        "schemaVersion":"1.0", "id":"catalog",
        "payloads":[{"name":"wanted","expression":"sku.normalize('AB-123')"}],
        "rules":[{
            "id":"found",
            "when":[{"type":"item","as":"item","where":"sku.normalize(item.code) == wanted"}],
            "then":[{"type":"event","event":"found","payload":{"code":"{{wanted}}"}}]
        }]
    }"#,
    )?;
    let decision = engine.execute(Fact::new("item", "one", json!({"code":" ab123 "})))?;
    assert_eq!(decision.events[0].payload["code"], "AB123");
    println!("{}", serde_json::to_string_pretty(&decision.events)?);
    Ok(())
}
