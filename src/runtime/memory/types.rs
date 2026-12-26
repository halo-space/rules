use std::collections::HashMap;

use super::FactHandle;

#[derive(Debug, Default)]
pub(super) struct Types(HashMap<String, Vec<FactHandle>>);

impl Types {
    pub(super) fn push(&mut self, kind: &str, handle: FactHandle) {
        if let Some(handles) = self.0.get_mut(kind) {
            handles.push(handle);
        } else {
            self.0.insert(kind.to_owned(), vec![handle]);
        }
    }

    pub(super) fn get(&self, kind: &str) -> &[FactHandle] {
        self.0.get(kind).map_or(&[], Vec::as_slice)
    }
}
