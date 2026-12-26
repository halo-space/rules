use std::borrow::Cow;

use flows::{Message, Registry, Runner, decision};
use rules::{
    Cache, Compiler, Engine,
    json::{Source, decode},
};
use serde_json::json;

use super::{SOURCE, fact};

#[test]
fn text_conversion_reuses_the_input_buffer() {
    let text = SOURCE.to_owned();
    let address = text.as_ptr();
    for source in [Source::from(text.as_str()), Source::from(&text)] {
        let Source::Text(Cow::Borrowed(raw)) = source else {
            panic!("references must borrow the original text");
        };
        assert_eq!(raw.as_ptr(), address);
        assert_eq!(raw, SOURCE);
    }
    let moved: Source<'static> = text.into();
    let Source::Text(Cow::Owned(raw)) = moved else {
        panic!("a moved string must retain its allocation");
    };
    assert_eq!(raw.as_ptr(), address);
}

#[test]
fn plans_and_decoded_values_outlive_borrowed_text() -> Result<(), Box<dyn std::error::Error>> {
    let cache = Cache::new(1)?;
    let compiler = Compiler::new();
    let (value, direct, cached, runner) = {
        let text = SOURCE.to_owned();
        let graph = format!(
            r#"{{"id":"check","entry":"d","nodes":[{{"id":"d","kind":"decision","config":{{"rules":{text}}}}}]}}"#
        );
        let mut registry = Registry::new();
        decision::register(&mut registry)?;
        let value = decode(Source::from(&text), text.len())?;
        let direct = Engine::build(text.as_str())?;
        let cached = compiler.compile_cached(&text, &cache)?;
        let runner = Runner::build(Source::from(&graph), &registry)?;
        (value, direct, cached, runner)
    };
    let expected = direct.execute(fact())?;
    assert_eq!(cached.execute(fact())?, expected);
    assert_eq!(
        compiler.compile_cached(value, &cache)?.execute(fact())?,
        expected
    );
    assert_eq!(cache.len(), 1);
    let output = pollster::block_on(runner.run(Message::new(json!([fact()]))))?;
    assert_eq!(
        output.completions()[0].message().payload(),
        &json!(expected)
    );
    Ok(())
}
