use rules::error::Phase;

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
    let path = payload(&source);
    let error = wrap(
        Code::ComponentExecution,
        "decision execution failed",
        source,
    );
    match path {
        Some(path) => error.at(path),
        None => error,
    }
}

fn payload(source: &rules::Error) -> Option<String> {
    if !matches!(source.location()?.phase(), Phase::Fact | Phase::Limit) {
        return None;
    }
    let suffix = source.path()?.strip_prefix("facts")?;
    (suffix.is_empty() || suffix.starts_with('[')).then(|| format!("payload{suffix}"))
}

fn wrap(code: Code, message: &str, source: rules::Error) -> Error {
    Error::new(code, format!("{message}: {source}")).with_cause(source)
}
