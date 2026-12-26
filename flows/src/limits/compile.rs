/// Limits checked before component factories are called.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Compile {
    /// Maximum UTF-8 bytes accepted in one JSON flow definition.
    pub max_definition_bytes: usize,
    /// Nodes in one graph.
    pub max_nodes: usize,
    /// Edges in one graph.
    pub max_edges: usize,
}

impl Default for Compile {
    fn default() -> Self {
        Self {
            max_definition_bytes: 4 * 1024 * 1024,
            max_nodes: 1_024,
            max_edges: 4_096,
        }
    }
}
