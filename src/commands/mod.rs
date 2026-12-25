//! Kairn-specific command identifiers.
//! Core commands (CM_QUIT, CM_CLOSE, etc.) live in txv_core::commands.

mod base_change;
mod closed_tab;
mod content_changed;
mod context;
mod data;
mod diff_split_request;
mod hook_fire;
mod open_file_request;
mod roots_changed_data;
mod split_request;
mod view_context_builder;

pub use base_change::BaseChange;
pub use closed_tab::ClosedTab;
pub use content_changed::ContentChanged;
pub use context::ViewContext;
pub use data::ConfirmContext;
pub use diff_split_request::DiffSplitRequest;
pub use hook_fire::HookFire;
pub use open_file_request::OpenFileRequest;
pub use roots_changed_data::RootsChangedData;
pub use split_request::SplitRequest;
pub use view_context_builder::ViewContextBuilder;

use txv_core::event::CommandId;

// File operations
pub const CM_APP_BASE: CommandId = txv_core::commands::CM_TXV_MAX + 1;
pub const CM_OPEN_FILE: CommandId = CM_APP_BASE;
pub const CM_SAVE: CommandId = CM_APP_BASE + 1;
pub const CM_NEW_SHELL: CommandId = CM_APP_BASE + 2;
pub const CM_NEW_KIRO: CommandId = CM_APP_BASE + 3;
pub const CM_FILE_DELETED: CommandId = CM_APP_BASE + 4;
pub const CM_FILE_CLOSED: CommandId = CM_APP_BASE + 5;
pub const CM_OPEN_FILE_FOCUS: CommandId = CM_APP_BASE + 6;

// Display
pub const CM_SHOW_HELP: CommandId = CM_APP_BASE + 30;
pub const CM_SHOW_MESSAGES: CommandId = CM_APP_BASE + 31;

// Tab close (app-level: save prompts, then CM_FILE_CLOSED with a ClosedTab)
pub const CM_TAB_CLOSE: CommandId = CM_APP_BASE + 17;

// Command mode
pub const CM_COMMAND_MODE: CommandId = CM_APP_BASE + 40;
pub const CM_EXECUTE_COMMAND: CommandId = CM_APP_BASE + 41;
pub const CM_SHELL_OUTPUT: CommandId = CM_APP_BASE + 42;
pub const CM_SET_GLOBAL: CommandId = CM_APP_BASE + 43;

// Editor status
pub const CM_MODE_CHANGED: CommandId = CM_APP_BASE + 50;
pub const CM_CURSOR_MOVED: CommandId = CM_APP_BASE + 51;
pub const CM_DIAGNOSTIC: CommandId = CM_APP_BASE + 52;
pub const CM_LSP_GOTO_DEF: CommandId = CM_APP_BASE + 53;
pub const CM_LSP_GOTO_SHOW: CommandId = CM_APP_BASE + 54;
pub const CM_LSP_FIND_REFS: CommandId = CM_APP_BASE + 55;
pub const CM_LSP_HOVER: CommandId = CM_APP_BASE + 56;
pub const CM_LSP_COMPLETION: CommandId = CM_APP_BASE + 57;
pub const CM_LSP_RENAME: CommandId = CM_APP_BASE + 58;
pub const CM_CODE_ACTION: CommandId = CM_APP_BASE + 59;
pub const CM_LSP_SIGNATURE_HELP: CommandId = CM_APP_BASE + 60;
pub const CM_LSP_FORMAT: CommandId = CM_APP_BASE + 61;
pub const CM_LSP_FORMAT_RESULT: CommandId = CM_APP_BASE + 62;

// Build / clipboard
pub const CM_CLIPBOARD_PASTE: CommandId = CM_APP_BASE + 70;
pub const CM_BUILD: CommandId = CM_APP_BASE + 71;
pub const CM_RUN: CommandId = CM_APP_BASE + 72;
pub const CM_TEST: CommandId = CM_APP_BASE + 73;
pub const CM_TEST_FILE: CommandId = CM_APP_BASE + 74;
pub const CM_TEST_AT_CURSOR: CommandId = CM_APP_BASE + 75;
pub const CM_NEXT_ERROR: CommandId = CM_APP_BASE + 76;
pub const CM_PREV_ERROR: CommandId = CM_APP_BASE + 77;

pub const CM_SUSPEND: CommandId = CM_APP_BASE + 84;
pub const CM_PEEK: CommandId = CM_APP_BASE + 85;

// Git operations
pub const CM_GIT_STAGE: CommandId = CM_APP_BASE + 90;
pub const CM_GIT_UNSTAGE: CommandId = CM_APP_BASE + 91;
pub const CM_GIT_UNTRACK: CommandId = CM_APP_BASE + 92;
pub const CM_GIT_COMMIT: CommandId = CM_APP_BASE + 93;
pub const CM_GIT_COMMIT_PROMPT: CommandId = CM_APP_BASE + 94;
/// Activates the command input with pre-filled text.
pub const CM_COMMAND_PREFILL: CommandId = CM_APP_BASE + 95;
pub const CM_DIFF: CommandId = CM_APP_BASE + 96;
pub const CM_BLAME: CommandId = CM_APP_BASE + 97;
pub const CM_NOBLAME: CommandId = CM_APP_BASE + 98;

// LSP document sync
/// Editor content changed — triggers didChange to LSP server.
pub const CM_CONTENT_CHANGED: CommandId = CM_APP_BASE + 100;

/// Show results in a quickfix-style list (data: Vec<ResultEntry>).
pub const CM_SHOW_RESULTS: CommandId = CM_APP_BASE + 101;
pub const CM_GOTO_LINE: CommandId = CM_APP_BASE + 102;
pub const CM_GREP_RESULTS: CommandId = CM_APP_BASE + 103;
pub const CM_TOGGLE_THEME: CommandId = CM_APP_BASE + 104;
pub const CM_SET_SYNTAX_THEME: CommandId = CM_APP_BASE + 105;
pub const CM_SET_GLYPHS: CommandId = CM_APP_BASE + 106;

// Confirmation prompt (ConfirmItem in status bar)
pub const CM_CONFIRM: CommandId = CM_APP_BASE + 110;
pub const CM_CONFIRM_RESPONSE: CommandId = CM_APP_BASE + 111;
/// Sets the confirm context (data: ConfirmContext). Handled by main handler.
pub const CM_SET_CONFIRM_CONTEXT: CommandId = CM_APP_BASE + 112;

// Context broadcast
pub const CM_CONTEXT_UPDATE: CommandId = CM_APP_BASE + 120;

// Editor script operations (from Tcl bridge)
pub const CM_EDITOR_REPLACE_SELECTION: CommandId = CM_APP_BASE + 130;
pub const CM_EDITOR_DELETE_LINE: CommandId = CM_APP_BASE + 131;
pub const CM_EDITOR_REPLACE_WORD: CommandId = CM_APP_BASE + 132;
pub const CM_EDITOR_SEARCH: CommandId = CM_APP_BASE + 133;
pub const CM_EDITOR_CLEAR_HIGHLIGHT: CommandId = CM_APP_BASE + 134;
pub const CM_EDITOR_SET: CommandId = CM_APP_BASE + 135;
pub const CM_DIFF_REVERT: CommandId = CM_APP_BASE + 136;

// Hook events (data: `HookFire`): a view or the watcher saw an event that
// `hook add` scripts may run on.
pub const CM_HOOK_EVENT: CommandId = CM_APP_BASE + 140;
// Saving a document (data: PathBuf): `:w`, M-x save, Tcl `editor save`
// ask (CM_SAVE_REQUEST); the handler runs the pre-save hooks, then writes
// it (CM_SAVE_FILE, queued after the hooks' edits) and runs file-save.
pub const CM_SAVE_REQUEST: CommandId = CM_APP_BASE + 141;
pub const CM_SAVE_FILE: CommandId = CM_APP_BASE + 197;

// Todo operations
pub const CM_TODO_NOTE_OPEN: CommandId = CM_APP_BASE + 150;
pub const CM_TODO_NOTE_SAVE: CommandId = CM_APP_BASE + 151;
/// Update Notes tab content (no focus change, no create if absent).
pub const CM_TODO_NOTE_UPDATE: CommandId = CM_APP_BASE + 152;

// Split view
pub const CM_SPLIT: CommandId = CM_APP_BASE + 160;
pub const CM_SPLIT_CLOSE: CommandId = CM_APP_BASE + 161;
pub const CM_OPEN_IN_SPLIT: CommandId = CM_APP_BASE + 162;
pub const CM_SPLIT_FOCUS: CommandId = CM_APP_BASE + 163;
pub const CM_DIFF_SPLIT: CommandId = CM_APP_BASE + 164;
pub const CM_LSP_STATUS_UPDATE: CommandId = CM_APP_BASE + 165;
pub const CM_SPLIT_LINKED: CommandId = CM_APP_BASE + 166;
pub const CM_GIT_LOG: CommandId = CM_APP_BASE + 167;
pub const CM_TODO_ACTION: CommandId = CM_APP_BASE + 168;

// Quit (app-level, checks unsaved before emitting CM_QUIT)
pub const CM_APP_QUIT: CommandId = CM_APP_BASE + 169;
pub const CM_SAVE_ALL: CommandId = CM_APP_BASE + 170;

// Todo status bar commands
pub const CM_TODO_TOGGLE_PROGRESS: CommandId = CM_APP_BASE + 180;
pub const CM_TODO_TOGGLE_PAUSE: CommandId = CM_APP_BASE + 181;
pub const CM_TODO_PRIORITY_UP: CommandId = CM_APP_BASE + 182;
pub const CM_TODO_PRIORITY_DOWN: CommandId = CM_APP_BASE + 183;
pub const CM_TODO_LOE_UP: CommandId = CM_APP_BASE + 184;
pub const CM_TODO_LOE_DOWN: CommandId = CM_APP_BASE + 185;

// Git diff base
pub const CM_GIT_SET_BASE: CommandId = CM_APP_BASE + 186;
/// Broadcast: diff base map changed (views should update). NOT in handler dispatch.
pub const CM_GIT_BASE_CHANGED: CommandId = CM_APP_BASE + 187;

// Workspace roots changed (data: Vec<PathBuf>)
pub const CM_ROOTS_CHANGED: CommandId = CM_APP_BASE + 190;
/// Filesystem changed — broadcast to refresh tree, git status, etc.
pub const CM_FS_CHANGED: CommandId = CM_APP_BASE + 191;
/// Set of open editor files changed — broadcast to update tree badges.
pub const CM_OPEN_FILES_CHANGED: CommandId = CM_APP_BASE + 192;
/// File finder (Ctrl+P) submit — data is the relative path string.
pub const CM_FILE_FINDER_OPEN: CommandId = CM_APP_BASE + 193;
pub const CM_DIFF_EXIT: CommandId = CM_APP_BASE + 194;
pub const CM_DIFF_OPEN_VIEW: CommandId = CM_APP_BASE + 195;
/// Turn scroll mode on or off in the focused terminal tab (`keys.scroll`).
pub const CM_TERMINAL_SCROLL: CommandId = CM_APP_BASE + 196;
/// Run a Tcl script (a `keymap bind -tcl` target) — data: `String`.
pub const CM_EVAL_TCL: CommandId = CM_APP_BASE + 198;
/// Open the file finder (Ctrl-P).
pub const CM_FIND_FILE: CommandId = CM_APP_BASE + 199;
/// Open the symbol finder (Ctrl-T).
pub const CM_FIND_SYMBOL: CommandId = CM_APP_BASE + 200;
/// A restored Kiro tab was used: start its terminal (data: tab title).
pub const CM_KIRO_WAKE: CommandId = CM_APP_BASE + 201;
/// Open the diagram under the cursor as text, or draw it again (M-d).
pub const CM_DIAGRAM_FLIP: CommandId = CM_APP_BASE + 202;
/// The problems of a file's diagram blocks changed (data: (path, Vec<Diagnostic>)).
pub const CM_DIAGRAM_PROBLEMS: CommandId = CM_APP_BASE + 203;
/// The scan limits changed (`scan set|add|del|reset`): the tree and the Git
/// panel scan again within them (broadcast, no data).
pub const CM_SCAN_CHANGED: CommandId = CM_APP_BASE + 204;

mod registry;
pub use registry::register_commands;
