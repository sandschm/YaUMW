//! Opens the window of YaUMW.

#![windows_subsystem = "windows"]

use std::env;
use std::process::ExitCode;

use yaumw_app::{gui, login_window};

fn main() -> ExitCode {
    yaumw_app::choose_language();
    let arguments: Vec<String> = env::args().skip(1).collect();
    let result = match arguments.as_slice() {
        [command, service] if command == login_window::SUBCOMMAND => login_window::run(service),
        _ => gui::run().inspect_err(gui::show_error),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
