//! What a view does with one key, as decided by its bindings.

use super::bind_target::BindTarget;

/// The outcome of `ClassKeys::step`.
#[derive(Debug, PartialEq, Eq)]
pub enum KeyStep {
    /// Run this target.
    Run(BindTarget),
    /// The key was used (a sequence goes on, or an unbound sequence ended).
    Consumed,
    /// Not bound: the key is the view's input (text, a terminal) or a parent's.
    Ignored,
}
