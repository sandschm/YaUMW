//! Does the slow work in the background, so that the window stays responsive.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use eframe::egui;
use yaumw_core::account::Service;
use yaumw_core::check::CheckEntry;
use yaumw_core::fetch::FetchedFile;
use yaumw_core::history::Change;
use yaumw_core::install::{InstallOutcome, Step, SystemRunningPrograms};
use yaumw_core::tr;

use super::model::{Event, Mode, Success};
use crate::accounts;
use crate::processing::{self, Observer, Processor, describe};
use crate::wiring::{self, Environment};

const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

pub enum Task {
    Check,
    Process(Mode, Vec<CheckEntry>),
    Restore(Change),
    SignIn(Service),
    VerifySignIn(Service),
    SignOut(Service),
}

/// The window's end of the connection to the background thread.
pub struct Worker {
    tasks: Sender<Task>,
    answers: Sender<bool>,
    events: Receiver<Event>,
    is_stopping: Arc<AtomicBool>,
}

impl Worker {
    pub fn start(context: egui::Context) -> Self {
        let (tasks, task_receiver) = mpsc::channel();
        let (answers, answer_receiver) = mpsc::channel();
        let (event_sender, events) = mpsc::channel();
        let is_stopping = Arc::new(AtomicBool::new(false));
        let background = Background {
            reporter: Reporter {
                events: event_sender,
                context,
            },
            answers: answer_receiver,
            is_stopping: is_stopping.clone(),
            environment: None,
        };
        thread::spawn(move || background.run(&task_receiver));
        Self {
            tasks,
            answers,
            events,
            is_stopping,
        }
    }

    pub fn send(&self, task: Task) {
        self.is_stopping.store(false, Ordering::Relaxed);
        // Fails only if the thread is gone, i.e. while the window closes.
        let _ = self.tasks.send(task);
    }

    /// Finishes the current update and skips the remaining ones.
    pub fn stop(&self) {
        self.is_stopping.store(true, Ordering::Relaxed);
    }

    pub fn answer(&self, may_close: bool) {
        let _ = self.answers.send(may_close);
    }

    pub fn events(&self) -> impl Iterator<Item = Event> {
        self.events.try_iter()
    }
}

#[derive(Clone)]
struct Reporter {
    events: Sender<Event>,
    context: egui::Context,
}

impl Reporter {
    fn send(&self, event: Event) {
        let _ = self.events.send(event);
        self.context.request_repaint();
    }
}

struct Background {
    reporter: Reporter,
    answers: Receiver<bool>,
    is_stopping: Arc<AtomicBool>,
    environment: Option<Environment>,
}

impl Background {
    fn run(mut self, tasks: &Receiver<Task>) {
        for task in tasks {
            let result = match task {
                Task::Check => {
                    self.check();
                    Ok(())
                }
                Task::Process(mode, entries) => self.process(mode, &entries),
                Task::Restore(change) => self.restore(&change).map(|()| self.check()),
                Task::SignIn(service) => self.sign_in(service),
                Task::VerifySignIn(service) => accounts::verify(service).map(|()| {
                    self.notify(tr!(
                        "The sign-in to {service} is valid",
                        "Die Anmeldung bei {service} ist gültig"
                    ));
                }),
                Task::SignOut(service) => accounts::sign_out(service).map(|()| {
                    self.notify(tr!(
                        "The sign-in to {service} was removed",
                        "Die Anmeldung bei {service} wurde entfernt"
                    ));
                }),
            };
            if let Err(error) = result {
                self.notify(format!("{error}"));
            }
            self.report_history();
            self.reporter.send(Event::Idle);
        }
    }

    fn check(&mut self) {
        let result = Environment::load().and_then(|environment| {
            let report = environment.check()?;
            self.environment = Some(environment);
            Ok(report)
        });
        self.reporter.send(match result {
            Ok(report) => Event::Checked(report),
            Err(error) => Event::CheckFailed(format!("{error}")),
        });
    }

    fn sign_in(&mut self, service: Service) -> anyhow::Result<()> {
        accounts::sign_in(service)?;
        if service == Service::Epic {
            // Only now can YaUMW tell which games have an update.
            self.check();
        }
        self.notify(tr!("Signed in to {service}", "Bei {service} angemeldet"));
        Ok(())
    }

    fn process(&self, mode: Mode, entries: &[CheckEntry]) -> anyhow::Result<()> {
        let environment = self.environment()?;
        let processor = Processor::new(
            environment.update_fetcher(wiring::download_directory()?)?,
            environment.update_installer()?,
            SystemRunningPrograms,
        );
        for entry in entries {
            if self.is_stopping.load(Ordering::Relaxed) {
                break;
            }
            self.reporter.send(Event::Started(entry.clone()));
            let mut observer = WindowObserver {
                entry: Some(entry),
                background: self,
                last_progress: None,
            };
            let result = match mode {
                Mode::Download => processor
                    .download(entry, &mut observer)
                    .map(|_| Success::Downloaded),
                Mode::Install => processor
                    .install(entry, &mut observer)
                    .map(Success::Installed),
            };
            let result = result.map_err(|error| format!("{error}"));
            self.reporter.send(Event::Finished(entry.clone(), result));
        }
        Ok(())
    }

    fn environment(&self) -> anyhow::Result<&Environment> {
        self.environment.as_ref().with_context(|| {
            tr!(
                "Nothing has been checked yet",
                "Es wurde noch nicht geprüft"
            )
        })
    }

    fn restore(&self, change: &Change) -> anyhow::Result<()> {
        let installer = self.environment()?.winget_installer()?;
        let mut observer = WindowObserver {
            entry: None,
            background: self,
            last_progress: None,
        };
        let outcome =
            processing::restore(&installer, &SystemRunningPrograms, change, &mut observer)?;
        let version = change.previous().unwrap_or("-");
        let name = &change.name;
        let (text, hint) = match outcome {
            InstallOutcome::Installed { hint, .. } => (
                tr!(
                    "{name} {version} is installed again",
                    "{name} {version} ist wieder installiert"
                ),
                hint,
            ),
            InstallOutcome::Unconfirmed { hint } | InstallOutcome::HandedOver { hint } => (
                tr!(
                    "{name} {version} is not confirmed",
                    "{name} {version} ist nicht bestätigt"
                ),
                Some(hint),
            ),
        };
        self.notify(match hint {
            Some(hint) => format!("{text}. {hint}"),
            None => text,
        });
        Ok(())
    }

    fn report_history(&self) {
        if let Ok(changes) = wiring::history().and_then(|history| Ok(history.changes()?)) {
            self.reporter.send(Event::History(changes));
        }
    }

    fn notify(&self, text: String) {
        self.reporter.send(Event::Notice(text));
    }
}

struct WindowObserver<'a> {
    /// Missing while an old version is restored.
    entry: Option<&'a CheckEntry>,
    background: &'a Background,
    last_progress: Option<Instant>,
}

impl Observer for WindowObserver<'_> {
    fn step(&mut self, step: Step) {
        let is_recent = self
            .last_progress
            .is_some_and(|last| last.elapsed() < PROGRESS_INTERVAL);
        // Only numbers may be skipped.
        let may_skip = matches!(step, Step::Downloading(_)) && is_recent;
        if let Some(entry) = self.entry
            && !may_skip
        {
            self.last_progress = Some(Instant::now());
            self.background
                .reporter
                .send(Event::Step(entry.clone(), step));
        }
    }

    fn fetched(&mut self, files: &[FetchedFile]) {
        for file in files {
            let reporter = &self.background.reporter;
            reporter.send(Event::Log(file.path.display().to_string()));
            reporter.send(Event::Log(describe(file.proof)));
        }
    }

    /// Waits until the user has answered in the window.
    fn may_close(&mut self, program: &str) -> anyhow::Result<bool> {
        // An answer that came too late must not decide about the next program.
        while self.background.answers.try_recv().is_ok() {}
        let question = Event::CloseQuestion(program.to_owned());
        self.background.reporter.send(question);
        self.background
            .answers
            .recv()
            .with_context(|| tr!("The window was closed", "Das Fenster wurde geschlossen"))
    }
}
