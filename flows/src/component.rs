use crate::flow::{BoxFuture, Node};
use crate::{Message, Route};

mod factory;
pub use factory::Factory;

pub trait Component: Send + Sync {
    fn routes(&self) -> &[Route];

    fn execute<'a>(&'a self, context: &'a Node<'a>, message: Message) -> BoxFuture<'a>;
}
