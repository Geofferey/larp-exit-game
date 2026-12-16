//! Exit Game: a standalone native mod for LARP-based runners.
//!
//! The runner loads every `.dll` in `mods` before the title starts (the
//! convention shared by VODKA, LarpCity and other forks). This DLL
//! registers for loader notifications, finds the mapped title image by
//! checking the code it hooks, shows the pause menu's Exit Game item, and
//! makes it end the title instead of reloading the last save.
//!
//! Nothing is written to the title's files: only the mapped image changes.

#![cfg(windows)]
// In the test build the load-time entry point is not linked, so the mod code
// it reaches has no caller.
#![cfg_attr(test, allow(dead_code))]

mod end;
mod exit_game;
mod image;
mod notify;
mod patch;

/// Runs when the runner loads this DLL, before the title is mapped.
#[cfg(not(test))]
#[used]
#[unsafe(link_section = ".CRT$XCU")]
static INIT: unsafe extern "C" fn() = notify::init;
