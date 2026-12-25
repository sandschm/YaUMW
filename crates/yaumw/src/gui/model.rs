//! What the window shows, without any drawing.

use std::ffi::OsString;
use std::path::PathBuf;

use yaumw_core::account::Service;
use yaumw_core::check::{CheckEntry, Report, SourceKind, UpdateStatus};
use yaumw_core::github::Repositories;
use yaumw_core::history::Change;
use yaumw_core::i18n::Language;
use yaumw_core::install::{InstallOutcome, Step};
use yaumw_core::journal::{self, Journal};
use yaumw_core::settings::{Settings, Theme};
use yaumw_core::tr;

/// Groups in the order in which they are shown.
pub const GROUPS: [SourceKind; 11] = [
    SourceKind::Winget,
    SourceKind::GitHub,
    SourceKind::Store,
    SourceKind::Steam,
    SourceKind::Epic,
    SourceKind::Gog,
    SourceKind::Ubisoft,
    SourceKind::JetBrainsToolbox,
    SourceKind::Folder,
    SourceKind::Component,
    SourceKind::None,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Updates,
    Software,
    History,
    Settings,
    Log,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Download,
    Install,
}

/// What the view asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Check,
    Process(Mode, Vec<CheckEntry>),
    Stop,
    AnswerClose(bool),
    Restore(Change),
    ChooseFolder,
    AddProgramFolder,
    RemoveProgramFolder(PathBuf),
    /// Where a program comes from on GitHub. Without a repository it is forgotten.
    SetRepository(String, Option<String>),
    /// `None` follows the system.
    SetLanguage(Option<Language>),
    SetTheme(Theme),
    /// Opens a folder or a web page.
    Open(OsString),
    OpenLicenses,
    SignIn(Service),
    VerifySignIn(Service),
    SignOut(Service),
    CloseWindow,
}

/// What the background work reports.
#[derive(Debug)]
pub enum Event {
    Checked(Report),
    CheckFailed(String),
    Started(CheckEntry),
    Step(CheckEntry, Step),
    Finished(CheckEntry, Result<Success, String>),
    CloseQuestion(String),
    History(Vec<Change>),
    Log(String),
    Notice(String),
    Idle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Success {
    Downloaded,
    Installed(InstallOutcome),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ItemState {
    Untouched,
    Waiting,
    Running(Option<Step>),
    Done(String),
    /// The installer has finished without a visible result.
    Unconfirmed(String),
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct Item {
    pub entry: CheckEntry,
    pub is_selected: bool,
    pub state: ItemState,
}

impl Item {
    fn new(entry: CheckEntry) -> Self {
        // Major upgrades may cost money, and programs in own folders have to be
        // replaced by hand, so choosing them is up to the user.
        let is_selected = !opens_other_program(entry.source)
            && entry.source != SourceKind::Folder
            && matches!(entry.status, UpdateStatus::Outdated { major: false, .. });
        Self {
            entry,
            is_selected,
            state: ItemState::Untouched,
        }
    }

    pub fn is_outdated(&self) -> bool {
        matches!(self.entry.status, UpdateStatus::Outdated { .. })
    }

    pub fn is_major(&self) -> bool {
        matches!(
            self.entry.status,
            UpdateStatus::Outdated { major: true, .. }
        )
    }

    /// Finished items stay visible until the next check.
    fn is_worth_showing(&self) -> bool {
        self.is_outdated() || self.state != ItemState::Untouched
    }
}

/// These sources are updated as a whole in their own program.
pub fn opens_other_program(source: SourceKind) -> bool {
    matches!(
        source,
        SourceKind::Store | SourceKind::Steam | SourceKind::Epic | SourceKind::JetBrainsToolbox
    )
}

/// Asks where a program comes from on GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryQuestion {
    pub program: String,
    pub text: String,
    pub is_assigned: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Activity {
    #[default]
    Idle,
    Checking,
    /// Updates or a restore are in progress.
    Working {
        done: usize,
        total: usize,
        is_stopping: bool,
    },
}

#[derive(Debug, Default)]
pub struct Model {
    pub page: Page,
    pub search: String,
    pub items: Vec<Item>,
    pub activity: Activity,
    pub was_checked: bool,
    /// The result is out of date, because the settings have changed.
    pub wants_check: bool,
    pub history: Vec<Change>,
    pub download_folder: PathBuf,
    pub settings: Settings,
    pub system_language: Language,
    pub log: Vec<String>,
    /// Keeps the log beyond this session.
    pub journal: Option<Journal>,
    pub notice: Option<String>,
    /// The program that has to close before the work can go on.
    pub close_question: Option<String>,
    pub asks_for_installation: bool,
    pub wants_search_focus: bool,
    pub asks_for_restore: Option<Change>,
    pub repository_question: Option<RepositoryQuestion>,
    pub shows_about: bool,
}

impl Model {
    pub fn is_idle(&self) -> bool {
        self.activity == Activity::Idle
    }

    /// Updates must not notice that settings change under them. A check may, as
    /// long as another one follows.
    pub fn is_working(&self) -> bool {
        matches!(self.activity, Activity::Working { .. })
    }

    /// Whether the check that somebody has asked for can start now.
    pub fn take_wanted_check(&mut self) -> bool {
        self.is_idle() && std::mem::take(&mut self.wants_check)
    }

    pub fn ask_for_repository(&mut self, program: &str) {
        let repositories = Repositories::new(&self.settings.github);
        self.repository_question = Some(RepositoryQuestion {
            program: program.to_owned(),
            text: repositories.of(program).unwrap_or_default().to_owned(),
            is_assigned: repositories.chosen(program).is_some(),
        });
    }

    /// A sign-in is only of use to those who have games from there.
    pub fn has_games_from(&self, service: Service) -> bool {
        let source = match service {
            Service::Gog => SourceKind::Gog,
            Service::Epic => SourceKind::Epic,
        };
        self.items.iter().any(|item| item.entry.source == source)
    }

    pub fn outdated_count(&self) -> usize {
        self.items.iter().filter(|item| item.is_outdated()).count()
    }

    pub fn selected(&self) -> impl Iterator<Item = &Item> {
        self.items
            .iter()
            .filter(|item| item.is_selected && item.is_outdated())
    }

    pub fn clear_selection(&mut self) {
        for item in &mut self.items {
            item.is_selected = false;
        }
    }

    /// Indices of the items of a group that match page and search.
    pub fn visible(&self, group: SourceKind) -> Vec<usize> {
        let search = self.search.trim().to_lowercase();
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.entry.source == group)
            .filter(|(_, item)| self.page == Page::Software || item.is_worth_showing())
            .filter(|(_, item)| item.entry.name.to_lowercase().contains(&search))
            .map(|(index, _)| index)
            .collect()
    }

    /// Marks the selected items as waiting and returns their entries.
    pub fn start(&mut self, entries: &[CheckEntry]) {
        self.notice = None;
        self.activity = Activity::Working {
            done: 0,
            total: entries.len(),
            is_stopping: false,
        };
        for item in &mut self.items {
            if entries.contains(&item.entry) {
                item.state = ItemState::Waiting;
            }
        }
    }

    pub fn stop(&mut self) {
        if let Activity::Working { is_stopping, .. } = &mut self.activity {
            *is_stopping = true;
        }
    }

    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Checked(report) => {
                for warning in &report.warnings {
                    self.add_log(tr!("Warning: {warning}", "Warnung: {warning}"));
                }
                self.notice = (!report.warnings.is_empty()).then(|| {
                    tr!(
                        "Not all sources were reachable, see the log",
                        "Nicht alle Quellen waren erreichbar, siehe Protokoll"
                    )
                });
                let updates = report
                    .entries
                    .iter()
                    .filter(|entry| matches!(entry.status, UpdateStatus::Outdated { .. }));
                let updates = updates.count();
                self.add_log(tr!(
                    "{} programs checked, {updates} with an update",
                    "{} Programme geprüft, {updates} mit Update",
                    report.entries.len()
                ));
                self.items = report.entries.into_iter().map(Item::new).collect();
                self.was_checked = true;
            }
            Event::CheckFailed(error) => {
                self.add_log(tr!(
                    "Check failed: {error}",
                    "Prüfung fehlgeschlagen: {error}"
                ));
                self.notice = Some(error);
            }
            Event::Started(entry) => {
                self.add_log(format!("--- {}", entry.name));
                self.set_state(&entry, ItemState::Running(None));
            }
            Event::Step(entry, step) => self.set_state(&entry, ItemState::Running(Some(step))),
            Event::Finished(entry, result) => self.finish(&entry, result),
            Event::CloseQuestion(program) => self.close_question = Some(program),
            Event::History(changes) => self.history = changes,
            Event::Log(line) => self.add_log(line),
            Event::Notice(text) => {
                self.add_log(text.clone());
                self.notice = Some(text);
            }
            Event::Idle => {
                self.activity = Activity::Idle;
                self.close_question = None;
                for item in &mut self.items {
                    if matches!(item.state, ItemState::Waiting | ItemState::Running(_)) {
                        item.state = ItemState::Untouched;
                    }
                }
            }
        }
    }

    fn finish(&mut self, entry: &CheckEntry, result: Result<Success, String>) {
        if let Activity::Working { done, .. } = &mut self.activity {
            *done += 1;
        }
        let state = match &result {
            Ok(Success::Installed(InstallOutcome::Unconfirmed { hint })) => {
                ItemState::Unconfirmed(tr!("Not confirmed. {hint}", "Nicht bestätigt. {hint}"))
            }
            Ok(success) => ItemState::Done(describe(success)),
            Err(error) => ItemState::Failed(error.clone()),
        };
        if let ItemState::Done(text) | ItemState::Unconfirmed(text) | ItemState::Failed(text) =
            &state
        {
            self.add_log(format!("{}: {text}", entry.name));
        }
        let Some(item) = self.items.iter_mut().find(|item| item.entry == *entry) else {
            return;
        };
        item.state = state;
        if result.is_ok() {
            item.is_selected = false;
        }
        if let Ok(Success::Installed(InstallOutcome::Installed { version, .. })) = result {
            item.entry.installed = version;
            item.entry.status = UpdateStatus::UpToDate;
        }
    }

    fn set_state(&mut self, entry: &CheckEntry, state: ItemState) {
        if let Some(item) = self.items.iter_mut().find(|item| item.entry == *entry) {
            item.state = state;
        }
    }

    /// Shows the log of earlier sessions and adds to it from now on.
    pub fn open_journal(&mut self, journal: Journal) {
        match journal.read() {
            Ok(lines) => self.log = lines,
            Err(error) => self.add_log(tr!(
                "The earlier log is not readable: {error}",
                "Das frühere Protokoll ist nicht lesbar: {error}"
            )),
        }
        self.journal = Some(journal);
    }

    fn add_log(&mut self, text: String) {
        let line = journal::stamped(&text);
        let result = self
            .journal
            .as_ref()
            .map_or(Ok(()), |journal| journal.write(&line));
        self.log.push(line);
        if let Err(error) = result {
            // Once is enough, the next line would fail as well.
            self.journal = None;
            self.log.push(journal::stamped(&tr!(
                "The log cannot be saved: {error}",
                "Das Protokoll lässt sich nicht speichern: {error}"
            )));
        }
        let excess = self.log.len().saturating_sub(journal::MAX_LINES);
        self.log.drain(..excess);
    }
}

fn describe(success: &Success) -> String {
    match success {
        Success::Downloaded => tr!("Downloaded and verified", "Geladen und geprüft"),
        Success::Installed(InstallOutcome::Installed { hint, .. }) => {
            let text = tr!("Installed and verified", "Installiert und geprüft");
            match hint {
                Some(hint) => format!("{text}. {hint}"),
                None => text,
            }
        }
        Success::Installed(
            InstallOutcome::Unconfirmed { hint } | InstallOutcome::HandedOver { hint },
        ) => hint.clone(),
    }
}

#[cfg(test)]
pub mod tests {
    use yaumw_core::check::Reason;

    use super::*;

    pub fn entry(name: &str, source: SourceKind, status: UpdateStatus) -> CheckEntry {
        CheckEntry {
            name: name.to_owned(),
            source,
            package: Some(name.to_lowercase()),
            path: None,
            installed: Some("1.0".to_owned()),
            status,
        }
    }

    pub fn outdated(latest: &str, major: bool) -> UpdateStatus {
        UpdateStatus::Outdated {
            latest: Some(latest.to_owned()),
            major,
        }
    }

    pub fn checked_model() -> Model {
        let mut model = Model::default();
        model.apply(Event::Checked(Report {
            entries: vec![
                entry("VLC", SourceKind::Winget, outdated("3.0.24", false)),
                entry("WinRAR", SourceKind::Winget, outdated("7.0", true)),
                entry("Git", SourceKind::Winget, UpdateStatus::UpToDate),
                entry("Apple Music", SourceKind::Store, outdated("27.4", false)),
                entry(
                    ".NET Runtime",
                    SourceKind::Component,
                    outdated("2.108.0", false),
                ),
                entry(
                    "OpenAL",
                    SourceKind::Winget,
                    UpdateStatus::unknown(Reason::NoInstalledVersion),
                ),
                entry(
                    "Brave",
                    SourceKind::None,
                    UpdateStatus::unknown(Reason::NoSource),
                ),
            ],
            warnings: Vec::new(),
        }));
        model
    }

    fn selected(model: &Model) -> Vec<&str> {
        model
            .selected()
            .map(|item| item.entry.name.as_str())
            .collect()
    }

    #[test]
    fn major_upgrades_and_other_programs_are_not_preselected() {
        assert_eq!(selected(&checked_model()), ["VLC", ".NET Runtime"]);
    }

    #[test]
    fn changes_during_a_check_lead_to_another_one() {
        let mut model = Model {
            activity: Activity::Checking,
            wants_check: true,
            ..Model::default()
        };
        assert!(!model.take_wanted_check());
        model.apply(Event::Idle);
        assert!(model.take_wanted_check());
        assert!(!model.take_wanted_check());
    }

    #[test]
    fn the_log_outlives_the_window() {
        let folder = tempfile::tempdir().unwrap();
        let journal = || Journal::new(folder.path().join("log.txt"));
        let mut first = Model::default();
        first.open_journal(journal());
        first.apply(Event::Notice("winget failed\nwith details".to_owned()));
        let mut second = Model::default();
        second.open_journal(journal());
        assert_eq!(second.log, first.log);
        assert!(second.log[0].ends_with("winget failed with details"));
    }

    #[test]
    fn a_log_that_cannot_be_saved_is_still_shown() {
        // A folder is no file that can be written to.
        let folder = tempfile::tempdir().unwrap();
        let mut model = Model {
            journal: Some(Journal::new(folder.path())),
            ..Model::default()
        };
        model.apply(Event::Log("one".to_owned()));
        model.apply(Event::Log("two".to_owned()));
        assert_eq!(model.log.len(), 3);
    }

    #[test]
    fn installed_items_become_current_but_stay_visible() {
        let mut model = checked_model();
        let vlc = model.items[0].entry.clone();
        model.start(std::slice::from_ref(&vlc));
        assert_eq!(model.items[0].state, ItemState::Waiting);
        model.apply(Event::Started(vlc.clone()));
        let outcome = InstallOutcome::Installed {
            version: Some("3.0.24".to_owned()),
            hint: None,
        };
        model.apply(Event::Finished(vlc, Ok(Success::Installed(outcome))));
        model.apply(Event::Idle);
        assert!(model.is_idle());
        assert_eq!(model.items[0].entry.status, UpdateStatus::UpToDate);
        assert_eq!(model.items[0].entry.installed.as_deref(), Some("3.0.24"));
        assert!(model.visible(SourceKind::Winget).contains(&0));
        assert_eq!(selected(&model), [".NET Runtime"]);
    }

    #[test]
    fn unconfirmed_items_stay_outdated_but_are_not_tried_again() {
        let mut model = checked_model();
        let vlc = model.items[0].entry.clone();
        model.start(std::slice::from_ref(&vlc));
        let hint = "Windows still shows version 1.0".to_owned();
        let outcome = InstallOutcome::Unconfirmed { hint };
        model.apply(Event::Finished(vlc, Ok(Success::Installed(outcome))));
        model.apply(Event::Idle);
        let item = &model.items[0];
        assert!(matches!(&item.state, ItemState::Unconfirmed(text) if text.contains("1.0")));
        assert!(item.is_outdated() && !item.is_selected);
        assert_eq!(item.entry.installed.as_deref(), Some("1.0"));
    }

    #[test]
    fn failed_and_downloaded_items_can_still_be_installed() {
        let mut model = checked_model();
        let vlc = model.items[0].entry.clone();
        model.start(std::slice::from_ref(&vlc));
        model.apply(Event::Finished(vlc.clone(), Err("kaputt".to_owned())));
        assert!(model.items[0].is_selected && model.items[0].is_outdated());
        model.apply(Event::Finished(vlc, Ok(Success::Downloaded)));
        assert!(model.items[0].is_outdated());
    }

    #[test]
    fn stopping_resets_what_has_not_started() {
        let mut model = checked_model();
        let entries: Vec<CheckEntry> = model.selected().map(|item| item.entry.clone()).collect();
        model.start(&entries);
        model.stop();
        model.apply(Event::Idle);
        assert!(
            model
                .items
                .iter()
                .all(|item| item.state == ItemState::Untouched)
        );
    }

    #[test]
    fn search_and_page_limit_the_list() {
        let mut model = checked_model();
        assert_eq!(model.visible(SourceKind::Winget).len(), 2);
        model.page = Page::Software;
        assert_eq!(model.visible(SourceKind::Winget).len(), 4);
        model.search = " WINR ".to_owned();
        assert_eq!(model.visible(SourceKind::Winget), [1]);
    }
}
