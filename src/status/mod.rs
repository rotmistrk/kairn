//! Status bar configuration module.

mod build;
mod global_keys;
mod keys;
mod keys_fit;
mod keys_fit_bar;
#[cfg(test)]
mod keys_fit_tests;
mod keys_view;
mod markup;

pub use build::build_status_bar;
