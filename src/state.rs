//! UI-level shared state provided through context.

use leptos::prelude::*;

use crate::ui::call_method;

/// Ticks every 30 s so relative timestamps ("4m") stay fresh.
#[derive(Clone, Copy)]
pub struct Clock(pub RwSignal<u64>);

impl Clock {
    pub fn start() -> Self {
        let tick = RwSignal::new(0u64);
        let _ = set_interval_with_handle(move || tick.update(|t| *t += 1), std::time::Duration::from_secs(30));
        Clock(tick)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ComposeMode {
    New,
    Reply(u32),
    Quote(u32),
}

pub const COMPOSE_DIALOG: &str = "compose-dialog";

/// Controls the compose dialog shared by the FAB, rail button, replies and quotes.
#[derive(Clone, Copy)]
pub struct ComposeState {
    pub mode: RwSignal<Option<ComposeMode>>,
}

impl ComposeState {
    pub fn new() -> Self {
        ComposeState { mode: RwSignal::new(None) }
    }
    pub fn open(&self, mode: ComposeMode) {
        self.mode.set(Some(mode));
        // Let the dialog content render for the new mode before animating it in.
        request_animation_frame(|| call_method(COMPOSE_DIALOG, "show"));
    }
    pub fn close(&self) {
        call_method(COMPOSE_DIALOG, "hide");
    }
}

/// Becomes true after the first (simulated) network load.
#[derive(Clone, Copy)]
pub struct Booted(pub RwSignal<bool>);
