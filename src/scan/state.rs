//! The scan config shared between the Tcl `scan` command and the app.

use std::sync::{Arc, Mutex};

use super::config::ScanConfig;
use super::layer::Layer;

/// Shared handle to [`ScanState`].
pub type ScanHandle = Arc<Mutex<ScanState>>;

/// Rules plus the layer that `scan set|add|del|reset` currently edits:
/// the user layer while `~/.kairn/config.tcl` and at run time, the
/// project layer while the project's `.kairn/init.tcl` loads.
#[derive(Debug, Clone)]
pub struct ScanState {
    config: ScanConfig,
    layer: Layer,
}

impl ScanState {
    pub fn new(home: &str) -> ScanState {
        ScanState {
            config: ScanConfig::new(home),
            layer: Layer::User,
        }
    }

    /// A new shared handle.
    pub fn shared(home: &str) -> ScanHandle {
        Arc::new(Mutex::new(ScanState::new(home)))
    }

    pub fn config(&self) -> &ScanConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut ScanConfig {
        &mut self.config
    }

    pub fn layer(&self) -> Layer {
        self.layer
    }

    pub fn set_layer(&mut self, layer: Layer) {
        self.layer = layer;
    }
}
