//! Share complete bases, retaining only the changing suffix on later rows.
use std::rc::Rc;

pub(super) enum Indices {
    Empty,
    One(usize),
    Wide {
        base: Rc<[usize]>,
        suffix: Box<[usize]>,
    },
}

impl Indices {
    pub fn new(indices: &[usize], previous: Option<&Self>) -> Self {
        match indices {
            [] => return Self::Empty,
            [index] => return Self::One(*index),
            _ => {}
        }
        // Compare against a full base, never a chain of preceding rows.
        // Start a fresh group when copying the suffix would cost more than
        // the prefix saved. This also bounds the cost of changing groups.
        if let Some(Self::Wide { base, .. }) = previous {
            let shared = indices
                .iter()
                .zip(base.iter())
                .take_while(|(a, b)| a == b)
                .count();
            if shared >= indices.len() - shared {
                return Self::Wide {
                    base: Rc::clone(base),
                    suffix: indices[shared..].into(),
                };
            }
        }
        Self::Wide {
            base: indices.into(),
            suffix: Box::default(),
        }
    }

    pub fn parts(&self) -> (&[usize], &[usize]) {
        match self {
            Self::Empty => (&[], &[]),
            Self::One(index) => (std::slice::from_ref(index), &[]),
            Self::Wide { base, suffix } => (&base[..base.len() - suffix.len()], suffix),
        }
    }
}
