//! The borrowed invocation and future used by [`crate::Component`].

use std::future::Future;
use std::pin::Pin;

use crate::{Error, Outcome};

mod node;

pub use node::Node;

/// A sendable component future that can borrow the current [`Node`].
pub type BoxFuture<'a> = Pin<Box<dyn Future<Output = Result<Outcome, Error>> + Send + 'a>>;
