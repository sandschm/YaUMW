//! Draws the model and collects what the user wants to do.

use eframe::egui::collapsing_header::CollapsingState;
use eframe::egui::{
    self, Align, Button, CentralPanel, Checkbox, Color32, Frame, Id, Key, Label, Layout, Modal,
    Panel, ProgressBar, Response, RichText, ScrollArea, TextEdit, TextWrapMode, Ui, vec2,
};
use yaumw_core::account::Service;
use yaumw_core::check::{CheckEntry, SourceKind, UpdateStatus};
use yaumw_core::github;
use yaumw_core::history::Change;
use yaumw_core::i18n::Language;
use yaumw_core::install::Step;
use yaumw_core::settings::Theme;
use yaumw_core::tr;

use super::model::{
    Action, Activity, GROUPS, Item, ItemState, Mode, Model, Page, RepositoryQuestion,
    opens_other_program,
};
use super::{menu, style};

const SIDEBAR_WIDTH: f32 = 168.0;
const NAME_WIDTH: f32 = 250.0;
const DATE_WIDTH: f32 = 120.0;
const VERSION_WIDTH: f32 = 250.0;
const ROW_HEIGHT: f32 = 26.0;
const DIALOG_WIDTH: f32 = 400.0;
const DIALOG_MARGIN: f32 = 20.0;
const MEBIBYTE: u64 = 1024 * 1024;

pub fn show(ui: &mut Ui, model: &mut Model) -> Vec<Action> {
    let mut actions = Vec::new();
    Panel::top("menu").show(ui, |ui| menu::show(ui, model, &mut actions));
    Panel::left("navigation")
        .exact_size(SIDEBAR_WIDTH)
        .resizable(false)
        .show(ui, |ui| navigation(ui, model));
    if model.page == Page::Updates {
        Panel::bottom("actions").show(ui, |ui| action_bar(ui, model, &mut actions));
    }
    CentralPanel::default().show(ui, |ui| {
        if let Some(notice) = model.notice.clone() {
            notice_bar(ui, model, &notice);
        }
        match model.page {
            Page::Updates | Page::Software => software(ui, model, &mut actions),
            Page::History => history(ui, model, &mut actions),
            Page::Settings => settings(ui, model, &mut actions),
            Page::Log => log(ui, model, &mut actions),
        }
    });
    dialogs(ui, model, &mut actions);
    actions
}

fn navigation(ui: &mut Ui, model: &mut Model) {
    ui.add_space(14.0);
    ui.heading("YaUMW");
    ui.add_space(10.0);
    let updates = match model.outdated_count() {
        0 => "Updates".to_owned(),
        count => tr!("Updates ({count})", "Updates ({count})"),
    };
    for (page, title) in [
        (Page::Updates, updates),
        (Page::Software, tr!("All software", "Alle Programme")),
        (Page::History, tr!("History", "Verlauf")),
        (Page::Settings, tr!("Settings", "Einstellungen")),
        (Page::Log, tr!("Log", "Protokoll")),
    ] {
        let is_current = model.page == page;
        let button = Button::selectable(is_current, title)
            .min_size(vec2(ui.available_width(), 30.0))
            .right_text("");
        if ui.add(button).clicked() {
            model.page = page;
        }
    }
}

fn notice_bar(ui: &mut Ui, model: &mut Model, notice: &str) {
    Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(tr!("Close", "Schließen")).clicked() {
                    model.notice = None;
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(Label::new(notice).wrap());
                });
            });
        });
    });
    ui.add_space(4.0);
}

fn title_row(ui: &mut Ui, title: &str, add_controls: impl FnOnce(&mut Ui)) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.heading(title);
        ui.with_layout(Layout::right_to_left(Align::Center), add_controls);
    });
    ui.add_space(8.0);
}

fn software(ui: &mut Ui, model: &mut Model, actions: &mut Vec<Action>) {
    let title = if model.page == Page::Updates {
        "Updates".to_owned()
    } else {
        tr!("All software", "Alle Programme")
    };
    title_row(ui, &title, |ui| {
        if ui
            .add_enabled(
                model.is_idle(),
                Button::new(tr!("Check again", "Erneut prüfen")),
            )
            .clicked()
        {
            actions.push(Action::Check);
        }
        let search = TextEdit::singleline(&mut model.search)
            .hint_text(tr!("Search", "Suchen"))
            .desired_width(180.0);
        let search = ui.add(search);
        if std::mem::take(&mut model.wants_search_focus) {
            search.request_focus();
        }
    });
    checking_note(ui, model);
    let groups: Vec<(SourceKind, Vec<usize>)> = GROUPS
        .iter()
        .map(|group| (*group, model.visible(*group)))
        .filter(|(_, items)| !items.is_empty())
        .collect();
    if groups.is_empty() {
        empty_state(ui, model);
        return;
    }
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        for (source, items) in groups {
            group(ui, model, source, &items, actions);
        }
        ui.add_space(12.0);
    });
}

fn checking_note(ui: &mut Ui, model: &Model) {
    if model.activity != Activity::Checking {
        return;
    }
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(tr!(
            "Checking installed software …",
            "Installierte Programme werden geprüft …"
        ));
    });
    ui.add_space(6.0);
}

fn empty_state(ui: &mut Ui, model: &Model) {
    let text = if model.activity == Activity::Checking {
        return;
    } else if !model.search.trim().is_empty() {
        tr!(
            "No software matches the search.",
            "Kein Programm passt zur Suche."
        )
    } else if model.was_checked {
        tr!(
            "Everything is up to date.",
            "Alles ist auf dem neuesten Stand."
        )
    } else {
        tr!(
            "There is no result yet.",
            "Es liegt noch kein Ergebnis vor."
        )
    };
    ui.add_space(60.0);
    ui.vertical_centered(|ui| ui.label(text));
}

fn group(
    ui: &mut Ui,
    model: &mut Model,
    source: SourceKind,
    items: &[usize],
    actions: &mut Vec<Action>,
) {
    let is_idle = model.is_idle();
    // Components are numerous and rarely looked at one by one.
    let is_open = source != SourceKind::Component || !model.search.trim().is_empty();
    let id = Id::unique(("group", source, model.page == Page::Updates));
    CollapsingState::load_with_default_open(ui.ctx(), id, is_open)
        .show_header(ui, |ui| {
            ui.label(RichText::new(group_title(source)).strong());
            ui.label(RichText::new(items.len().to_string()).weak());
            // Also tells what is selected in a closed group.
            let is_selected = |index: &&usize| {
                let item = &model.items[**index];
                item.is_selected && item.is_outdated()
            };
            let selected = items.iter().filter(is_selected).count();
            if selected > 0 {
                ui.label(RichText::new(tr!("{selected} selected", "{selected} ausgewählt")).weak());
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if model.page != Page::Updates {
                    return;
                }
                if opens_other_program(source) {
                    let button = Button::new(tr!("Open {}", "{} öffnen", group_title(source)));
                    let entry = items.iter().map(|index| &model.items[*index].entry);
                    let entry = entry.into_iter().next().cloned();
                    if ui.add_enabled(is_idle, button).clicked()
                        && let Some(entry) = entry
                    {
                        actions.push(Action::Process(Mode::Install, vec![entry]));
                    }
                } else {
                    selection_buttons(ui, model, source, items);
                }
            });
        })
        .body(|ui| {
            let mut wanted = None;
            for index in items {
                // Programs with another source need none from GitHub.
                let can_assign = model.page == Page::Software
                    && matches!(source, SourceKind::None | SourceKind::GitHub)
                    && !model.is_working();
                if row(ui, &mut model.items[*index], is_idle, can_assign) {
                    wanted = Some(model.items[*index].entry.name.clone());
                }
            }
            if let Some(program) = wanted {
                model.ask_for_repository(&program);
            }
        });
    ui.add_space(4.0);
}

fn selection_buttons(ui: &mut Ui, model: &mut Model, source: SourceKind, items: &[usize]) {
    let title = group_title(source);
    for (text, is_selected) in [(tr!("None", "Keine"), false), (tr!("All", "Alle"), true)] {
        let response = ui.add_enabled(model.is_idle(), Button::new(&text).small());
        response.widget_info(|| {
            let label = tr!("{title}: Select {text}", "{title}: {text} auswählen");
            egui::WidgetInfo::labeled(egui::Role::Button, true, label)
        });
        if response.clicked() {
            for index in items {
                let item = &mut model.items[*index];
                item.is_selected = is_selected && item.is_outdated();
            }
        }
    }
}

fn group_title(source: SourceKind) -> String {
    match source {
        SourceKind::Winget => "Apps".to_owned(),
        SourceKind::Component => tr!("Components", "Komponenten"),
        other => other.to_string(),
    }
}

/// Returns whether the user wants to choose a repository.
fn row(ui: &mut Ui, item: &mut Item, is_idle: bool, can_assign: bool) -> bool {
    ui.horizontal(|ui| {
        ui.set_min_height(ROW_HEIGHT);
        ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
        column(ui, NAME_WIDTH, |ui| {
            let name = if item.is_outdated() && !opens_other_program(item.entry.source) {
                let checkbox = Checkbox::new(&mut item.is_selected, item.entry.name.as_str());
                ui.add_enabled(is_idle, checkbox)
            } else {
                ui.add_space(24.0);
                ui.label(&item.entry.name)
            };
            // The same program can be installed in two places.
            if let Some(path) = &item.entry.path {
                name.on_hover_text(path.display().to_string());
            }
        });
        column(ui, VERSION_WIDTH, |ui| versions(ui, item));
        if !can_assign {
            state(ui, item);
            return false;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let response = ui.add(Button::new("GitHub …").small());
            response.widget_info(|| {
                let name = &item.entry.name;
                let label = tr!("{name}: Choose repository", "{name}: Repository wählen");
                egui::WidgetInfo::labeled(egui::Role::Button, true, label)
            });
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| state(ui, item));
            response.clicked()
        })
        .inner
    })
    .inner
}

fn column(ui: &mut Ui, width: f32, add_contents: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        vec2(width, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_min_width(width);
            ui.set_max_width(width);
            add_contents(ui);
        },
    );
}

fn versions(ui: &mut Ui, item: &Item) {
    let installed = item.entry.installed.as_deref().unwrap_or("–");
    match &item.entry.status {
        UpdateStatus::Outdated { latest, .. } => {
            let latest = latest
                .clone()
                .unwrap_or_else(|| tr!("newer version", "neuere Version"));
            ui.label(format!("{installed}  →  {latest}"));
        }
        _ => {
            ui.label(installed);
        }
    }
}

fn state(ui: &mut Ui, item: &Item) {
    let theme = ui.theme();
    let coloured = |ui: &mut Ui, text: &str, colour: Color32| {
        ui.add(Label::new(RichText::new(text).color(colour)).truncate())
            .on_hover_text(text);
    };
    match &item.state {
        ItemState::Waiting => {
            ui.weak(tr!("Waiting", "Wartet"));
        }
        ItemState::Running(None) => {
            ui.spinner();
            ui.label(tr!("In progress …", "Läuft …"));
        }
        ItemState::Running(Some(Step::Installing)) => {
            ui.spinner();
            ui.label(tr!("Installing …", "Wird installiert …"));
        }
        ItemState::Running(Some(Step::Verifying)) => {
            ui.spinner();
            ui.label(tr!("Verifying …", "Wird geprüft …"));
        }
        ItemState::Running(Some(Step::Downloading(progress))) => match progress.total {
            Some(total) => {
                #[expect(clippy::cast_precision_loss, reason = "only a rough display")]
                let share = progress.received as f32 / total.max(1) as f32;
                let text = tr!(
                    "{} of {} MB",
                    "{} von {} MB",
                    progress.received / MEBIBYTE,
                    total / MEBIBYTE
                );
                ui.add(ProgressBar::new(share).text(text).desired_width(180.0));
            }
            None => {
                ui.spinner();
                ui.label(tr!(
                    "{} MB loaded",
                    "{} MB geladen",
                    progress.received / MEBIBYTE
                ));
            }
        },
        ItemState::Done(text) => coloured(ui, text, style::success(theme)),
        ItemState::Unconfirmed(text) => coloured(ui, text, style::warning(theme)),
        ItemState::Failed(text) => coloured(ui, text, style::error(theme)),
        ItemState::Untouched => match &item.entry.status {
            UpdateStatus::Outdated { major: true, .. } => {
                coloured(
                    ui,
                    &tr!("New major version", "Neue Hauptversion"),
                    style::warning(theme),
                );
            }
            UpdateStatus::Outdated { .. } => {}
            UpdateStatus::UpToDate => {
                ui.weak(tr!("Up to date", "Aktuell"));
            }
            UpdateStatus::Unknown { reason } => {
                let reason = reason.to_string();
                ui.weak(&reason).on_hover_text(&reason);
            }
        },
    }
}

fn action_bar(ui: &mut Ui, model: &mut Model, actions: &mut Vec<Action>) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if let Activity::Working {
            done,
            total,
            is_stopping,
        } = model.activity
        {
            working_bar(ui, done, total, is_stopping, actions);
            return;
        }
        let count = model.selected().count();
        ui.label(tr!(
            "{count} selected in total",
            "Insgesamt {count} ausgewählt"
        ));
        let clear = Button::new(tr!("Clear selection", "Auswahl aufheben")).small();
        if count > 0 && ui.add_enabled(model.is_idle(), clear).clicked() {
            model.clear_selection();
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let can_start = count > 0 && model.is_idle();
            let install =
                Button::new(RichText::new(tr!("Install", "Installieren")).color(Color32::WHITE))
                    .fill(style::accent(ui.theme()));
            if ui.add_enabled(can_start, install).clicked() {
                model.asks_for_installation = true;
            }
            if ui
                .add_enabled(
                    can_start,
                    Button::new(tr!("Download only", "Nur herunterladen")),
                )
                .clicked()
            {
                actions.push(Action::Process(Mode::Download, selected_entries(model)));
            }
        });
    });
    ui.add_space(8.0);
}

fn working_bar(
    ui: &mut Ui,
    done: usize,
    total: usize,
    is_stopping: bool,
    actions: &mut Vec<Action>,
) {
    ui.spinner();
    if total == 0 {
        ui.label(tr!("Please wait …", "Bitte warten …"));
        return;
    }
    ui.label(tr!("{done} of {total} done", "{done} von {total} erledigt"));
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if is_stopping {
            ui.label(tr!(
                "Stops after the current update",
                "Hält nach dem laufenden Update an"
            ));
        } else if ui
            .button(tr!("Stop after this update", "Nach diesem Update anhalten"))
            .clicked()
        {
            actions.push(Action::Stop);
        }
    });
}

fn selected_entries(model: &Model) -> Vec<CheckEntry> {
    // In the order of the window, so that the user can follow.
    GROUPS
        .iter()
        .flat_map(|group| {
            model
                .selected()
                .filter(move |item| item.entry.source == *group)
        })
        .map(|item| item.entry.clone())
        .collect()
}

fn history(ui: &mut Ui, model: &mut Model, _: &mut Vec<Action>) {
    title_row(ui, &tr!("History", "Verlauf"), |_| {});
    ui.label(tr!(
        "What YaUMW has updated through winget. An old version can be restored as long as \
         winget still offers it.",
        "Was YaUMW über winget aktualisiert hat. Eine alte Version lässt sich zurückholen, \
         solange winget sie noch anbietet."
    ));
    ui.add_space(8.0);
    if model.history.is_empty() {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.label(tr!(
                "YaUMW has not updated anything yet.",
                "YaUMW hat noch nichts aktualisiert."
            ))
        });
        return;
    }
    let is_idle = model.is_idle();
    let mut wanted = None;
    ScrollArea::vertical().auto_shrink(false).show_rows(
        ui,
        ROW_HEIGHT,
        model.history.len(),
        |ui, rows| {
            for change in &model.history[rows] {
                if change_row(ui, change, is_idle) {
                    wanted = Some(change.clone());
                }
            }
        },
    );
    if wanted.is_some() {
        model.asks_for_restore = wanted;
    }
}

/// Returns whether the user wants to go back.
fn change_row(ui: &mut Ui, change: &Change, is_idle: bool) -> bool {
    let version = |version: &Option<String>| version.clone().unwrap_or_else(|| "–".to_owned());
    ui.horizontal(|ui| {
        ui.set_min_height(ROW_HEIGHT);
        ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
        column(ui, DATE_WIDTH, |ui| {
            let format = tr!("%Y-%m-%d %H:%M", "%d.%m.%Y %H:%M");
            let time = change.local_time();
            ui.weak(time.map_or_else(String::new, |time| time.format(&format).to_string()));
        });
        column(ui, NAME_WIDTH - 20.0, |ui| {
            ui.label(&change.name);
        });
        column(ui, VERSION_WIDTH, |ui| {
            let (from, to) = (version(&change.from), version(&change.to));
            ui.label(format!("{from}  →  {to}"));
        });
        let button = Button::new(tr!("Restore", "Zurückholen"));
        change.previous().is_some() && ui.add_enabled(is_idle, button).clicked()
    })
    .inner
}

fn settings(ui: &mut Ui, model: &Model, actions: &mut Vec<Action>) {
    title_row(ui, &tr!("Settings", "Einstellungen"), |_| {});
    // Long lists of folders may not fit into the window.
    ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| all_settings(ui, model, actions));
}

fn all_settings(ui: &mut Ui, model: &Model, actions: &mut Vec<Action>) {
    ui.label(RichText::new(tr!("Folder for downloads", "Ordner für Downloads")).strong());
    ui.label(model.download_folder.display().to_string());
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                !model.is_working(),
                Button::new(tr!("Change …", "Ändern …")),
            )
            .clicked()
        {
            actions.push(Action::ChooseFolder);
        }
        if ui.button(tr!("Open folder", "Ordner öffnen")).clicked() {
            actions.push(Action::Open(model.download_folder.clone().into()));
        }
    });
    ui.add_space(20.0);
    program_folders(ui, model, actions);
    ui.add_space(20.0);
    ui.label(RichText::new(tr!("Language", "Sprache")).strong());
    ui.horizontal(|ui| {
        let system = tr!("System ({})", "System ({})", model.system_language.name());
        let languages = Language::ALL.map(|language| (language.name().to_owned(), Some(language)));
        for (title, language) in std::iter::once((system, None)).chain(languages) {
            if choice(ui, model.settings.language == language, title) {
                actions.push(Action::SetLanguage(language));
            }
        }
    });
    ui.add_space(20.0);
    ui.label(RichText::new(tr!("Appearance", "Erscheinungsbild")).strong());
    ui.horizontal(|ui| {
        for (title, theme) in [
            (tr!("System", "System"), Theme::System),
            (tr!("Light", "Hell"), Theme::Light),
            (tr!("Dark", "Dunkel"), Theme::Dark),
        ] {
            if choice(ui, model.settings.theme == theme, title) {
                actions.push(Action::SetTheme(theme));
            }
        }
    });
    for service in Service::ALL {
        if model.has_games_from(service) {
            account(ui, model, service, actions);
        }
    }
}

fn program_folders(ui: &mut Ui, model: &Model, actions: &mut Vec<Action>) {
    let title = tr!(
        "More folders with programs",
        "Weitere Ordner mit Programmen"
    );
    ui.label(RichText::new(title).strong());
    ui.label(tr!(
        "For programs that were never installed, e.g. because you have only unpacked them. YaUMW \
         expects one folder per program inside of them.",
        "Für Programme ohne Installation, die du zum Beispiel nur entpackt hast. YaUMW erwartet \
         darin einen Ordner pro Programm."
    ));
    for folder in &model.settings.program_folders {
        let name = folder.display().to_string();
        ui.horizontal(|ui| {
            let button = Button::new(tr!("Remove", "Entfernen"));
            let response = ui.add_enabled(!model.is_working(), button);
            response.widget_info(|| {
                let label = tr!("Remove {name}", "{name} entfernen");
                egui::WidgetInfo::labeled(egui::Role::Button, true, label)
            });
            if response.clicked() {
                actions.push(Action::RemoveProgramFolder(folder.clone()));
            }
            ui.add(Label::new(&name).truncate());
        });
    }
    let add = Button::new(tr!("Add …", "Hinzufügen …"));
    if ui.add_enabled(!model.is_working(), add).clicked() {
        actions.push(Action::AddProgramFolder);
    }
    ui.add_space(4.0);
    checking_note(ui, model);
}

/// One of several options. Returns whether it was newly chosen.
fn choice(ui: &mut Ui, is_current: bool, title: String) -> bool {
    ui.radio(is_current, title).clicked() && !is_current
}

fn account(ui: &mut Ui, model: &Model, service: Service, actions: &mut Vec<Action>) {
    ui.add_space(20.0);
    ui.label(RichText::new(tr!("{service} account", "Konto bei {service}")).strong());
    let purpose = match service {
        Service::Gog => tr!(
            "Only needed to download games.",
            "Nur zum Herunterladen von Spielen nötig."
        ),
        Service::Epic => tr!(
            "Only needed to see which games have an update.",
            "Nur nötig, um zu sehen, für welche Spiele es Updates gibt."
        ),
    };
    ui.label(tr!(
        "{purpose} You sign in on the web page of {service}. YaUMW only stores a token in \
         the Credential Manager of Windows and never sees your password.",
        "{purpose} Du meldest dich auf der Webseite von {service} an. YaUMW speichert nur ein \
         Token in der Anmeldeinformationsverwaltung von Windows, dein Passwort sieht es nicht."
    ));
    ui.horizontal(|ui| {
        for (title, action) in [
            (tr!("Sign in …", "Anmelden …"), Action::SignIn(service)),
            (
                tr!("Check sign-in", "Anmeldung prüfen"),
                Action::VerifySignIn(service),
            ),
            (tr!("Sign out", "Abmelden"), Action::SignOut(service)),
        ] {
            if ui
                .add_enabled(model.is_idle(), Button::new(title))
                .clicked()
            {
                actions.push(action);
            }
        }
    });
}

fn log(ui: &mut Ui, model: &Model, actions: &mut Vec<Action>) {
    title_row(ui, &tr!("Log", "Protokoll"), |ui| {
        if ui
            .add_enabled(!model.log.is_empty(), Button::new(tr!("Copy", "Kopieren")))
            .clicked()
        {
            ui.copy_text(model.log.join("\n"));
        }
        if let Some(journal) = &model.journal
            && ui.button(tr!("Open file", "Datei öffnen")).clicked()
        {
            actions.push(Action::Open(journal.file().into()));
        }
    });
    if model.log.is_empty() {
        ui.label(tr!(
            "This is where YaUMW reports what it does during updates.",
            "Hier erscheint, was YaUMW bei Updates macht."
        ));
        return;
    }
    let height = ui.text_style_height(&egui::TextStyle::Monospace);
    ScrollArea::both()
        .auto_shrink(false)
        .stick_to_bottom(true)
        .show_rows(ui, height, model.log.len(), |ui, rows| {
            for line in &model.log[rows] {
                ui.add(Label::new(RichText::new(line).monospace()).extend());
            }
        });
}

fn dialogs(ui: &mut Ui, model: &mut Model, actions: &mut Vec<Action>) {
    if let Some(program) = model.close_question.clone() {
        let title = tr!("{program} is running", "{program} läuft gerade");
        let text = tr!(
            "The program has to close before it can be updated. You can save open \
             documents as usual.",
            "Zum Aktualisieren muss das Programm beendet werden. Ungesicherte Dokumente \
             kannst du dabei wie gewohnt sichern."
        );
        match dialog(
            ui,
            &title,
            &text,
            &tr!("Close program", "Beenden"),
            &tr!("Skip", "Überspringen"),
        ) {
            Some(answer) => actions.push(Action::AnswerClose(answer)),
            None => return,
        }
    }
    if model.asks_for_installation {
        let entries = selected_entries(model);
        let major = model.selected().filter(|item| item.is_major()).count();
        let mut text = tr!(
            "winget downloads the installers, compares them with the checksums in its catalog \
             and starts them. Windows may ask for your permission.",
            "winget lädt die Installer, vergleicht sie mit den Prüfsummen in seinem Katalog \
             und startet sie. Windows fragt dabei vielleicht nach deiner Erlaubnis."
        );
        if entries
            .iter()
            .any(|entry| entry.source == SourceKind::GitHub)
        {
            text += &tr!(
                "\n\nInstallers from GitHub are compared with the checksums there. Some of them \
                 open a window in which you have to continue.",
                "\n\nInstaller von GitHub werden mit den Prüfsummen dort verglichen. Manche öffnen \
                 ein Fenster, in dem du weitermachen musst."
            );
        }
        if major > 0 {
            text += &tr!(
                "\n\nThis includes new major versions ({major}). They may require a new \
                 license.",
                "\n\nDarunter sind neue Hauptversionen ({major}). Sie können eine neue \
                 Lizenz kosten."
            );
        }
        let title = match entries.len() {
            1 => tr!("Update {}?", "{} aktualisieren?", entries[0].name),
            count => tr!("Install {count} updates?", "{count} Updates installieren?"),
        };
        match dialog(
            ui,
            &title,
            &text,
            &tr!("Install now", "Jetzt installieren"),
            &tr!("Cancel", "Abbrechen"),
        ) {
            Some(true) => {
                model.asks_for_installation = false;
                actions.push(Action::Process(Mode::Install, entries));
            }
            Some(false) => model.asks_for_installation = false,
            None => {}
        }
    }
    if let Some(change) = model.asks_for_restore.clone() {
        let version = change.previous().unwrap_or("–");
        let title = tr!(
            "Restore {} {version}?",
            "{} {version} zurückholen?",
            change.name
        );
        let text = tr!(
            "winget installs the old version over the current one. If the newer version has \
             already converted your data, the old one may no longer be able to read it.",
            "winget installiert die alte Version über die jetzige. Hat die neuere Version \
             deine Daten schon umgestellt, kann die alte sie vielleicht nicht mehr lesen."
        );
        match dialog(
            ui,
            &title,
            &text,
            &tr!("Restore", "Zurückholen"),
            &tr!("Cancel", "Abbrechen"),
        ) {
            Some(true) => {
                model.asks_for_restore = None;
                actions.push(Action::Restore(change));
            }
            Some(false) => model.asks_for_restore = None,
            None => {}
        }
    }
    if let Some(question) = model.repository_question.take() {
        model.repository_question = repository_dialog(ui, question, actions);
    }
    if model.shows_about {
        about(ui, model);
    }
}

/// Returns the question as long as it is open.
fn repository_dialog(
    ui: &Ui,
    mut question: RepositoryQuestion,
    actions: &mut Vec<Action>,
) -> Option<RepositoryQuestion> {
    let program = question.program.clone();
    let title = tr!("{program} on GitHub", "{program} auf GitHub");
    let text = tr!(
        "YaUMW then looks for updates in the public releases of this repository and starts its \
         installers. Only enter repositories that you trust.",
        "YaUMW sucht dann in den öffentlichen Releases dieses Repositories nach Updates und \
         startet dessen Installer. Trage nur Repositories ein, denen du vertraust."
    );
    let is_open = modal(ui, &title, &text, |ui| {
        let input = TextEdit::singleline(&mut question.text)
            .hint_text(tr!("owner/name or address", "Besitzer/Name oder Adresse"))
            .desired_width(f32::INFINITY);
        let input = ui.add(input);
        if ui.memory(|memory| memory.focused().is_none()) {
            input.request_focus();
        }
        ui.add_space(14.0);
        let repository = github::parse_repository(&question.text);
        let is_pressed = |key| ui.input(|input| input.key_pressed(key));
        let is_confirmed = repository.is_some() && is_pressed(Key::Enter);
        let is_cancelled = is_pressed(Key::Escape);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let save = ui.add_enabled_ui(repository.is_some(), |ui| {
                primary_button(ui, &tr!("Save", "Speichern")).clicked()
            });
            if save.inner || is_confirmed {
                actions.push(Action::SetRepository(program.clone(), repository));
                return false;
            }
            let remove = tr!("Remove assignment", "Zuordnung entfernen");
            let is_closed = ui.button(tr!("Cancel", "Abbrechen")).clicked() || is_cancelled;
            if question.is_assigned && ui.button(remove).clicked() {
                actions.push(Action::SetRepository(program.clone(), None));
                return false;
            }
            !is_closed
        })
        .inner
    });
    is_open.then_some(question)
}

fn about(ui: &Ui, model: &mut Model) {
    let title = format!("YaUMW {}", env!("CARGO_PKG_VERSION"));
    let text = tr!(
        "Yet another Update Manager for Windows\n\nDeveloped by Sandro Schmidt and Claude \
         (Anthropic)\n© 2026 Sandro Schmidt",
        "Yet another Update Manager for Windows\n\nEntwickelt von Sandro Schmidt und Claude \
         (Anthropic)\n© 2026 Sandro Schmidt"
    );
    let close = tr!("Close", "Schließen");
    if message(ui, &title, &text, |ui| primary_button(ui, &close).clicked()) {
        model.shows_about = false;
    }
}

/// Returns the answer as soon as there is one. Escape means no.
fn dialog(ui: &Ui, title: &str, text: &str, yes: &str, no: &str) -> Option<bool> {
    message(ui, title, text, |ui| {
        if primary_button(ui, yes).clicked() {
            return Some(true);
        }
        let is_declined =
            ui.button(no).clicked() || ui.input(|input| input.key_pressed(Key::Escape));
        is_declined.then_some(false)
    })
}

fn message<T>(ui: &Ui, title: &str, text: &str, add_buttons: impl FnOnce(&mut Ui) -> T) -> T {
    modal(ui, title, text, |ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), add_buttons)
            .inner
    })
}

fn modal<T>(ui: &Ui, title: &str, text: &str, add_contents: impl FnOnce(&mut Ui) -> T) -> T {
    let frame = Frame::popup(ui.style()).inner_margin(DIALOG_MARGIN);
    Modal::new(Id::unique(("dialog", title)))
        .frame(frame)
        .show(ui.ctx(), |ui| {
            ui.set_width(DIALOG_WIDTH);
            ui.label(RichText::new(title).size(16.0).strong());
            ui.add_space(6.0);
            ui.label(text);
            ui.add_space(14.0);
            add_contents(ui)
        })
        .inner
}

fn primary_button(ui: &mut Ui, text: &str) -> Response {
    let text = RichText::new(text).color(Color32::WHITE);
    ui.add(Button::new(text).fill(style::accent(ui.theme())))
}
