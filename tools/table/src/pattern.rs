//! One condition column creates one native fact pattern.
use rules::Mode;
use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub struct Pattern<'a> {
    kind: &'a str,
    binding: &'a str,
    mode: Mode,
}

impl<'a> Pattern<'a> {
    pub fn parse(name: &'a str, mode: Mode) -> Result<Self, &'static str> {
        let (kind, binding) = name.split_once(':').ok_or("expected type and binding")?;
        if kind.trim().is_empty()
            || kind.trim() != kind
            || binding.trim().is_empty()
            || binding.trim() != binding
            || binding.contains(':')
        {
            return Err("expected type and binding");
        }
        Ok(Self {
            kind,
            binding,
            mode,
        })
    }

    pub fn binding(self) -> (&'a str, Mode) {
        (self.binding, self.mode)
    }

    pub fn build(self, text: &str) -> Result<Value, &'static str> {
        let mut pattern = json!({"type": self.kind, "as": self.binding});
        if self.mode != Mode::One {
            pattern["mode"] = json!(self.mode);
        }
        match text.trim() {
            "" => return Err("empty predicate, use * to match any fact"),
            "*" => {}
            _ => pattern["where"] = json!(text),
        }
        Ok(pattern)
    }
}
