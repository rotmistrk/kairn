// Marker for mcp-lint: #[cfg(test)]
//! Rollout documents with wide tables: long text in every column, a URL
//! too long for any column, `<br>` line breaks, an escaped pipe, CJK text.
#![allow(dead_code)]

const OWNERS: [&str; 5] = ["sre", "payments", "identity", "growth", "discovery"];

/// A rollout plan: headings, paragraphs, and one table whose cells are
/// long in the first, middle and last columns.
pub fn rollout_doc() -> String {
    let mut doc = String::from(
        "# Rollout plan: region 7\n\
         \n\
         Owned by the platform team. The steps below move traffic in four stages;\n\
         each stage waits for the error budget to recover before the next one.\n\
         \n",
    );
    doc.push_str(ROLLOUT_TABLE);
    doc.push_str(
        "\n\
         \n\
         Questions go to the on-call channel. This plan is reviewed after every region.\n",
    );
    doc
}

/// The URL in the rollback column: longer than any narrow column.
pub const ROLLBACK_URL: &str = "https://example.com/runbooks/rollback-for-region-seven";

/// Header + delimiter (right-aligned numbers) + 5 steps.
pub const ROLLOUT_TABLE: &str = "\
| step | owner | what happens | rollback |
|--:|---|---|---|
| 1 | sre | Drain the canary pool, then shift 5% of traffic | Re-add the pool and page the owner |
| 2 | payments | Compare p99 latency and error rate for thirty minutes<br>Stop if either regresses | See https://example.com/runbooks/rollback-for-region-seven |
| 3 | 山田太郎 | 東京リージョンへの切り替え後、ダッシュボードを確認する | Use the \\| operator only inside a code block |
| 4 | growth | Move to 25%, then 50%, pausing until the dashboards stay green | Shift traffic back to the old pool in 5% steps |
| 5 | identity | Shift the remaining traffic and retire the old pool | Not possible after the old pool is retired |";

/// A document with one table of `rows` tickets. Every summary holds a unique
/// token (`ticket-0042`) and is long enough to wrap.
pub fn tickets_doc(rows: usize) -> String {
    let mut doc = String::from("# Open tickets\n\nTickets from the last incident review, oldest first.\n\n");
    doc.push_str("| id | owner | summary |\n|--:|---|---|\n");
    for i in 0..rows {
        doc.push_str(&format!(
            "| {i} | {} | ticket-{i:04}: rollback of the canary pool in region {} failed its health check and was retried twice before the owner was paged |\n",
            OWNERS[i % OWNERS.len()],
            i % 9
        ));
    }
    doc.push_str("\nEnd of the list.\n");
    doc
}
