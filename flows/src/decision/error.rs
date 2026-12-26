use crate::{Error, error::Code};

pub(super) fn build(source: rules::Error) -> Error {
    let path = source.path().unwrap_or("$").to_owned();
    wrap(
        Code::InvalidConfiguration,
        "cannot compile decision rules",
        source,
    )
    .at(path)
    .under("rules".to_owned())
}

pub(super) fn run(source: rules::Error) -> Error {
    wrap(
        Code::ComponentExecution,
        "decision execution failed",
        source,
    )
}

fn wrap(code: Code, message: &str, source: rules::Error) -> Error {
    Error::new(code, format!("{message}: {source}")).with_cause(source)
}
