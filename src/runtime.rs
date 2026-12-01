mod action;
mod bindings;
mod condition;
mod context;
mod executor;
mod hit;
mod input;
mod r#match;
mod memory;
mod policy;
mod template;

#[cfg(any(test, feature = "internal-bench"))]
pub(crate) mod incremental;
#[cfg(test)]
mod test_support;

pub(crate) use context::{Context, eval_payloads};
pub(crate) use executor::execute_hits;
pub(crate) use input::{validate_fact_bytes, validate_facts};
pub(crate) use r#match::r#match;
pub(crate) use policy::apply_policy;
