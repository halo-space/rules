mod budget;
mod cardinality;
mod dependencies;
mod derived;
mod evaluation;
mod keys;
mod mutation;
mod propagation;
mod snapshot;
mod state;
mod topology;

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use snapshot::MatchSnapshot;
pub(crate) use state::State;
pub(crate) use topology::Network;
#[cfg(feature = "internal-bench")]
pub(crate) use topology::Unsupported;
