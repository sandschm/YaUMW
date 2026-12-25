//! The window of YaUMW.

mod menu;
mod model;
mod style;
mod view;
#[cfg(test)]
mod view_tests;
mod worker;

use std::env;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use anyhow::anyhow;
use eframe::egui;
use yaumw_core::github;
use yaumw_core::i18n::{self, Language};
use yaumw_core::install::{Opener, SystemOpener};
use yaumw_core::settings::Settings;
use yaumw_core::system;
use yaumw_core::tr;

use crate::wiring;
use model::{Action, Activity, Event, Model};
use worker::{Task, Worker};

const TITLE: &str = "YaUMW";
const ICON: &[u8] = include_bytes!("../../../../packaging/icon.png");
const SIZE: [f32; 2] = [980.0, 700.0];
const MINIMUM_SIZE: [f32; 2] = [760.0, 480.0];
/// `packaging/package.ps1` collects the texts of all libraries in this file.
const LICENSES: &str = "Licenses.txt";

pub fn run() -> anyhow::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_icon(eframe::icon_data::from_png_bytes(ICON)?)
            .with_inner_size(SIZE)
            .with_min_inner_size(MINIMUM_SIZE),
        centered: true,
        ..Default::default()
    };
    let result = eframe::run_native(
        TITLE,
        options,
        Box::new(|creation| Ok(Box::new(Window::new(&creation.egui_ctx)))),
    );
    result.map_err(|error| {
        anyhow!(tr!(
            "The window could not be opened: {error}",
            "Das Fenster ließ sich nicht öffnen: {error}"
        ))
    })
}

/// The window has no console, so an error needs a message box of its own.
pub fn show_error(error: &anyhow::Error) {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(TITLE)
        .set_description(error.to_string())
        .show();
}

struct Window {
    model: Model,
    worker: Worker,
    may_close: bool,
    context: egui::Context,
}

impl Window {
    fn new(context: &egui::Context) -> Self {
        style::apply(context);
        let mut window = Self {
            model: Model::default(),
            worker: Worker::start(context.clone()),
            may_close: false,
            context: context.clone(),
        };
        window.model.system_language = wiring::system_language();
        match wiring::settings() {
            Ok(settings) => window.model.settings = settings,
            Err(error) => window.model.apply(Event::Notice(error.to_string())),
        }
        style::set_theme(context, window.model.settings.theme);
        match wiring::journal() {
            Ok(journal) => window.model.open_journal(journal),
            Err(error) => window.model.apply(Event::Notice(error.to_string())),
        }
        // Problems on other PCs can only be understood with these versions.
        let version = env!("CARGO_PKG_VERSION");
        let system = system::describe();
        window
            .model
            .apply(Event::Log(format!("=== YaUMW {version}, {system}")));
        window.refresh_folder();
        // Checking changes nothing, so it can start right away.
        window.perform(Action::Check);
        window
    }

    fn refresh_folder(&mut self) {
        match wiring::download_directory() {
            Ok(folder) => self.model.download_folder = folder,
            Err(error) => self.model.apply(Event::Notice(format!("{error}"))),
        }
    }

    fn perform(&mut self, action: Action) {
        match action {
            Action::Check => {
                self.model.activity = Activity::Checking;
                self.worker.send(Task::Check);
            }
            Action::Process(mode, entries) => {
                self.model.start(&entries);
                self.worker.send(Task::Process(mode, entries));
            }
            Action::Stop => {
                self.model.stop();
                self.worker.stop();
            }
            Action::AnswerClose(may_close) => {
                self.model.close_question = None;
                self.worker.answer(may_close);
            }
            Action::Restore(change) => self.work_on(Task::Restore(change)),
            Action::SignIn(service) => self.work_on(Task::SignIn(service)),
            Action::VerifySignIn(service) => self.work_on(Task::VerifySignIn(service)),
            Action::SignOut(service) => self.work_on(Task::SignOut(service)),
            Action::ChooseFolder => self.choose_folder(),
            Action::SetRepository(program, repository) => {
                self.change_settings(|settings| {
                    let is_other = |name: &String| github::key(name) != github::key(&program);
                    settings.github.retain(|name, _| is_other(name));
                    if let Some(repository) = repository {
                        settings.github.insert(program, repository);
                    }
                });
                self.check_again();
            }
            Action::AddProgramFolder => self.add_program_folder(),
            Action::RemoveProgramFolder(folder) => {
                self.change_settings(|settings| {
                    settings.program_folders.retain(|other| *other != folder);
                });
                self.check_again();
            }
            Action::SetLanguage(language) => self.set_language(language),
            Action::SetTheme(theme) => {
                self.change_settings(|settings| settings.theme = theme);
                style::set_theme(&self.context, theme);
            }
            Action::Open(target) => self.open(&target),
            Action::OpenLicenses => {
                let file = env::current_exe().ok().and_then(|exe| licenses_file(&exe));
                match file {
                    Some(file) => self.open(file.as_os_str()),
                    None => self.open(menu::LICENSE_PAGE.as_ref()),
                }
            }
            Action::CloseWindow => {
                self.context.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn open(&mut self, target: &OsStr) {
        if SystemOpener.open(target).is_err() {
            self.model.apply(Event::Notice(tr!(
                "{} does not exist yet",
                "{} gibt es noch nicht",
                target.display()
            )));
        }
    }

    fn work_on(&mut self, task: Task) {
        self.model.start(&[]);
        self.worker.send(task);
    }

    fn change_settings(&mut self, change: impl FnOnce(&mut Settings)) {
        match wiring::change_settings(change) {
            Ok(settings) => self.model.settings = settings,
            Err(error) => self.model.apply(Event::Notice(error.to_string())),
        }
    }

    fn set_language(&mut self, language: Option<Language>) {
        self.change_settings(|settings| settings.language = language);
        i18n::set_current(language.unwrap_or(self.model.system_language));
    }

    fn choose_folder(&mut self) {
        let Some(folder) = rfd::FileDialog::new()
            .set_title(tr!("Folder for downloads", "Ordner für Downloads"))
            .pick_folder()
        else {
            return;
        };
        self.change_settings(|settings| settings.download_directory = Some(folder));
        self.refresh_folder();
    }

    fn add_program_folder(&mut self) {
        let Some(folder) = rfd::FileDialog::new()
            .set_title(tr!("Folder with programs", "Ordner mit Programmen"))
            .pick_folder()
        else {
            return;
        };
        if self.model.settings.program_folders.contains(&folder) {
            return;
        }
        self.change_settings(|settings| settings.program_folders.push(folder));
        self.check_again();
    }

    /// Waits for the current check, so that changes can follow each other.
    fn check_again(&mut self) {
        self.model.wants_check = true;
        self.start_wanted_check();
    }

    fn start_wanted_check(&mut self) {
        if self.model.take_wanted_check() {
            self.perform(Action::Check);
        }
    }

    /// The first attempt to close waits for the current update.
    fn guard_closing(&mut self, context: &egui::Context) {
        let is_closing = context.input(|input| input.viewport().close_requested());
        let is_working = self.model.is_working();
        if !is_closing || !is_working || self.may_close {
            return;
        }
        context.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        self.may_close = true;
        self.perform(Action::Stop);
        self.model.notice = Some(tr!(
            "The current update is being finished. Closing again does not wait for it.",
            "Das laufende Update wird noch beendet. Erneutes Schließen wartet nicht darauf."
        ));
    }
}

impl eframe::App for Window {
    fn logic(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        let events: Vec<Event> = self.worker.events().collect();
        for event in events {
            self.model.apply(event);
        }
        if self.model.is_idle() {
            self.may_close = false;
        }
        self.start_wanted_check();
        self.guard_closing(context);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        for action in view::show(ui, &mut self.model) {
            self.perform(action);
        }
    }
}

/// During development there is no such file.
fn licenses_file(executable: &Path) -> Option<PathBuf> {
    Some(executable.with_file_name(LICENSES)).filter(|file| file.exists())
}
