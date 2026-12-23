//! The `gog` and `epic` commands.

use std::path::PathBuf;

use yaumw_core::account::Service;
use yaumw_core::account::gog::GogClient;
use yaumw_core::check::{CheckEntry, SourceKind, UpdateStatus};
use yaumw_core::tr;

use super::download_command;
use crate::{accounts, wiring};

const MEBIBYTE: u64 = 1024 * 1024;

pub fn login(service: Service) -> anyhow::Result<()> {
    accounts::sign_in(service)?;
    println!(
        "{}",
        tr!(
            "Signed in to {service}. The token is in the Credential Manager of Windows.",
            "Bei {service} angemeldet. Das Token liegt in der Anmeldeinformationsverwaltung \
             von Windows."
        )
    );
    Ok(())
}

pub fn status(service: Service) -> anyhow::Result<()> {
    accounts::verify(service)?;
    println!(
        "{}",
        tr!(
            "The sign-in to {service} is valid.",
            "Die Anmeldung bei {service} ist gültig."
        )
    );
    Ok(())
}

pub fn logout(service: Service) -> anyhow::Result<()> {
    accounts::sign_out(service)?;
    println!(
        "{}",
        tr!(
            "The sign-in was removed from this PC.",
            "Die Anmeldung wurde von diesem PC entfernt."
        )
    );
    Ok(())
}

pub fn installers(product_id: u64) -> anyhow::Result<()> {
    for installer in GogClient::new()?.windows_installers(product_id)? {
        let size: u64 = installer.files.iter().map(|file| file.size).sum();
        println!(
            "{} | {} | {} | {} MB",
            installer.name,
            installer.language,
            installer.version.as_deref().unwrap_or("-"),
            size / MEBIBYTE
        );
    }
    Ok(())
}

/// Loads any game of the library, whether it is installed or not.
pub fn download(product_id: u64, language: &str, directory: Option<PathBuf>) -> anyhow::Result<()> {
    let directory = directory.map_or_else(wiring::download_directory, Ok)?;
    let entry = CheckEntry {
        name: tr!("GOG game {product_id}", "GOG-Spiel {product_id}"),
        source: SourceKind::Gog,
        package: Some(format!("{product_id}/{language}")),
        path: None,
        installed: None,
        status: UpdateStatus::Outdated {
            latest: None,
            major: false,
        },
    };
    download_command::download(&wiring::gog_fetcher(directory)?, &[&entry])
}
