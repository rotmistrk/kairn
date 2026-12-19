//! EditorView — kairn's editor: type alias for txv_edit EditorView<KairnDelegate>.
//!
//! KairnDelegate provides:
//! - Git gutter signs
//! - Diagnostics underlines
//! - Blame gutter
//! - LSP integration (completion, signature, goto)
//! - Autosave, disk change detection
//!
//! Diff mode is a SEPARATE DiffView component, not part of EditorView.

pub mod build;
mod delegate;
mod delegate_accessors;
mod delegate_diff;
mod delegate_hooks;
mod delegate_keys;
mod delegate_signs;
pub mod diff_model;
pub mod diff_opts;
mod handle_action;
mod handle_command_event;
mod handle_completion;
mod handle_completion_accept;
mod handle_deferred;
mod handle_signature;
mod handle_tick;
mod hunk_ops;
mod md_col_select;
mod md_diagram_cache;
mod md_diagram_keys;
mod md_diagram_lang;
mod md_diagram_paint;
mod md_diagram_shown;
mod md_diagram_styles;
pub(crate) mod md_diagram_window;
pub(crate) mod md_diagrams;
mod md_layouts;
mod md_table_apply;
mod md_table_cells;
mod md_table_columns;
mod md_table_ctx;
mod md_table_keys;
mod md_table_move;
mod md_table_normal;
mod md_table_select;
pub(crate) mod md_table_sort;
pub(crate) mod md_tables;
mod md_tables_ctx;
pub mod methods;
pub mod methods_diff;
pub mod sbs_model;
mod typed_key;

pub use delegate::KairnDelegate;
pub use methods::EditorViewExt;
pub use methods_diff::EditorViewDiffExt;

/// Kairn's editor view.
pub type EditorView = txv_edit::view::EditorView<KairnDelegate>;
