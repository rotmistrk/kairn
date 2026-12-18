//! Swim lanes: Mermaid `sequenceDiagram` (a documented subset).
//!
//! Participants are lanes, messages and notes are rows, top to bottom.

pub mod columns;
pub mod message;
pub mod model;
pub mod note;
pub mod parse;
pub mod parse_decl;
pub mod parse_message;
pub mod parse_note;
pub mod participant;
pub mod render;
pub mod render_message;
pub mod render_note;
