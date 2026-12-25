//! Operates the window like a user.

use std::path::{Path, PathBuf};

use eframe::egui::{Key, Modifiers, Theme, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use yaumw_core::account::Service;
use yaumw_core::check::{CheckEntry, Reason, Report, SourceKind, UpdateStatus};
use yaumw_core::download::Progress;
use yaumw_core::history::Change;
use yaumw_core::i18n::{self, Language};
use yaumw_core::install::Step;
use yaumw_core::settings;

use super::model::tests::{checked_model, entry, outdated};
use super::model::{Action, Activity, Event, Mode, Model, Page};
use super::{style, view};

struct Scene {
    model: Model,
    actions: Vec<Action>,
}

fn window(model: Model, theme: Theme) -> Harness<'static, Scene> {
    let scene = Scene {
        model,
        actions: Vec::new(),
    };
    let mut is_styled = false;
    let mut harness = Harness::builder()
        .with_size([980.0, 700.0])
        .with_theme(theme)
        .build_ui_state(
            move |ui: &mut Ui, scene: &mut Scene| {
                if !is_styled {
                    style::apply(ui.ctx());
                    is_styled = true;
                }
                scene.actions.extend(view::show(ui, &mut scene.model));
            },
            scene,
        );
    harness.run_steps(4);
    harness
}

fn click(harness: &mut Harness<'_, Scene>, label: &str) {
    harness.get_by_label(label).click();
    harness.run_steps(4);
}

fn names(entries: &[CheckEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.name.as_str()).collect()
}

#[test]
fn installation_starts_only_after_confirmation() {
    let mut harness = window(checked_model(), Theme::Light);
    click(&mut harness, "Install");
    assert!(harness.state().actions.is_empty());
    click(&mut harness, "Cancel");
    assert!(harness.state().actions.is_empty());
    click(&mut harness, "Install");
    click(&mut harness, "Install now");
    let [Action::Process(Mode::Install, entries)] = harness.state().actions.as_slice() else {
        panic!("unexpected: {:?}", harness.state().actions);
    };
    assert_eq!(names(entries), ["VLC", ".NET Runtime"]);
}

#[test]
fn major_upgrade_is_mentioned_when_it_is_chosen() {
    let mut harness = window(checked_model(), Theme::Light);
    click(&mut harness, "WinRAR");
    click(&mut harness, "Install");
    let hint = harness.query_by_label_contains("new major versions (1)");
    assert!(hint.is_some());
}

#[test]
fn downloads_need_no_confirmation() {
    let mut harness = window(checked_model(), Theme::Light);
    click(&mut harness, "Download only");
    let [Action::Process(Mode::Download, entries)] = harness.state().actions.as_slice() else {
        panic!("unexpected: {:?}", harness.state().actions);
    };
    assert_eq!(names(entries), ["VLC", ".NET Runtime"]);
}

#[test]
fn whole_groups_can_be_selected() {
    let mut harness = window(checked_model(), Theme::Light);
    click(&mut harness, "Apps: Select All");
    assert_eq!(harness.state().model.selected().count(), 3);
    click(&mut harness, "Apps: Select None");
    assert_eq!(harness.state().model.selected().count(), 1);
}

#[test]
fn a_single_program_is_quickly_chosen() {
    let mut harness = window(checked_model(), Theme::Light);
    click(&mut harness, "Clear selection");
    assert_eq!(harness.state().model.selected().count(), 0);
    click(&mut harness, "VLC");
    click(&mut harness, "Install");
    assert!(harness.query_by_label("Update VLC?").is_some());
}

#[test]
fn nothing_can_be_started_twice() {
    let mut model = checked_model();
    model.activity = Activity::Checking;
    let mut harness = window(model, Theme::Light);
    click(&mut harness, "Install");
    click(&mut harness, "Check again");
    assert!(harness.state().actions.is_empty());
    assert!(!harness.state().model.asks_for_installation);
}

#[test]
fn question_about_running_programs_is_answered() {
    for (button, expected) in [("Close program", true), ("Skip", false)] {
        let mut model = checked_model();
        model.apply(Event::CloseQuestion("Docker".to_owned()));
        let mut harness = window(model, Theme::Light);
        click(&mut harness, button);
        let actions = &harness.state().actions;
        assert_eq!(actions.first(), Some(&Action::AnswerClose(expected)));
    }
}

#[test]
fn accounts_appear_for_those_who_have_games() {
    let is_offered = |mut model: Model, service: &str| {
        model.page = Page::Settings;
        let harness = window(model, Theme::Light);
        harness
            .query_by_label(&format!("{service} account"))
            .is_some()
    };
    for service in ["GOG", "Epic Games"] {
        assert!(!is_offered(checked_model(), service));
        assert!(is_offered(realistic_model(), service));
    }
    let mut model = realistic_model();
    model.page = Page::Settings;
    model
        .items
        .retain(|item| item.entry.source == SourceKind::Epic);
    let mut harness = window(model, Theme::Light);
    click(&mut harness, "Sign in …");
    assert_eq!(harness.state().actions, [Action::SignIn(Service::Epic)]);
}

#[test]
fn old_versions_are_restored_after_confirmation() {
    let mut model = realistic_model();
    model.page = Page::History;
    // Without a known version there is nothing to go back to.
    model.history = vec![change("Git", None), change("VLC", Some("3.0.23"))];
    let mut harness = window(model, Theme::Light);
    click(&mut harness, "Restore");
    assert!(harness.query_by_label("Restore VLC 3.0.23?").is_some());
    click(&mut harness, "Cancel");
    assert!(harness.state().actions.is_empty());
    click(&mut harness, "Restore");
    let buttons: Vec<_> = harness.get_all_by_label("Restore").collect();
    assert_eq!(buttons.len(), 2);
    buttons[1].click();
    drop(buttons);
    harness.run_steps(4);
    let expected = Action::Restore(change("VLC", Some("3.0.23")));
    assert_eq!(harness.state().actions, [expected]);
}

#[test]
fn menu_and_shortcuts_lead_to_the_same_place() {
    let mut harness = window(checked_model(), Theme::Light);
    click(&mut harness, "File");
    harness.get_by_label_contains("Exit").click();
    harness.run_steps(4);
    harness.key_press_modifiers(Modifiers::CTRL, Key::Q);
    harness.run_steps(4);
    assert_eq!(
        harness.state().actions,
        [Action::CloseWindow, Action::CloseWindow]
    );
    harness.key_press_modifiers(Modifiers::CTRL, Key::Num3);
    harness.run_steps(4);
    assert_eq!(harness.state().model.page, Page::History);
}

#[test]
fn shortcuts_do_not_bypass_questions_or_running_work() {
    let mut model = checked_model();
    model.asks_for_installation = true;
    let mut harness = window(model, Theme::Light);
    harness.key_press(Key::F5);
    harness.run_steps(4);
    assert!(harness.state().actions.is_empty());
    click(&mut harness, "Cancel");
    harness.state_mut().model.activity = Activity::Checking;
    harness.key_press(Key::F5);
    harness.run_steps(4);
    assert!(harness.state().actions.is_empty());
    harness.state_mut().model.activity = Activity::Idle;
    harness.key_press(Key::F5);
    harness.run_steps(4);
    assert_eq!(harness.state().actions, [Action::Check]);
}

#[test]
fn window_speaks_german() {
    i18n::override_on_this_thread(Some(Language::German));
    let mut harness = window(checked_model(), Theme::Light);
    click(&mut harness, "Installieren");
    let question = harness.query_by_label("2 Updates installieren?").is_some();
    click(&mut harness, "Abbrechen");
    let reasons = |harness: &mut Harness<'_, Scene>| {
        harness.state_mut().model.page = Page::Software;
        harness.run_steps(4);
        harness
            .query_by_label("Keine Update-Quelle bekannt")
            .is_some()
    };
    let german = reasons(&mut harness);
    i18n::override_on_this_thread(None);
    assert!(question && german);
    // Texts of an earlier check follow the language as well.
    harness.run_steps(2);
    assert!(harness.query_by_label("No update source known").is_some());
}

#[test]
fn language_and_theme_can_be_chosen() {
    let mut model = checked_model();
    model.page = Page::Settings;
    let mut harness = window(model, Theme::Light);
    for label in ["Deutsch", "Dark", "System (English)", "System"] {
        click(&mut harness, label);
    }
    // The defaults are chosen already, so clicking them changes nothing.
    assert_eq!(
        harness.state().actions,
        [
            Action::SetLanguage(Some(Language::German)),
            Action::SetTheme(settings::Theme::Dark)
        ]
    );
}

#[test]
fn folders_with_programs_are_managed_in_the_settings() {
    let mut model = checked_model();
    model.page = Page::Settings;
    model.settings.program_folders = vec![PathBuf::from("C:\\opt"), PathBuf::from("D:\\Tools")];
    let mut harness = window(model, Theme::Light);
    click(&mut harness, "Add …");
    click(&mut harness, "Remove D:\\Tools");
    assert_eq!(
        harness.state().actions,
        [
            Action::AddProgramFolder,
            Action::RemoveProgramFolder(PathBuf::from("D:\\Tools"))
        ]
    );
}

#[test]
fn folders_can_be_changed_while_the_last_change_is_checked() {
    let scene = |activity| {
        let mut model = checked_model();
        model.page = Page::Settings;
        model.settings.program_folders = vec![PathBuf::from("C:\\opt")];
        model.activity = activity;
        let mut harness = window(model, Theme::Light);
        click(&mut harness, "Remove C:\\opt");
        click(&mut harness, "Add …");
        let is_explained = harness
            .query_by_label("Checking installed software …")
            .is_some();
        (harness.state().actions.len(), is_explained)
    };
    assert_eq!(scene(Activity::Checking), (2, true));
    let working = Activity::Working {
        done: 0,
        total: 1,
        is_stopping: false,
    };
    assert_eq!(scene(working), (0, false));
}

#[test]
fn programs_without_a_source_can_get_a_repository() {
    let mut model = checked_model();
    model.page = Page::Software;
    let mut harness = window(model, Theme::Light);
    // winget takes care of this one.
    assert!(harness.query_by_label("VLC: Choose repository").is_none());
    click(&mut harness, "Brave: Choose repository");
    assert!(harness.query_by_label("Remove assignment").is_none());
    // Nothing can be saved before there is a repository.
    click(&mut harness, "Save");
    assert!(harness.state().actions.is_empty());
    let question = harness.state_mut().model.repository_question.as_mut();
    question.unwrap().text = "https://github.com/brave/brave-browser".to_owned();
    harness.run_steps(4);
    click(&mut harness, "Save");
    let expected = Some("brave/brave-browser".to_owned());
    assert_eq!(
        harness.state().actions,
        [Action::SetRepository("Brave".to_owned(), expected)]
    );
    assert!(harness.state().model.repository_question.is_none());
}

#[test]
fn an_assignment_can_be_removed() {
    let mut model = checked_model();
    model.page = Page::Software;
    model
        .settings
        .github
        .insert("Brave".to_owned(), "a/b".to_owned());
    let mut harness = window(model, Theme::Light);
    click(&mut harness, "Brave: Choose repository");
    click(&mut harness, "Remove assignment");
    assert_eq!(
        harness.state().actions,
        [Action::SetRepository("Brave".to_owned(), None)]
    );
}

/// Renders pictures for a look at the design:
/// `YAUMW_SCREENSHOTS=<folder> cargo test -- --ignored screenshots`
#[test]
#[ignore = "only needed to look at the design"]
fn screenshots() {
    let folder = PathBuf::from(std::env::var("YAUMW_SCREENSHOTS").unwrap());
    let save = |name: &str, model: Model, theme: Theme| {
        let image = window(model, theme).render().unwrap();
        image.save(folder.join(name)).unwrap();
    };
    save("updates.png", busy_model(), Theme::Light);
    save("updates-dark.png", realistic_model(), Theme::Dark);
    let mut model = realistic_model();
    model.page = Page::Software;
    save("software.png", model, Theme::Light);
    let mut model = realistic_model();
    model.asks_for_installation = true;
    model.items[7].is_selected = true;
    save("dialog.png", model, Theme::Light);
    let mut model = realistic_model();
    model.page = Page::Settings;
    model.download_folder = Path::new("C:\\Users\\example\\Downloads\\YaUMW").to_owned();
    model.settings.program_folders = vec![PathBuf::from("C:\\opt"), PathBuf::from("D:\\Tools")];
    save("settings.png", model, Theme::Light);
    let mut model = realistic_model();
    model.page = Page::History;
    model.history = vec![
        change("HandBrake", Some("1.11.2")),
        change("Ubisoft Connect", Some("< 175.4")),
        change("7-Zip", Some("25.01")),
    ];
    save("history.png", model, Theme::Light);
    let mut model = realistic_model();
    model.page = Page::Software;
    model.search = "a".to_owned();
    save("github-rows.png", model, Theme::Light);
    let mut model = realistic_model();
    model.page = Page::Software;
    model
        .settings
        .github
        .insert("Brave".to_owned(), "a/b".to_owned());
    model.ask_for_repository("Brave");
    save("github.png", model, Theme::Light);
    let mut model = realistic_model();
    model.page = Page::Log;
    model.log = vec![
        "2026-12-24 10:26:03  === YaUMW 0.99.2, Windows 26300.1 AMD64, App Installer 1.30.320.0, Microsoft Store 22611.1401.10.0".to_owned(),
        "2026-12-24 10:26:09  206 programs checked, 24 with an update".to_owned(),
        "2026-12-24 10:27:40  --- VLC media player".to_owned(),
        "2026-12-24 10:28:12  VLC media player: Installed and verified".to_owned(),
    ];
    save("log.png", model, Theme::Light);
    let mut model = realistic_model();
    model.shows_about = true;
    save("about.png", model, Theme::Dark);
}

fn change(name: &str, from: Option<&str>) -> Change {
    Change {
        name: name.to_owned(),
        package: name.to_owned(),
        path: None,
        from: from.map(str::to_owned),
        to: Some("3.0.24".to_owned()),
        time: 1_798_000_000,
    }
}

fn realistic_model() -> Model {
    let app = |name, latest, major| entry(name, SourceKind::Winget, outdated(latest, major));
    let newer = || UpdateStatus::Outdated {
        latest: None,
        major: false,
    };
    let entries = vec![
        app("7-Zip", "26.00", false),
        app("Firefox", "146.0.1", false),
        app("GIMP", "3.2.0", false),
        app("HandBrake", "1.12.0", false),
        app("KeePassXC", "2.8.0", false),
        app("Notepad++", "8.9", false),
        app("VLC media player", "3.0.24", false),
        app("WinRAR", "8.0", true),
        entry("RustDesk", SourceKind::GitHub, outdated("1.5.5", false)),
        entry("Git", SourceKind::Winget, UpdateStatus::UpToDate),
        entry("Windows Calculator", SourceKind::Store, newer()),
        entry(
            "Half-Life 2",
            SourceKind::Steam,
            outdated("Build 27243501", false),
        ),
        entry(
            "Portal 2",
            SourceKind::Steam,
            outdated("Build 27228183", false),
        ),
        entry("Control", SourceKind::Epic, outdated("1.34", false)),
        entry(
            "Indiana Jones® and the Last Crusade™ with a long name",
            SourceKind::Gog,
            UpdateStatus::UpToDate,
        ),
        entry(
            "Anno 1800",
            SourceKind::Ubisoft,
            UpdateStatus::unknown(Reason::UpdatedByLauncher),
        ),
        entry(
            "Microsoft .NET Runtime 10.0",
            SourceKind::Component,
            outdated("10.0.16", false),
        ),
        entry(
            "Brave",
            SourceKind::None,
            UpdateStatus::unknown(Reason::NoSource),
        ),
    ];
    let mut model = Model::default();
    let report = Report {
        entries,
        warnings: Vec::new(),
    };
    model.apply(Event::Checked(report));
    model
}

fn busy_model() -> Model {
    let mut model = realistic_model();
    let entries: Vec<CheckEntry> = model.selected().map(|item| item.entry.clone()).collect();
    model.start(&entries);
    let done = yaumw_core::install::InstallOutcome::Installed {
        version: Some("26.00".to_owned()),
        hint: None,
    };
    let success = super::model::Success::Installed(done);
    model.apply(Event::Finished(entries[0].clone(), Ok(success)));
    let error = "Firefox is still running".to_owned();
    model.apply(Event::Finished(entries[1].clone(), Err(error)));
    let progress = Progress {
        received: 31 << 20,
        total: Some(49 << 20),
    };
    let hint = "The installer reports success, but Windows still shows version 1.0".to_owned();
    let unconfirmed = yaumw_core::install::InstallOutcome::Unconfirmed { hint };
    let result = Ok(super::model::Success::Installed(unconfirmed));
    model.apply(Event::Finished(entries[2].clone(), result));
    model.apply(Event::Step(entries[3].clone(), Step::Verifying));
    model.apply(Event::Step(entries[4].clone(), Step::Downloading(progress)));
    model
}
