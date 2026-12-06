# Key bindings that are data, configurable on the fly

Requested 2025-12-03. Status: phases 1–3 done (2025-12-05); 4 open.

## Why

`keymap bind` / `keymap unbind` were documented in `doc/tcl-reference.md`
and did nothing: the script queued the request and the handler dropped it.
That must not be possible. Today keys live in many places, each its own
way:

- status bar: `KeyLabelView(key, command)` slots, prefix menus
  (`ModalKey`, e.g. `M-f` file ops, `C-w` split), and groups shown only for
  one view (`FocusGatedGroup`); some keys come from `keys.*` settings, most
  are literals in `status/keys.rs`;
- the workspace: `WorkspaceKeymap` (txv), partly set by kairn, "not
  configurable" for the rest;
- every view: a `match key.code()` in its handler (about 25 kairn views,
  15 txv widgets), and the vim editor's keymap in txv-edit;
- `git.*` keys: a settings struct for the git panel.

A setting that the handler does not read is silently ignored, and a help
text cannot know what a view really does.

## Design

### One type: `KeyBindings`

In txv-core. A table from key sequences to action names:

- `bind(keys, action) -> Result<(), BindError>`: `keys` is a sequence
  (`g g`, `C-w s`), `action` must be one of the owner's actions; unknown
  keys or actions are errors, never ignored;
- `unbind(keys) -> Result<…>`, `lookup(key) -> Lookup { Action, Prefix,
  None }` (prefixes make multi-key sequences work), `entries()` for help.

### Views own actions, not keys

Each bindable view class declares its actions (name, description) and
defaults, and dispatches keys only through its `KeyBindings`:

```rust
trait KeyBound {
    fn class() -> &'static str;               // "csv", "tree", "editor.normal", …
    fn actions() -> &'static [ActionMeta];    // name + description
    fn default_bindings() -> KeyBindings;
    fn run_action(&mut self, action: &str, count: usize) -> HandleResult;
}
```

`handle(Key)` looks the key up and calls `run_action`; there is no other
path from a key to behavior. That is what makes "configured but ignored"
impossible: a binding is either rejected with an error or it is what the
view runs. Typed keys that are not bound (text input, a terminal) stay
input.

### A registry, shared, changed live

`BindingRegistry` (kairn app state) holds one `KeyBindings` per class
behind a shared handle; every view of the class reads it on each key, so
a change applies at once, without a restart. Classes:

- `global`: what the status bar handles today (F-keys, `C-q`, tabs,
  panels, `keys.scroll`, …) and the workspace keys;
- one per view: `tree`, `csv`, `struct`, `todo`, `git`, `log`, `results`,
  `problems`, `messages`, `help`, `terminal`, …;
- vim modes: `editor.normal`, `editor.visual`, `editor.insert`,
  `editor.command`, plus `md-table` (rendered tables);
- prefix menus are bindings to a sequence (`global: M-f n` → `new-file`).

Later, a view path (`tools/Shell:0`) can override its class.

### Commands (Tcl)

```
keymap bind   <class> <keys> <action>   ;# error if class/keys/action unknown
keymap unbind <class> <keys>
keymap list   <class>                   ;# current bindings
keymap actions <class>                  ;# what can be bound, with help text
keymap classes
```

Errors are Tcl errors: shown in the status bar and message ring from
M-x, and reported with file and line from `init.tcl`. The `keys.*`
settings stay as shorthands that do `keymap bind global …`.

### Help comes from the tables

`:help keys` and each view's help page list the live bindings of their
class (`entries()` + action descriptions), so a rebinding shows up in the
help at once.

### Documentation is checked

- `doc/example-init.tcl` with every example uncommented loads with no
  error and no warning (test).
- every `keymap …` example in `doc/tcl-reference.md` runs (test).
- every key named in the help pages exists in the default tables (test).

## Phases

1. txv-core `KeyBindings` (+ sequences, errors), kairn registry, Tcl
   `keymap` commands, help from tables, doc tests; class `global` (status
   bar + workspace keys) and two views (`csv`, `tree`) fully table-driven.
2. The other kairn views and txv widgets they use.
3. The vim editor (txv-edit keymap: modes, counts, operators + motions,
   `g`/`z`/`[` prefixes) and `md-table`.
4. Status bar layout as configuration (menus, submenus, items).

Each phase: behavioral tests that bind from M-x and from `init.tcl`,
press the key, and check the effect; unbind and check it is gone; bad
class/key/action give an error.

## Decisions (2025-12-04)

- Key syntax: `ctrl+x`, `C-x` and `Ctrl-x` (any case, `alt`/`M-`,
  `shift`/`S-`) are all accepted; help and `keymap list` print `C-x`.
- A binding runs a command line, resolved like M-x: kairn commands first,
  then Tcl. No `tcl:` prefix. A body in braces is a Tcl script, so
  view-specific scripts work, e.g. an electric pair in the editor:
  `keymap bind editor.insert ( { editor insert "()"; editor move left }`.
- `keymap bind -tcl <class> <keys> <name>` prefers the Tcl proc `name`
  when a kairn command has the same name.
- Shadowing is reported, never silent:
  - `proc` with the name of a kairn M-x command: warning (M-x keeps
    running the kairn command; use `-tcl` or another name);
  - `proc` with the name of a Tcl builtin (`proc set …`): warning (as in
    Tcl, the proc replaces the builtin).
- Errors in `init.tcl` never stop kairn from starting. Each error or
  warning goes to the message ring (file and line); the messages window
  opens at start. (Problems window: not needed, 2025-12-05.)

## Phase 1 (done)

- txv-core `keymap`: `parse_key`/`format_key` (all spellings), `KeySeq`,
  `KeyBindings<T>`, `KeyPending`/`Feed`, `BindError`, `ActionMeta`,
  `KeyBound`; `command_registry::find/all`.
- kairn `keymap`: `BindingRegistry` behind `SharedBindings` (one per app,
  in `UiChrome`), classes `global` (actions = registered commands, with an
  optional number), `csv`, `tree`; `ClassKeys` + `KeyDispatch` is the only
  path from a key to behavior in these views.
- Status bar: `GlobalKeysView` runs `global`; `KeyHintView` shows the
  continuations of a sequence; `BoundLabel` labels read their key from the
  table. The workspace's own keymap is `WorkspaceKeymap::unbound()`.
- Targets resolve when bound: class action, M-x command, Tcl command/proc;
  a body of several commands is a script; `-tcl` prefers Tcl.
- `keys.*` settings move the default key of their action
  (`keys.subpanel_focus` moves the `C-w` menu); bad values are errors.
- The user's `init.tcl` is evaluated in the app's interpreter, command by
  command: errors carry file:line, the rest still runs, the messages window
  opens at start. (Before, any error discarded all settings silently.)
- Help: `:help keys`, `:help csv`, `:help tree` list the live bindings.
- Tests: `keymap_{csv,global,tree,tcl,init}.rs`, `config_user_init.rs`,
  `doc_keymap_examples.rs` (tcl-reference + README), `doc_example_init.rs`
  (template with every example on loads with no error or warning).

Not in phase 1 (open):

- shadowing warnings for `proc` named like a kairn command or a builtin;
- a view path overriding its class.

## Phase 2 (done)

- Classes `struct`, `todo`, `git`, `log`, `results`, `problems`,
  `messages`, `help`, `clipboard`, `diff`, `replace`, `welcome`; each view
  has one action table (`keymap::ViewAction`: name, help, run) that gives
  its `actions()` and `run_action`, and reaches behavior only through it.
- `git.*` settings are shorthands like `keys.*` (the `GitKeys` struct is
  gone); the todo status labels read their keys from the table.
- `:help <class>` works for every class (pages from the live table);
  `HelpView` reads the live bindings when it changes page.
- A new view class: one line in `keymap/defaults.rs::VIEW_CLASSES`.

- Class `terminal`: a terminal tab's scroll-mode keys (txv
  `PtyTerminal::set_scroll_keys` with `ScrollKeys`; kairn's
  `BoundScrollKeys` reads the live table). It binds only its scroll
  actions (`ActionSource::Only`); outside scroll mode every key is the
  program's input.

## Phase 3 (done)

- txv-edit: `TableKeymap` replaces `VimKeymap`. Keys go through binding
  tables from an `EditorKeySource` (the built-in vi layout
  `DefaultEditorKeys`, or kairn's live `BoundEditorKeys`); actions are
  `action_table` (name, help, command; char-argument actions like `f x`,
  count-as-line actions like `12G`). Built in: counts and `"x`; unbound
  characters are typed in insert mode. A key bound to something the
  application runs comes back as `EditorAction::AppKey`.
- kairn classes `editor.normal`, `editor.insert`, `editor.visual`; every
  editor constructor takes the bindings and attaches the live source, so
  no editor can miss them. The electric pair works:
  `keymap bind editor.insert ( {editor insert "()"}`.
- `md-table.normal`, `md-table.insert`: the rendered-table keys; they bind
  only table actions, other keys are the editor's.
- `:help editor` lists the live editor bindings.

## Phase 4 design (agreed 2025-12-05)

The status bar model (txv `StatusBar`: priority, gravity, stretch) stays.
A new status item class shows key bindings; keys are configured only
through `keymap`, the bar only chooses what to show.

Bindings side:

- `keymap bind <class> <keys> <target> -label <text>`: the label travels
  with the binding.
- `keymap prefix <class> <keys> -id <id> -label <text> -priority <n>`:
  a prefix's label and priority. Undeclared prefixes get `~%k~…` with a
  low priority.
- Placeholders in labels: `%k` the keys still to press (`C-w o` idle,
  `o` after `C-w`), `%c` the command's short name, `%%` a percent sign;
  `~…~` highlights (`~~` a tilde).
- The dispatcher publishes its state: the active class chain (global,
  then the focused view's class; for the editor, the class of its mode)
  and the pending sequence.
- `keymap bind` warns when a key is shadowed by a `global` binding (the
  outer class dispatches first).

Status bar side:

- `statusbar show <command|prefix-id> -priority <n> -label <text> -solo`,
  `statusbar hide`, `statusbar list`. Label: the entry's, else the
  binding's, else `~%k~:%c` (`~%k~…` for a prefix).
- An item is shown only while its class is active. Two or more listed
  commands under one prefix fold into the prefix's item; `-solo` keeps a
  command on its own (full sequence).
- While a prefix is pending only its continuations show: a listed prefix
  opens (`win: o:close-other c:close-subpanel …`, solos merge into it);
  otherwise listed commands under it show with their next key.
- `statusbar paging -key C-h -every 2s | off`; by default an opened menu
  shows what fits and `+N…`.
- No `statusbar show` in the config: a default list that reproduces
  today's bar.

Steps: (1) bindings side; (2) the status bar keys item and `statusbar`
commands; (3) verbosity (abbr/compact/expanded) and shrinkable items in
txv.

## Phase 4 step 2 (done)

- `KeysView` (`src/status/keys_view.rs`) replaces `BoundLabel`,
  `KeyHintView` and the focus-gated label groups. On every event it
  composes the layout (`StatusLayout`), the key context (`KeyContext`:
  active view classes, pending sequence, menu page) and the registry
  (`keymap::compose`), then fits the result in its width: on the bar
  the lowest label priorities drop first, a menu pages with `+N…`.
- Views publish their class on focus (`ClassKeys::focused/unfocused`;
  the editor publishes the class of its mode through txv-edit's new
  `on_focus`/`on_blur` delegate hooks). The todo panel withdraws its
  class while a title or the filter is typed.
- Dispatchers publish the pending sequence; `CM_KEY_HINT` is gone.
- `statusbar show|hide|list|clear|paging` (`bridge_statusbar*.rs`).
- Defaults (`default_status.rs`): today's labels plus the `win` prefix
  (`C-w…`); prefixes `tree M-f` (`file`) and `global C-w` (`win`);
  `editor.insert C-p` is local (completion, not find-file).
- txv: an open prompt (ModalKey) asks the bar for its active width, and
  the bar honours what a stretch item asks for, so the labels shrink
  instead of squeezing the M-x line (it showed `:…p` at 80 columns).
- Moving a prefix (`keys.subpanel_focus`) moves its declaration.
- txv: `StatusSlot::min_width` works: an item shrinks to it before it is
  hidden. The keys item has bar priority 4 and minimum width 10, so it
  shrinks before prompts and most right-hand items go.
- Differences from the design: when nothing listed continues a pending
  sequence, its menu shows all continuations (so a sequence is never
  typed blind). No default paging key (C-h is Backspace on many
  terminals); instead a menu that does not fit turns its pages every 2s
  by default (`statusbar paging -key` replaces that).


## Phase 4 step 3 (done)

- Labels have three forms: long (`-label`), short (`-short`, on `keymap
  bind`, `keymap prefix` and `statusbar show`) and keys only (`~%k~`, a
  prefix `~%k~…`). `Labels` holds the long/short pair for bindings,
  prefix declarations, entries and composed items; each form falls back
  entry → binding → default, and short → long.
- `statusbar verbosity auto|expanded|compact|abbr` (default `auto`). With
  `auto` the bar shortens the lowest-priority label one form at a time
  and hides labels only when all are keys only (`keys_fit_bar.rs`); a
  fixed form only hides. Opened menus always use the long form.
- `statusbar show` also matches bindings to M-x command lines (`keymap
  bind global F9 build` then `statusbar show build`), not only actions.
- Opened menus page every 2s by default when no paging key is set.
