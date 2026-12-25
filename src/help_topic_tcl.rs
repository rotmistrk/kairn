//! Help topic: Tcl scripting reference (the commands kairn adds to Tcl).
//! The full reference with every argument is doc/tcl-reference.md.

pub(crate) fn help_tcl() -> String {
    let mut s = String::from(INTRO);
    s.push_str(NAMESPACES);
    s.push_str(MORE_NAMESPACES);
    s.push_str(EXAMPLES);
    s
}

const INTRO: &str = "\
─── Tcl Scripting ──────────────────────────────
  Any M-x input that is not an M-x command is evaluated as Tcl. The
  interpreter (rusticle) has Tcl's core but not yet eval, uplevel,
  upvar, global, regexp, file, clock, exec (use system exec), ...;
  doc/tcl-reference.md lists them.
  Config files (loaded in this order, errors are reported and skipped;
  settings, commands, hooks and key bindings work in each, a later one
  overriding an earlier one):
    ~/.config/kairn/init.tcl      yours (settings: doc/example-init.tcl)
    ~/.kairn/config.tcl           yours too
    .kairn/init.tcl               the project's
    ~/.kairn/plugins/*/init.tcl, .kairn/plugins/*/init.tcl
                                  plugins, by name; reloaded on change

";

const NAMESPACES: &str = "\
─── Commands ──────────────────────────────
  editor   open save save-all close goto insert undo redo search
           clear-highlight mark jump-mark set get-selection
           replace-selection get-line delete-line replace-word
           diff-revert current-file current-line current-col
           modified? filetype

  view     focus message status theme zoom toggle-tree toggle-tools
           layout

  build    run test test-file test-at-cursor next-error prev-error
  grep     ?-i? ?-w? ?-F? <pattern>     search every workspace root

  lsp      hover definition references rename format start restart
           stop timeout args env
  lsp-server <lang> <cmd ...>, lsp-disable <lang>   (config files)

  git      stage unstage untrack commit blame noblame log diff base

";

const MORE_NAMESPACES: &str = "\
  todo     add remove complete toggle-important edit swap promote
           demote list

  split    vsplit hsplit close focus open direction linked
           (vertical = vsplit, horizontal = hsplit, only = close)

  keymap   bind unbind prefix list actions classes   (:help keymap)
  statusbar show hide list clear paging verbosity    (:help keymap)
  hook     add remove list                           (:help hooks)
  mcp-permission <tool>|*read|*write allow|confirm|deny  (:help mcp)
  scan     set add del reset show groups             (:help scan)

  system   exec env set-env root-dir roots add-root remove-root
           home-dir platform user hostname short-pwd busy
           clipboard-get clipboard-set

  Procs kairn calls when you define them: build-command, test-command,
  run-command (return a command line, \"\" for the default) and
  project-root <path>.

";

const EXAMPLES: &str = "\
─── Examples ──────────────────────────────
  hook add file-save { build run }
  keymap bind global C-b {build run}
  editor goto 42
  grep -i -w reorder

See also:
  → :help keymap      Key bindings and the status bar
  → :help hooks       Hook events reference
  → :help commands    All M-x commands
  → :help mcp         MCP tool permissions
  → :help             Back to overview
";
