//! Node-and-arrow diagrams (dependencies, flowcharts): a graph model, its
//! layering into rows, ordering within rows, placement and drawing.

pub mod edge;
mod gap_group;
pub mod gap_input;
mod gap_upper;
pub mod layered;
pub mod layering;
pub mod layers;
pub mod model;
pub mod node;
pub mod order;
pub mod place;
pub mod placed;
pub mod render;
pub mod render_gap;
pub mod segment;
pub mod slot;
