//! Dispatch table: the Markdown commands (tables and diagrams), `perf` and `scan`.

use crate::handler_exec::ExecEntry;

pub static TABLE_MD: &[ExecEntry] = &[
    ExecEntry {
        names: &["md-tables"],
        description: "Show Markdown tables raw or drawn (md-tables [raw|rendered])",
        requires_arg: false,
        handler: crate::handler_md_tables::cmd_md_tables,
    },
    ExecEntry {
        names: &["md-diagrams"],
        description: "Draw diagram blocks as pictures or text (md-diagrams [raw|rendered|flip])",
        requires_arg: false,
        handler: crate::handler_md_diagrams::cmd_md_diagrams,
    },
    ExecEntry {
        names: &["md-sort"],
        description: "Sort the Markdown table at the cursor (md-sort [COLUMN] [asc|desc])",
        requires_arg: false,
        handler: crate::handler_md_sort::cmd_md_sort,
    },
    ExecEntry {
        names: &["md-fmt"],
        description: "Align Markdown tables (:fmt in a .md file)",
        requires_arg: false,
        handler: crate::handler_format_md::cmd_fmt,
    },
    ExecEntry {
        names: &["perf"],
        description: "Where kairn spends its time (perf [show | on [MS] | off | reset])",
        requires_arg: false,
        handler: crate::handler_perf::cmd_perf,
    },
    ExecEntry {
        names: &["scan"],
        description: "Scan limits of roots (scan show ?PATH? | set|add|del PATTERN -opt value | reset | groups)",
        requires_arg: false,
        handler: crate::handler_scan::cmd_scan,
    },
];
