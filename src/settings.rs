//! Global application settings.

use crate::iterm_mode::ItermMode;
use std::time::Duration;

use txv_widgets::PageKeys;

pub use crate::alt_screen_settings::AltScreenSettings;
pub use crate::autosave_settings::AutosaveSettings;
pub use crate::claude::settings::ClaudeSettings;
pub use crate::editor_settings::{CursorStyle, EditorSettings};
pub use crate::git_log_pages::LogPages;
pub use crate::kiro_settings::{KiroEvict, KiroLaunchSettings, KiroRestore};
pub use crate::mcp_search_settings::McpSearchSettings;
pub use crate::scripting::eval_limits::EvalLimits;

/// Global application settings.
#[derive(Debug, Clone)]
pub struct AppSettings {
    pub(crate) clock_interval: u16,
    pub(crate) scrollback_lines: u16,
    pub(crate) cursor_area_lines: u16,
    /// What PgUp/PgDn do in a terminal outside scroll mode (`terminal.pageup`).
    pub(crate) terminal_page_keys: PageKeys,
    /// Alternate screen per kind of terminal tab (`*.alt-screen`).
    pub(crate) alt_screen: AltScreenSettings,
    pub(crate) max_tabs: u16,
    pub(crate) theme_mode: String,
    pub(crate) theme_syntax_dark: String,
    pub(crate) theme_syntax_light: String,
    pub(crate) theme_glyphs: String,
    pub(crate) editor_defaults: EditorSettings,
    pub(crate) build_command: Option<String>,
    pub(crate) run_command: Option<String>,
    pub(crate) test_command: Option<String>,
    pub(crate) lsp_timeout: u64,
    /// `keys.*` settings as given: (setting, keys); applied to the bindings.
    pub(crate) key_settings: Vec<(String, String)>,
    pub(crate) terminal_idle_timeout: u64,
    pub(crate) terminal_auto_close: bool,
    /// Report to iTerm2 (`terminal.iterm2`).
    pub(crate) iterm2: ItermMode,
    /// Close a tab when its file is deleted on disk (unsaved changes are kept).
    pub(crate) close_tab_on_delete: bool,
    pub(crate) layout_wide_threshold: u16,
    pub(crate) layout_tall_threshold: u16,
    pub(crate) tree_icons: bool,
    pub(crate) tree_connectors: bool,
    pub(crate) clipboard_max: usize,
    pub(crate) kiro: KiroLaunchSettings,
    pub(crate) claude: ClaudeSettings,
    /// Undo history per table/tree view, in MiB (`undo.memory-mb`).
    pub(crate) undo_memory_mb: usize,
    /// Larger JSON/CSV files open as text, in MiB (`structured.max-file-mb`).
    pub(crate) structured_max_mb: u64,
    pub(crate) log_pages: LogPages,
    pub(crate) mcp_search: McpSearchSettings,
    /// Limits of scripts agents run (`mcp.eval-commands`, `mcp.eval-ms`).
    pub(crate) mcp_eval: EvalLimits,
    /// Autosave of CSV tables in tabular mode (`csv.autosave`).
    pub(crate) csv_autosave: AutosaveSettings,
    /// Autosave of JSON trees (`json.autosave`).
    pub(crate) json_autosave: AutosaveSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            clock_interval: 60,
            scrollback_lines: 2000,
            cursor_area_lines: 3,
            terminal_page_keys: PageKeys::App,
            alt_screen: AltScreenSettings::default(),
            max_tabs: 10,
            theme_mode: "auto".to_string(),
            theme_syntax_dark: "base16-eighties.dark".to_string(),
            theme_syntax_light: "base16-ocean.light".to_string(),
            theme_glyphs: "nerd".to_string(),
            editor_defaults: EditorSettings::default(),
            build_command: None,
            run_command: None,
            test_command: None,
            lsp_timeout: 10,
            key_settings: Vec::new(),
            terminal_idle_timeout: 3,
            terminal_auto_close: false,
            iterm2: ItermMode::default(),
            close_tab_on_delete: true,
            layout_wide_threshold: 300,
            layout_tall_threshold: 200,
            tree_icons: false,
            tree_connectors: true,
            clipboard_max: 50,
            kiro: KiroLaunchSettings::default(),
            claude: ClaudeSettings::default(),
            undo_memory_mb: 128,
            structured_max_mb: 10,
            log_pages: LogPages::new(200, 400),
            mcp_search: McpSearchSettings::new(Duration::from_millis(3000), 500, 8),
            mcp_eval: EvalLimits::default(),
            csv_autosave: AutosaveSettings::new(false, Duration::from_secs(5)),
            json_autosave: AutosaveSettings::new(false, Duration::from_secs(5)),
        }
    }
}

impl AppSettings {
    pub fn theme_mode(&self) -> &str {
        &self.theme_mode
    }
    pub fn theme_glyphs(&self) -> &str {
        &self.theme_glyphs
    }
    pub fn layout_wide_threshold(&self) -> u16 {
        self.layout_wide_threshold
    }
    pub fn tree_icons(&self) -> bool {
        self.tree_icons
    }
    pub fn clipboard_max(&self) -> usize {
        self.clipboard_max
    }
    pub fn editor_defaults(&self) -> &EditorSettings {
        &self.editor_defaults
    }
    pub fn editor_defaults_mut(&mut self) -> &mut EditorSettings {
        &mut self.editor_defaults
    }
    pub fn clock_interval(&self) -> u16 {
        self.clock_interval
    }
    /// The `keys.*` settings found in the config: (setting, keys).
    pub fn key_settings(&self) -> &[(String, String)] {
        &self.key_settings
    }
    pub fn set_max_tabs(&mut self, v: u16) {
        self.max_tabs = v;
    }
    pub fn max_tabs(&self) -> u16 {
        self.max_tabs
    }
    pub fn syntax_theme_for_mode(&self, is_light: bool) -> &str {
        if is_light {
            &self.theme_syntax_light
        } else {
            &self.theme_syntax_dark
        }
    }
    pub fn kiro(&self) -> &KiroLaunchSettings {
        &self.kiro
    }
    pub fn claude(&self) -> &ClaudeSettings {
        &self.claude
    }
    pub fn claude_mut(&mut self) -> &mut ClaudeSettings {
        &mut self.claude
    }
    pub fn kiro_mut(&mut self) -> &mut KiroLaunchSettings {
        &mut self.kiro
    }
    /// Undo history budget of one table/tree view, in bytes.
    pub fn undo_memory_bytes(&self) -> usize {
        self.undo_memory_mb.saturating_mul(1024 * 1024)
    }
    pub fn set_undo_memory_mb(&mut self, mb: usize) {
        self.undo_memory_mb = mb;
    }
    /// Files larger than this (bytes) open as text, not as a table/tree.
    pub fn structured_max_bytes(&self) -> u64 {
        self.structured_max_mb.saturating_mul(1024 * 1024)
    }
    pub fn csv_autosave(&self) -> AutosaveSettings {
        self.csv_autosave
    }
    pub fn json_autosave(&self) -> AutosaveSettings {
        self.json_autosave
    }
    pub fn set_csv_autosave(&mut self, v: AutosaveSettings) {
        self.csv_autosave = v;
    }
    pub fn set_json_autosave(&mut self, v: AutosaveSettings) {
        self.json_autosave = v;
    }
    pub fn log_pages(&self) -> LogPages {
        self.log_pages
    }
    pub fn terminal_auto_close(&self) -> bool {
        self.terminal_auto_close
    }
    pub fn set_terminal_auto_close(&mut self, on: bool) {
        self.terminal_auto_close = on;
    }
    pub fn iterm2(&self) -> ItermMode {
        self.iterm2
    }
    pub fn close_tab_on_delete(&self) -> bool {
        self.close_tab_on_delete
    }
    pub fn terminal_idle_timeout(&self) -> u64 {
        self.terminal_idle_timeout
    }
    pub fn run_command(&self) -> &Option<String> {
        &self.run_command
    }
    pub fn tree_connectors(&self) -> bool {
        self.tree_connectors
    }
    pub fn theme_syntax_light(&self) -> &str {
        &self.theme_syntax_light
    }
    pub fn set_theme_syntax_light(&mut self, v: String) {
        self.theme_syntax_light = v;
    }
    pub fn theme_syntax_dark(&self) -> &str {
        &self.theme_syntax_dark
    }
    pub fn set_theme_syntax_dark(&mut self, v: String) {
        self.theme_syntax_dark = v;
    }
    pub fn set_tree_icons(&mut self, v: bool) {
        self.tree_icons = v;
    }
    pub fn set_tree_connectors(&mut self, v: bool) {
        self.tree_connectors = v;
    }
    pub fn layout_tall_threshold(&self) -> u16 {
        self.layout_tall_threshold
    }
    pub fn set_theme_glyphs(&mut self, v: String) {
        self.theme_glyphs = v;
    }
    pub fn cursor_area_lines(&self) -> u16 {
        self.cursor_area_lines
    }
    pub fn scrollback_lines(&self) -> u16 {
        self.scrollback_lines
    }
    pub fn alt_screen(&self) -> AltScreenSettings {
        self.alt_screen
    }
    pub fn set_alt_screen(&mut self, v: AltScreenSettings) {
        self.alt_screen = v;
    }
    pub fn terminal_page_keys(&self) -> PageKeys {
        self.terminal_page_keys
    }
    pub fn set_terminal_page_keys(&mut self, v: PageKeys) {
        self.terminal_page_keys = v;
    }
}

#[path = "settings_mcp.rs"]
mod mcp;
