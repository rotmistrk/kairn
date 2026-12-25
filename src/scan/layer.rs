//! The sources of scan rules, in the order they apply.

/// Where a rule comes from; later layers override earlier ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    Builtin,
    User,
    Project,
}

impl Layer {
    /// Name shown by `scan show`.
    pub fn name(self) -> &'static str {
        match self {
            Layer::Builtin => "built-in",
            Layer::User => "user",
            Layer::Project => "project",
        }
    }
}
