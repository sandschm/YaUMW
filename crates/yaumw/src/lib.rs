//! The window and the command line of YaUMW.

pub mod accounts;
pub mod cli;
pub mod gui;
pub mod login_window;
mod processing;
mod selection;
mod wiring;

use yaumw_core::i18n;

/// Applies the language of the user to all texts.
pub fn choose_language() {
    // Broken settings must not keep the program from starting. Commands that
    // need them report the error themselves.
    let settings = wiring::settings().unwrap_or_default();
    i18n::set_current(settings.language.unwrap_or_else(wiring::system_language));
}
