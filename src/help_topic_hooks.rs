//! Help topic: hook events reference, one line per `HookEvent`.

use crate::scripting::hooks::HookEvent;

/// What an event is, and what its `-filter` is matched against.
fn describe(event: &HookEvent) -> &'static str {
    match event {
        HookEvent::PreSave => "Before a file is saved; its edits are saved (filter: path)",
        HookEvent::FileSave => "After a file is saved (filter: path)",
        HookEvent::FileOpen => "A file was opened in a tab (filter: path)",
        HookEvent::FileClose => "A file's tab was closed (filter: path)",
        HookEvent::BuildDone => "A build or test ended (filter: ok, failed, stopped)",
        HookEvent::TabSwitched => "The focused tab changed (filter: its path, else title)",
        HookEvent::Startup => "Once, when kairn is up (filter: none)",
        HookEvent::CharInserted => "A character was typed (filter: the char)",
        HookEvent::CharDeleted => "A character was deleted (filter: the char)",
        HookEvent::WordCompleted => "A word was typed, then a non-word char (filter: the word)",
        HookEvent::Idle => "No key for -filter ms (default 1000); once per pause",
        HookEvent::Paste => "Text was pasted (filter: the text)",
        HookEvent::ModeChanged => "The editor mode changed (filter: insert, normal, visual, ...)",
        HookEvent::SelectionChanged => "The selection changed (filter: visual, ...; \"\" when gone)",
        HookEvent::LspStart => "An LSP server starts (filter: language)",
    }
}

pub(crate) fn help_hooks() -> String {
    let mut s = String::from(
        "\
─── Hook Events ──────────────────────────────
  hook add <event> ?-filter <pattern>? <body>

  Events:
",
    );
    for event in HookEvent::ALL.iter() {
        s.push_str(&format!("    {:<18} {}\n", event.as_str(), describe(event)));
    }
    s.push_str(MORE);
    s
}

const MORE: &str = "
  A filter is a glob (* and ?) matched against the event's text: a path
  filter is a whole path, so use */name.rs or *.rs. A hook that fails is
  reported in the messages.

─── Filter Examples ──────────────────────────────
  hook add char-inserted -filter {(} { editor insert {)} }
  hook add word-completed -filter {TODO} {
    view message info hook {TODO detected}
  }
  hook add lsp-start -filter {rust} {
    lsp env rust CARGO_TARGET_DIR /tmp/target
  }
  hook add file-save -filter {*.rs} { build run }
  hook add build-done -filter {failed} { view status {build failed} }
  hook add idle -filter 5000 { editor save-all }

─── Management ─────────────────────────────────
  hook add <event> <body>       Register hook
  hook remove <event>           Unregister all hooks for event
  hook list ?<event>?           Show registered hooks

See also:
  → :help tcl         Tcl scripting reference
  → :help             Back to overview
";
