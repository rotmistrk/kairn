//! How the text of a binding is resolved.

/// `keymap bind` resolves like M-x; `keymap bind -tcl` prefers Tcl.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindMode {
    /// Class action, then kairn command, then Tcl command.
    Auto,
    /// Tcl, even when a kairn command or action has the same name.
    PreferTcl,
}
