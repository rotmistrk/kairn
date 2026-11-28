// Marker for mcp-lint: #[cfg(test)]
use crate::csv_parse::{parse_csv, serialize, CsvData};

const NAMES: [&str; 6] = [
    "Alice Chen",
    "Bob Martinez",
    "Carol Okafor",
    "Dmitri Volkov",
    "Elena Rossi",
    "Farah Haddad",
];
const DEPARTMENTS: [&str; 4] = ["Engineering", "Marketing", "Finance", "Support"];
const COLUMNS: [&str; 7] = ["id", "name", "department", "salary", "start_date", "active", "rating"];

/// `rows` employee records joined with `delim`, one per line.
fn records(rows: usize, delim: &str) -> String {
    (0..rows)
        .map(|i| {
            [
                (i + 1).to_string(),
                NAMES[i % NAMES.len()].to_string(),
                DEPARTMENTS[i % DEPARTMENTS.len()].to_string(),
                format!("{}.{:02}", 48_000 + (i * 7_919) % 90_000, i % 100),
                format!("20{:02}-{:02}-{:02}", 10 + i % 14, 1 + i % 12, 1 + i % 28),
                (i % 3 != 0).to_string(),
                format!("{:.1}", 2.5 + (i % 25) as f64 / 10.0),
            ]
            .join(delim)
                + "\n"
        })
        .collect()
}

fn headers(data: &CsvData) -> Vec<&str> {
    data.headers.iter().flatten().map(String::as_str).collect()
}

fn round_trip(data: &CsvData) -> String {
    serialize(&data.prelude, data.headers.as_deref(), &data.rows, data.delimiter)
}

#[test]
fn comments_then_commented_header() {
    let text = format!(
        "# Quarterly headcount export\n\
         # Generated 2024-07-01 by hr-export v3.2, all departments\n\
         #{}\n{}",
        COLUMNS.join(","),
        records(300, ",")
    );
    let data = parse_csv(&text);
    assert_eq!(headers(&data), COLUMNS);
    assert_eq!(data.rows.len(), 300, "no comment line became a row");
    assert_eq!(data.rows[0][1], "Alice Chen");
    assert_eq!(round_trip(&data), text, "saving unchanged data rewrites nothing");
}

#[test]
fn commented_header_then_comments() {
    let text = format!(
        "# {}\n# Source: payroll snapshot, cut-off 2024-06-30\n# Salaries are gross, in USD\n{}",
        COLUMNS.join(","),
        records(300, ",")
    );
    let data = parse_csv(&text);
    assert_eq!(headers(&data), COLUMNS);
    assert_eq!(data.rows.len(), 300);
    assert_eq!(round_trip(&data), text);
}

#[test]
fn comment_with_commas_is_not_taken_for_the_header() {
    let text = format!(
        "# HR export, Q3, all regions\n{}\n{}",
        COLUMNS.join(","),
        records(300, ",")
    );
    let data = parse_csv(&text);
    assert_eq!(headers(&data), COLUMNS, "the plain first row is the header");
    assert_eq!(data.rows.len(), 300);
    assert_eq!(data.prelude.lines(), ["# HR export, Q3, all regions"]);
    assert_eq!(round_trip(&data), text);
}

#[test]
fn edited_header_is_written_back_into_its_comment_line() {
    let text = format!("# Headcount\n# {}\n{}", COLUMNS.join(","), records(300, ","));
    let mut data = parse_csv(&text);
    if let Some(h) = data.headers.as_mut() {
        h[3] = "salary_usd".to_string();
    }
    let saved = round_trip(&data);
    let mut lines = saved.lines();
    assert_eq!(lines.next(), Some("# Headcount"));
    assert_eq!(
        lines.next(),
        Some("# id,name,department,salary_usd,start_date,active,rating"),
        "same '# ' prefix, new name"
    );
    assert_eq!(saved.lines().count(), 302, "no extra header row added");
}

#[test]
fn tab_separated_commented_header() {
    let text = format!(
        "# exported from the payroll DB\n#{}\n{}",
        COLUMNS.join("\t"),
        records(300, "\t")
    );
    let data = parse_csv(&text);
    assert_eq!(data.delimiter, '\t');
    assert_eq!(headers(&data), COLUMNS);
    assert_eq!(round_trip(&data), text);
}

#[test]
fn files_without_comments_are_unchanged() {
    let text = format!("{}\n{}", COLUMNS.join(","), records(300, ","));
    let data = parse_csv(&text);
    assert!(data.prelude.lines().is_empty());
    assert_eq!(headers(&data), COLUMNS);
    assert_eq!(round_trip(&data), text);
}
