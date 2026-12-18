//! Mermaid flowcharts (`flowchart TD` / `graph TD`), a documented subset:
//! node shapes, arrows with labels and styles, chains and `&` groups.

pub mod cursor;
pub mod link;
pub mod node_ref;
pub mod parse;
pub mod parse_link;
pub mod parse_node;
pub mod statement;
