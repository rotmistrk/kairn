# Scan limits: large directories, `~`, build junk (R6)

Problem: in a kairn started in `$HOME`, the file tree and the git scans cost
180% CPU (5% in an empty directory). A directory like `~` or `/` cannot be
bounded by a git repository, and build output (`node_modules`, `target`, …)
makes any directory large. kairn needs limits that depend on where it runs,
good defaults, and a way for the user to change them.

## Settings

| Setting | Meaning | Built-in default |
|---|---|---|
| `ignore` | Names or globs that are not scanned or searched: no descent for repo discovery, git colours, file finder, grep. They stay listed in the tree, folded and marked, and can be opened by hand. | the groups below |
| `hide` | Names or globs not shown in the tree at all. | `.DS_Store`, `Thumbs.db`, `*.swp` |
| `repos-depth` | How far below the root to look for repositories (0: only the root's own). | 3 |
| `poll` | Periodic refresh interval, or `off`. | 10s |
| `tree-depth` | How deep the tree reads on its own. | unlimited |
| `budget` | Time and entries one scan may use before it stops and says so. | 2s / 50k |
| `warn` | Say in the status bar and message ring when a limit applied. | on |

`ignore` and `hide` are lists; the others are single values.

## Layers and commands

Effective settings of a root: built-in profile, then the user config, then
the project's `.kairn/init.tcl`; the matching pattern with the longest
literal prefix wins per setting, unset ones fall through to the next match
and layer. Lists are `(built-in ∪ added) − deleted`, so a built-in entry can
be removed.

```tcl
scan set PATTERN -repos-depth 2 -poll off      ;# a single value, or replace a list
scan add PATTERN -ignore {Library .cache}      ;# add to a list
scan del PATTERN -ignore {node_modules}        ;# remove from a list (built-in entries too)
scan reset PATTERN ?-option?                   ;# drop the user's/project's changes
scan show ?PATH?                               ;# effective settings, and which layer set each
scan groups                                    ;# the built-in groups
```

`PATTERN` is matched against the canonical root path: `~` is the home
directory, `*` one path segment, `**` any number. Patterns of `*` alone
(`scan add * -ignore @python`) apply everywhere.

## Built-in groups (`ignore @name`)

| Group | Entries |
|---|---|
| `@vcs` | `.git` `.hg` `.svn` |
| `@rust` | `target` |
| `@js` | `node_modules` `bower_components` `.next` `.nuxt` `.svelte-kit` `.turbo` `.parcel-cache` `.yarn/cache` |
| `@python` | `__pycache__` `.venv` `venv` `.tox` `.mypy_cache` `.pytest_cache` `.ruff_cache` `*.egg-info` `.eggs` |
| `@jvm` | `.gradle` |
| `@cpp` | `CMakeFiles` `cmake-build-*` |
| `@infra` | `.terraform` `.serverless` `.direnv` |
| `@build` | `build` `dist` `out` (ambiguous: a hand-written `build/` is rare, but `scan del * -ignore @build` is one line) |
| `@cache` | `.cache` `.npm` `.cargo/registry` `.rustup` `.m2` `.gradle/caches` |
| `@os` | `Library` `Applications` `Movies` `Music` `Pictures` `Public` `.Trash` (home only) |

Not in any group, because they are often committed: `vendor`, `third_party`.
Entries already covered by a `.gitignore` are skipped anyway; the groups
matter where there is none (`~`, non-git directories) and for speed.

## Built-in profiles

- Home (`$HOME`; `~` on macOS): `@os @cache @js @python @rust @vcs`,
  `repos-depth 2`, `poll off`.
- Root and system roots (`/`, `/home`, `/Users`): `@vcs`, plus `proc sys dev
  Volumes System`; `repos-depth 0`, `poll off`, `tree-depth 1`.
- Everything else: `@vcs @rust @js @python @jvm @cpp @infra @cache`, the
  general defaults above.

## Warning

Once per session and root, the message ring and status bar say what was
limited: "~: Library, Applications ignored; repos searched 2 levels deep;
polling off. `:scan show`". A scan that hits its budget says so where its
result is shown (the tree title, the Git panel).

## Also

`state.dir = project|user`: keep `.kairn.state` and friends under
`$XDG_STATE_HOME/kairn/<hash of root>/` instead of the project (like
`.viminfo`), so kairn-mgr can find every project's state in one place.

## Decisions

- `ignore` keeps entries listed in the tree, folded and marked with a style
  like a git-ignored file's but not the same; `hide` removes entries.
- A project's `.kairn/init.tcl` is applied after the user config and may
  set and remove (loosen as well as tighten).
- Git colours for repos under `~` stay on, at `repos-depth 2`.

## Status

- Done: rules, groups, profiles and layers (`src/scan/`); the `scan`
  command in Tcl and as `:scan` (`scripting/bridge_scan.rs`,
  `handler_scan.rs`); `:help scan`. Rules from `~/.kairn/config.tcl` and
  at run time go to the user layer, those from `.kairn/init.tcl` to the
  project layer.
- Done: repository discovery (`git_repo.rs`: tree colours, Git panel,
  `:log`, commit, baselines) takes `repos-depth` and `ignore`, through a
  cloneable `ScanLimits` handle (no global, so tests stay independent).
- Done: the file tree (txv `EntryPolicy`, `views/tree_scan_policy.rs`):
  `ignore` entries listed dim and italic, never loaded by filtering;
  `hide` entries left out; `tree-depth` bounds filtering. A `:scan`
  change broadcasts `CM_SCAN_CHANGED` and both views scan again.
- Done: `poll` sets how often the tree's colour scan and the Git panel
  rescan on their own (off: only on file changes); re-reading the listed
  directories stays every few seconds, it is cheap. Uses the primary
  root's setting.
- Done: grep, the file finder and the symbol finder skip `ignore`
  entries (`scan/walk.rs`, shared with repository discovery).
- Done: the startup note (`scan/warning.rs`): what the root's limits
  change against the general (`*`) settings, once, in the status bar
  and the message ring; `warn off` silences it. Only the starting root
  (not roots added later).
- Done: the budget (`scan/budget.rs`) stops repository discovery and the
  file finder's listing, logged at WARN. Not yet: saying so in the tree
  title or the Git panel, and a budget for grep (which the user starts
  and can cancel).
- Next: `state.dir`.

## Measured (quiet machine, `~` with 67 repositories)

`:perf` over 14 s: a Git panel scan 145 ms at most, the tree's colour scan
145 ms, every UI-thread handler negligible (384 commands: 73 ms in all; the
largest single tick 10 ms). The runaway of 14 cores seen earlier needed
load: scans that take far longer than the refresh interval pile up when each
request starts its own. That is fixed (one scan at a time; see
`views/tree_colors.rs`); the limits above bound what a scan costs.
