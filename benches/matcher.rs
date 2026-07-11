#[path = "matcher/alpha.rs"]
mod alpha;
#[path = "matcher/cardinality.rs"]
mod cardinality;
#[path = "matcher/fixture.rs"]
mod fixture;
#[path = "matcher/join.rs"]
mod join;

use criterion::{criterion_group, criterion_main};

criterion_group!(
    matcher,
    alpha::alpha_filter,
    join::beta_join,
    join::composite_join,
    cardinality::quantified
);
criterion_main!(matcher);
