//! Help topic: scan limits (`scan` command), with the built-in groups
//! listed from their definitions.

use super::describe::describe_groups;

const INTRO: &str = "\
─── Scan limits ─────────────────────────────
  Where kairn runs decides how much it scans: in ~ or / it skips
  Library, caches, node_modules and the like, looks for repositories
  less deep and does not poll, and says so at startup. Applied to
  repository discovery (tree colours, Git panel, :log), the file tree,
  the file and symbol finders and grep.

─── Settings ──────────────────────────────
  -ignore LIST       not scanned or searched; listed in the tree, dim
                     and italic, folded (opens by hand)
  -hide LIST         not shown in the tree
  -repos-depth N     how deep to look for repositories (0: the root's own)
  -poll TIME|off     how often the git scans rerun on their own (tree
                     colours, Git panel; off: only when files change)
  -tree-depth N|unlimited   how deep the tree reads on its own
  -budget TIME/N     time and entries a repository search or the file
                     finder's listing may use (2s/50k); logged when hit
  -warn on|off       the startup note on what the limits change

─── Commands ──────────────────────────────
  scan set PATTERN -option value ...  set a value, or replace a list
  scan add PATTERN -ignore {LIST}     add to a list (@groups too)
  scan del PATTERN -ignore {LIST}     remove, built-in entries too
  scan reset PATTERN ?-option?        drop your changes for PATTERN
  scan show ?PATH?                    what applies to PATH, and who set it
  scan groups                         the groups below
  In a config file, or :scan ... (no argument: show the root).

  PATTERN is a root path: ~ is home, * one segment, ** any number;
  * alone is everywhere, and one not starting with / or ~ matches at
  any depth. The most specific pattern wins; ~/.kairn/config.tcl
  applies after the built-in profiles, the project's .kairn/init.tcl
  after that (and may loosen as well as tighten).

  Examples:
    scan add * -ignore @build          ;# also skip build/ dist/ out/
    scan del ~ -ignore Music
    scan set ~/work/** -repos-depth 4 -poll 5s

─── Groups ───────────────────────────────
";

const LINKS: &str = "
  → :help tcl         Tcl scripting and config files
  → :help tree        File tree keys
  → :help             Back to overview
";

pub fn help_scan() -> String {
    let mut s = String::from(INTRO);
    describe_groups(&mut |line| {
        s.push_str("  ");
        s.push_str(line);
        s.push('\n');
    });
    s.push_str(LINKS);
    s
}
