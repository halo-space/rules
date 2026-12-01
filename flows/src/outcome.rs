use crate::{Emit, Message};

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Emit(Vec<Emit>),
    Complete(Message),
}
