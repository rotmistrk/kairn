//! Payload of CM_HOOK_EVENT: an event `hook add` scripts may run on.

use crate::scripting::hooks::HookEvent;

/// The event and the text a hook's `-filter` glob is matched against (the
/// typed character, the file path, the mode, ...; "" when it has none).
#[derive(Clone, Debug)]
pub struct HookFire {
    event: HookEvent,
    text: String,
}

impl HookFire {
    pub fn new(event: HookEvent, text: impl Into<String>) -> Self {
        Self {
            event,
            text: text.into(),
        }
    }

    pub fn event(&self) -> &HookEvent {
        &self.event
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}
