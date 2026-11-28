// Marker for mcp-lint: #[cfg(test)]
#![allow(dead_code)]
//! A service runbook: headings, paragraphs, lists, code blocks, and pipe
//! tables, some of them inside places where they are not tables.

/// Unaligned capacity table: text, integers, `$` amounts, decimals.
pub const CAPACITY: &str = "\
| service | replicas | monthly cost | p99 ms | owner |
|---|---|---|---|---|
| billing-api | 12 | $1,200 | 41.5 | payments |
| search | 4 | $380 | 120.25 | discovery |
| auth | 6 | $95 | 8 | identity |
| notifications | 2 | $12 | 3.125 | growth |";

/// [`CAPACITY`] after `:fmt`.
pub const CAPACITY_ALIGNED: &str = "\
| service       | replicas | monthly cost |  p99 ms | owner     |
| ------------- | -------- | ------------ | ------- | --------- |
| billing-api   |       12 |       $1,200 |  41.5   | payments  |
| search        |        4 |         $380 | 120.25  | discovery |
| auth          |        6 |          $95 |   8     | identity  |
| notifications |        2 |          $12 |   3.125 | growth    |";

/// Explicit markers, no outer pipes, CJK and emoji.
pub const LOCALES: &str = "\
locale | greeting | status | share
:-- | :-: | --: | ---
ja-JP | こんにちは | ✅ ok | 12.5
zh-CN | 你好 | ✅ ok | 30
en-US | hello | ⚠ beta | 41.75";

/// Section `n` of the runbook. Code and quotes contain pipes that must
/// stay as they are.
fn section(n: usize) -> String {
    format!(
        "## Region {n}: rollout notes\n\
         \n\
         The region {n} rollout moves traffic in four steps. Each step waits for the\n\
         error budget to recover before the next one starts; on-call watches the\n\
         dashboards linked below and pages the owner on any regression.\n\
         \n\
         - drain the canary pool | then shift 5%\n\
         - verify the `latency | p99` panel\n\
         \n\
         > | quoted | table |\n\
         > |---|---|\n\
         > | stays | as is |\n\
         \n\
         ```text\n\
         | not | a | table |\n\
         |---|---|---|\n\
         | inside | a | fence |\n\
         ```\n\
         \n\
         \u{20}   | indented | code |\n\
         \u{20}   |---|---|\n\
         \n\
         Capacity for region {n}:\n\
         {CAPACITY}\n\
         \n\
         Traffic shares:\n\
         \n\
         {LOCALES}\n\
         \n"
    )
}

/// The whole runbook: a title and `sections` sections.
pub fn runbook(sections: usize) -> String {
    let mut doc = String::from("# Service runbook\n\nOwned by the platform team. Updated weekly.\n\n");
    for n in 1..=sections {
        doc.push_str(&section(n));
    }
    doc
}
