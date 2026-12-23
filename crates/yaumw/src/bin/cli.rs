//! The command line of YaUMW.

use std::process::ExitCode;

fn main() -> ExitCode {
    yaumw_app::choose_language();
    yaumw_app::cli::run()
}
