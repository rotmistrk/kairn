//! Help topic: hook events reference, one line per `HookEvent`.

use crate::scripting::hooks::HookEvent;

/// What an event is, and what its `-filter` is matched against.
fn describe(event: &HookEvent) -> &'static str {
    match event {
        HookEvent::PreSave => "Before a file is saved (filter: none)",
        HookEvent::FileSave => "After a file is saved (filter: none)",
        HookEvent::CharInserted => "After a character is typed (filter: the char)",
        HookEvent::WordCompleted => "After a word is typed (filter: the word)",
        HookEvent::LspStart => "When an LSP server starts (filter: language)",
        HookEvent::FileOpen
        | HookEvent::FileClose
        | HookEvent::BuildDone
        | HookEvent::TabSwitched
        | HookEvent::Startup
        | HookEvent::CharDeleted
        | HookEvent::Idle
        | HookEvent::Paste
        | HookEvent::ModeChanged
        | HookEvent::SelectionChanged => "Accepted, but not fired yet",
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
  A filter is a glob (* and ?) matched against the event's text. Events
  with no filter text (pre-save, file-save) match only the filter *.

─── Filter Examples ──────────────────────────────
  hook add char-inserted -filter {(} { editor insert {)} }
  hook add word-completed -filter {TODO} {
    view message info hook {TODO detected}
  }
  hook add lsp-start -filter {rust} {
    lsp env rust CARGO_TARGET_DIR /tmp/target
  }
  hook add file-save { build run }

─── Management ─────────────────────────────────
  hook add <event> <body>       Register hook
  hook remove <event>           Unregister all hooks for event
  hook list ?<event>?           Show registered hooks

See also:
  → :help tcl         Tcl scripting reference
  → :help             Back to overview
";
