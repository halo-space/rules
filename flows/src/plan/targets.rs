/// Keep the common single-target route inline. Only fan-out needs a list.
pub(crate) enum Targets {
    Exit,
    One(usize),
    Many(Vec<usize>),
}

impl Targets {
    pub(crate) fn push(&mut self, target: usize) {
        match self {
            Self::Exit => *self = Self::One(target),
            Self::One(first) => *self = Self::Many(vec![*first, target]),
            Self::Many(targets) => targets.push(target),
        }
    }

    pub(crate) fn as_slice(&self) -> &[usize] {
        match self {
            Self::Exit => &[],
            Self::One(target) => std::slice::from_ref(target),
            Self::Many(targets) => targets,
        }
    }
}
