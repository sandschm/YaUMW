//! Signs in to GOG and Epic Games.

use std::env;
use std::process::{Command, Stdio};

use anyhow::{Context, bail};
use yaumw_core::account::Service;
use yaumw_core::secrets::Secret;
use yaumw_core::tr;

use crate::{login_window, wiring};

/// Opens the sign-in window and stores the result.
pub fn sign_in(service: Service) -> anyhow::Result<()> {
    let code = request_code(service)?;
    wiring::session(service)?.login(&code)?;
    Ok(())
}

/// Fails if the stored sign-in is no longer valid.
pub fn verify(service: Service) -> anyhow::Result<()> {
    wiring::session(service)?.access_token()?;
    Ok(())
}

pub fn sign_out(service: Service) -> anyhow::Result<()> {
    Ok(wiring::session(service)?.logout()?)
}

/// The window runs in its own process because there can only be one event loop
/// per process, and the main window needs that one for itself.
fn request_code(service: Service) -> anyhow::Result<Secret> {
    let output = Command::new(env::current_exe()?)
        .args([login_window::SUBCOMMAND, service.name()])
        .stderr(Stdio::inherit())
        .output()
        .with_context(|| {
            tr!(
                "The sign-in window could not be opened",
                "Das Anmeldefenster ließ sich nicht öffnen"
            )
        })?;
    let code = String::from_utf8(output.stdout)?;
    let code = code.trim();
    if !output.status.success() || code.is_empty() {
        bail!(tr!(
            "The sign-in was cancelled",
            "Die Anmeldung wurde abgebrochen"
        ));
    }
    Ok(Secret::new(code))
}
