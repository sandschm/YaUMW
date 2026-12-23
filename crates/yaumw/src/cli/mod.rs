//! The command line.

mod account_commands;
mod check_command;
mod console;
mod download_command;
mod install_command;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use yaumw_core::account::Service;
use yaumw_core::tr;

use crate::login_window;
use crate::selection::Selection;

#[derive(Parser)]
#[command(name = "yaumw-cli", version, about = tr!("Keeps the software on your PC up to date", "Hält Programme auf dem PC aktuell"))]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = tr!("Shows available updates without changing anything", "Zeigt, wofür es Updates gibt, ohne etwas zu verändern"))]
    Check {
        #[arg(long, help = tr!("Also show software that is up to date", "Auch aktuelle Programme anzeigen"))]
        all: bool,
        #[arg(long, help = tr!("Print the complete result as JSON", "Vollständiges Ergebnis als JSON ausgeben"))]
        json: bool,
    },
    #[command(about = tr!("Downloads and verifies updates without installing them", "Lädt Updates in den Download-Ordner und prüft sie, ohne zu installieren"))]
    Download {
        #[arg(required_unless_present = "all", conflicts_with = "all", help = tr!("Names of the software, e.g. VLC or VideoLAN.VLC", "Namen der Programme, z. B. VLC oder VideoLAN.VLC"))]
        names: Vec<String>,
        #[arg(long, help = tr!("All available updates except new major versions", "Alle verfügbaren Updates außer neuen Hauptversionen"))]
        all: bool,
        #[arg(long, requires = "all", help = tr!("Together with --all also download new major versions", "Zusammen mit --all auch neue Hauptversionen laden"))]
        major: bool,
        #[arg(long, help = tr!("Another target folder, just this once", "Einmalig ein anderer Zielordner"))]
        directory: Option<PathBuf>,
    },
    #[command(about = tr!("Installs updates after you confirm", "Installiert Updates nach deiner Bestätigung"))]
    Install {
        #[arg(required_unless_present = "all", conflicts_with = "all", help = tr!("Names or folders of the software", "Namen oder Ordner der Programme"))]
        names: Vec<String>,
        #[arg(long, help = tr!("All available updates except new major versions", "Alle verfügbaren Updates außer neuen Hauptversionen"))]
        all: bool,
        #[arg(long, requires = "all", help = tr!("Together with --all also install new major versions", "Zusammen mit --all auch neue Hauptversionen installieren"))]
        major: bool,
        #[arg(long, help = tr!("Install without asking; running programs are skipped", "Ohne Rückfrage installieren; laufende Programme werden übersprungen"))]
        yes: bool,
    },
    #[command(about = tr!("Lists what YaUMW has updated", "Zeigt, was YaUMW aktualisiert hat"))]
    History,
    #[command(about = tr!("Installs the version from before the last update again", "Installiert die Version vor dem letzten Update wieder"))]
    Restore {
        name: String,
        #[arg(long, help = tr!("Restore without asking", "Ohne Rückfrage zurückholen"))]
        yes: bool,
    },
    #[command(about = tr!("Shows or changes the download folder", "Zeigt oder ändert den Download-Ordner"))]
    Folder { directory: Option<PathBuf> },
    #[command(subcommand, about = tr!("GOG account and offline installers", "GOG-Konto und Offline-Installer"))]
    Gog(GogCommand),
    #[command(subcommand, about = tr!("Epic Games account", "Epic-Games-Konto"))]
    Epic(AccountCommand),
    /// Opens the sign-in window and prints the one-time code (internal)
    #[command(name = login_window::SUBCOMMAND, hide = true)]
    SignInWindow { service: String },
}

#[derive(Subcommand)]
enum AccountCommand {
    #[command(about = tr!("Signs you in on the web page of the provider", "Meldet dich auf der Webseite des Anbieters an"))]
    Login,
    #[command(about = tr!("Checks whether the stored sign-in is still valid", "Prüft, ob die gespeicherte Anmeldung noch gilt"))]
    Status,
    #[command(about = tr!("Removes the stored sign-in from this PC", "Entfernt die gespeicherte Anmeldung von diesem PC"))]
    Logout,
}

#[derive(Subcommand)]
enum GogCommand {
    #[command(flatten)]
    Account(AccountCommand),
    #[command(about = tr!("Lists the Windows installers of a game", "Zeigt die Windows-Installer eines Spiels"))]
    Installers { product_id: u64 },
    #[command(about = tr!("Downloads the Windows installer of a game", "Lädt den Windows-Installer eines Spiels"))]
    Download {
        product_id: u64,
        #[arg(long, default_value = "en", help = tr!("Language of the installer", "Sprache des Installers"))]
        language: String,
        #[arg(long, help = tr!("Another target folder, just this once", "Einmalig ein anderer Zielordner"))]
        directory: Option<PathBuf>,
    },
}

/// Runs the command that the user has typed.
pub fn run() -> ExitCode {
    match execute(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", tr!("Error: {error}", "Fehler: {error}"));
            ExitCode::FAILURE
        }
    }
}

fn execute(command: Command) -> anyhow::Result<()> {
    match command {
        Command::Check { all, json } => check_command::run(all, json),
        Command::Download {
            names,
            all,
            major,
            directory,
        } => {
            let selection = Selection { names, all, major };
            download_command::run(&selection, directory)
        }
        Command::Install {
            names,
            all,
            major,
            yes,
        } => install_command::install(&Selection { names, all, major }, yes),
        Command::History => install_command::history(),
        Command::Restore { name, yes } => install_command::restore(&name, yes),
        Command::Folder { directory } => download_command::folder(directory),
        Command::SignInWindow { service } => login_window::run(&service),
        Command::Epic(command) => account(Service::Epic, &command),
        Command::Gog(command) => match command {
            GogCommand::Account(command) => account(Service::Gog, &command),
            GogCommand::Installers { product_id } => account_commands::installers(product_id),
            GogCommand::Download {
                product_id,
                language,
                directory,
            } => account_commands::download(product_id, &language, directory),
        },
    }
}

fn account(service: Service, command: &AccountCommand) -> anyhow::Result<()> {
    match command {
        AccountCommand::Login => account_commands::login(service),
        AccountCommand::Status => account_commands::status(service),
        AccountCommand::Logout => account_commands::logout(service),
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn commands_are_consistent() {
        Cli::command().debug_assert();
    }
}
