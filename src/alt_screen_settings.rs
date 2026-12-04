//! AltScreenSettings — which kinds of terminal tab let programs use the
//! alternate screen (`terminal.alt-screen`, `kiro.alt-screen`,
//! `run.alt-screen`).

/// Alternate screen on/off per kind of terminal tab. All on by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AltScreenSettings {
    shell: bool,
    kiro: bool,
    run: bool,
}

impl Default for AltScreenSettings {
    fn default() -> Self {
        Self {
            shell: true,
            kiro: true,
            run: true,
        }
    }
}

impl AltScreenSettings {
    pub fn new(shell: bool, kiro: bool, run: bool) -> Self {
        Self { shell, kiro, run }
    }

    /// Shell tabs.
    pub fn shell(&self) -> bool {
        self.shell
    }

    /// Kiro tabs.
    pub fn kiro(&self) -> bool {
        self.kiro
    }

    /// Tabs that run a command (M-x run).
    pub fn run(&self) -> bool {
        self.run
    }
}
