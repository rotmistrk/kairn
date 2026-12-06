//! Help topic: rebinding keys (`keymap`) and what the status bar shows of
//! them (`statusbar`). The full reference is doc/tcl-reference.md.

pub fn help_keymap() -> String {
    let mut s = String::from(KEYMAP);
    s.push_str(STATUSBAR);
    s
}

const KEYMAP: &str = "\
─── keymap — key bindings are data ─────────────
  keymap bind ?-tcl? <class> <keys> <target> ?-label T? ?-short T?
  keymap unbind <class> <keys>
  keymap prefix <class> <keys> ?-id ID? ?-label T? ?-short T? ?-priority N?
  keymap list <class>       {keys target ?label ?short??} ...
  keymap actions <class>    what <target> can name in the class
  keymap classes            global tree csv struct todo git ...

  A change applies at once and shows here (:help <class>) and on the
  status bar. Keys: C-x, M-x, S-Up, F5, PgDn, \"C-w s\" (a sequence);
  Tcl syntax needs braces: {;} {[} {$}.
  Target: an action of the class, else an M-x command line, else Tcl
  (-tcl: always Tcl). Global keys run first; a view key on a global key
  warns that it is never reached.

  keymap bind global F9 build -label {~%k~:Build} -short {~%k~:B}
  keymap bind editor.normal Q delete-line
  keymap unbind csv s

";

const STATUSBAR: &str = "\
─── statusbar — which keys the bar shows ───────
  statusbar show <command|prefix-id> ?-priority N? ?-label T? ?-short T? ?-solo?
  statusbar hide <name>     statusbar list     statusbar clear
  statusbar paging ?-key K? ?-every 2s? | off     (default: every 2s)
  statusbar verbosity ?auto|expanded|compact|abbr?   (default: auto)

  Labels: %k the keys, %c the command, ~…~ highlighted. Label: the
  entry's, else the binding's, else ~%k~:%c. Commands under one prefix
  fold into it (C-w…); -solo keeps one apart. While a sequence is typed
  the bar shows what can follow; a listed prefix opens as a menu.
  auto: a narrow bar shortens the lowest priorities (long → -short →
  keys only) before it hides any.

  statusbar show win -label {~%k~:Win}
  statusbar show build -priority 7
  statusbar verbosity compact

See also:
  → :help keys        All key bindings
  → :help tcl         Tcl scripting
  → :help             Back to overview
";
