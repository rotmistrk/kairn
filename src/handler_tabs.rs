//! Tab-opening handlers: help, messages, shell.

use txv_core::prelude::*;
use txv_core::program::CommandContext;

use crate::app_state::AppState;
use crate::handler::downcast_desktop;
use crate::handler_evict::try_insert_tab;
use crate::slots::{focus_tab, next_tab_label, tab_key, SlotId};
use crate::term_settings::TermSettings;
use crate::views::help::HelpView;
use crate::views::messages::MessagesView;
use crate::views::terminal::new_shell_terminal_with_config;
use txv_widgets::TabLabel;

pub fn handle_show_help(ctx: &mut CommandContext, state: &mut AppState) {
    let sink = ctx.sink().clone();
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        if !focus_tab(desktop, SlotId::Center, &TabLabel::new("Help")) {
            let help = HelpView::new("", state.bindings().clone());
            try_insert_tab(desktop, state, &sink, SlotId::Center, "Help".into(), Box::new(help));
        }
    }
}

pub fn handle_show_messages(ctx: &mut CommandContext, state: &mut AppState) {
    let sink = ctx.sink().clone();
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        if focus_tab(desktop, SlotId::Tools, &TabLabel::new("Messages")) {
            desktop.focus_panel(SlotId::Tools as usize);
        } else {
            let messages = MessagesView::new(state.messages.clone(), state.bindings().clone());
            try_insert_tab(
                desktop,
                state,
                &sink,
                SlotId::Tools,
                "Messages".into(),
                Box::new(messages),
            );
            desktop.focus_panel(SlotId::Tools as usize);
        }
    }
}

pub fn handle_new_shell(ctx: &mut CommandContext, state: &mut AppState) {
    let sink = ctx.sink().clone();
    let term = new_shell_terminal_with_config(&TermSettings::shell(state.settings(), state.bindings()));
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        let name = next_tab_label(desktop, SlotId::Tools, "Shell");
        let shown = tab_key(&name);
        try_insert_tab(desktop, state, &sink, SlotId::Tools, name, term);
        sink.push_command(
            txv_widgets::CM_STATUS_MESSAGE,
            Some(Box::new(Message::info("shell", format!("Started: {shown}")))),
        );
    }
}
