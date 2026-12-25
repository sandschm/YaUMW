//! The menu bar below the title of the window.

use std::ffi::OsString;

use eframe::egui::{Button, Key, KeyboardShortcut, MenuBar, Modifiers, Ui};
use yaumw_core::tr;

use super::model::{Action, Model, Page};

const PROJECT_PAGE: &str = "https://github.com/sandschm/YaUMW";
const ISSUES_PAGE: &str = "https://github.com/sandschm/YaUMW/issues";
pub const LICENSE_PAGE: &str = "https://github.com/sandschm/YaUMW/blob/main/LICENSE";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    Show(Page),
    Check,
    ShowDownloads,
    ChooseFolder,
    Search,
    Close,
    OpenPage(&'static str),
    OpenLicenses,
    ShowAbout,
}

struct Entry {
    title: String,
    command: Command,
    shortcut: Option<KeyboardShortcut>,
}

fn entry(title: String, command: Command, key: impl Into<Option<Key>>) -> Entry {
    let shortcut = key.into().map(|key| match key {
        Key::F5 => KeyboardShortcut::new(Modifiers::NONE, key),
        _ => KeyboardShortcut::new(Modifiers::CTRL, key),
    });
    Entry {
        title,
        command,
        shortcut,
    }
}

pub fn show(ui: &mut Ui, model: &mut Model, actions: &mut Vec<Action>) {
    // A dialog has to be answered first.
    let is_blocked = model.close_question.is_some()
        || model.asks_for_installation
        || model.asks_for_restore.is_some()
        || model.repository_question.is_some()
        || model.shows_about;
    let mut chosen = None;
    MenuBar::new().ui(ui, |ui| {
        for (title, entries) in menus() {
            for entry in entries.iter().flatten() {
                if let Some(shortcut) = &entry.shortcut
                    && !is_blocked
                    && ui.input_mut(|input| input.consume_shortcut(shortcut))
                {
                    chosen = Some(entry.command);
                }
            }
            ui.menu_button(title, |ui| {
                for entry in entries {
                    match entry {
                        Some(entry) => {
                            if item(ui, &entry, is_enabled(entry.command, model)) {
                                chosen = Some(entry.command);
                            }
                        }
                        None => {
                            ui.separator();
                        }
                    }
                }
            });
        }
    });
    if let Some(command) = chosen.filter(|command| is_enabled(*command, model)) {
        perform(command, model, actions);
    }
}

fn item(ui: &mut Ui, entry: &Entry, is_enabled: bool) -> bool {
    let mut button = Button::new(&entry.title);
    if let Some(shortcut) = &entry.shortcut {
        button = button.shortcut_text(ui.ctx().format_shortcut(shortcut));
    }
    ui.add_enabled(is_enabled, button).clicked()
}

fn is_enabled(command: Command, model: &Model) -> bool {
    match command {
        Command::Check => model.is_idle(),
        Command::ChooseFolder => !model.is_working(),
        _ => true,
    }
}

fn perform(command: Command, model: &mut Model, actions: &mut Vec<Action>) {
    match command {
        Command::Show(page) => model.page = page,
        Command::Check => actions.push(Action::Check),
        Command::ChooseFolder => actions.push(Action::ChooseFolder),
        Command::ShowDownloads => {
            actions.push(Action::Open(model.download_folder.clone().into()));
        }
        Command::Search => {
            if !matches!(model.page, Page::Updates | Page::Software) {
                model.page = Page::Software;
            }
            model.wants_search_focus = true;
        }
        Command::Close => actions.push(Action::CloseWindow),
        Command::OpenPage(address) => actions.push(Action::Open(OsString::from(address))),
        Command::OpenLicenses => actions.push(Action::OpenLicenses),
        Command::ShowAbout => model.shows_about = true,
    }
}

/// `None` is a line between two entries.
type Menu = (String, Vec<Option<Entry>>);

fn menus() -> [Menu; 3] {
    let file = vec![
        Some(entry(
            tr!("Check again", "Erneut prüfen"),
            Command::Check,
            Key::F5,
        )),
        None,
        Some(entry(
            tr!("Open Download Folder", "Download-Ordner öffnen"),
            Command::ShowDownloads,
            Key::D,
        )),
        Some(entry(
            tr!("Change Download Folder …", "Download-Ordner ändern …"),
            Command::ChooseFolder,
            None,
        )),
        None,
        Some(entry(
            tr!("Settings", "Einstellungen"),
            Command::Show(Page::Settings),
            Key::Comma,
        )),
        None,
        Some(entry(tr!("Exit", "Beenden"), Command::Close, Key::Q)),
    ];
    let view = vec![
        Some(entry(
            "Updates".to_owned(),
            Command::Show(Page::Updates),
            Key::Num1,
        )),
        Some(entry(
            tr!("All software", "Alle Programme"),
            Command::Show(Page::Software),
            Key::Num2,
        )),
        Some(entry(
            tr!("History", "Verlauf"),
            Command::Show(Page::History),
            Key::Num3,
        )),
        Some(entry(
            tr!("Log", "Protokoll"),
            Command::Show(Page::Log),
            Key::Num4,
        )),
        None,
        Some(entry(tr!("Search", "Suchen"), Command::Search, Key::F)),
    ];
    let help = vec![
        Some(entry(
            tr!("YaUMW on GitHub", "YaUMW auf GitHub"),
            Command::OpenPage(PROJECT_PAGE),
            None,
        )),
        Some(entry(
            tr!("Report a Problem", "Problem melden"),
            Command::OpenPage(ISSUES_PAGE),
            None,
        )),
        Some(entry(
            tr!("Licenses", "Lizenzen"),
            Command::OpenLicenses,
            None,
        )),
        None,
        Some(entry(
            tr!("About YaUMW", "Über YaUMW"),
            Command::ShowAbout,
            None,
        )),
    ];
    [
        (tr!("File", "Datei"), file),
        (tr!("View", "Ansicht"), view),
        (tr!("Help", "Hilfe"), help),
    ]
}
