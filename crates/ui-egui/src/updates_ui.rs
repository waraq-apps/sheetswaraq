//! Help ▸ Check for Updates… and its dialog. The flow is `waraq_update::updater::Updater`, which asks
//! waraqapps.com (with the Hub's identity, through `waraq-update-notice`) instead of GitHub; its
//! dialogs run on the app's [`DialogHost`](waraq_ui::dialog::DialogHost). The check at start-up is the
//! in-app update bar's (`waraq_update_notice::ui::UpdateBar`, drawn by the app): the updater runs no check
//! of its own at start. Updates are installed by Waraq Hub.

use waraq_ui::dialog::DialogResult;
use waraq_update::stack_dialogs::{CheckChoice, UpdateCheckDialog};
use waraq_update::updater::{Action, Status, Updater};

use crate::SheetApp;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub(crate) struct Runtime {
    updater: Updater,
    /// The start was announced; `tick` reads what the last self-update came to (no check: that is the bar's).
    startup: bool,
    /// Help ▸ Check for Updates… was chosen; the next `tick` starts it.
    manual: bool,
    /// Whether the updater was built with the Arabic app name.
    arabic: bool,
}

impl Default for Runtime {
    fn default() -> Self {
        Self { updater: Updater::new(&crate::UPDATE_APP, VERSION).with_source(site_check()), startup: false, manual: false, arabic: false }
    }
}

/// The settings the site check and the Hub link use (the same ones as the update bar's).
fn site_config() -> waraq_update_notice::Config {
    waraq_update_notice::Config::new("sheets", VERSION)
}

/// Help ▸ Check for Updates… asks waraqapps.com now (the bar's daily rule does not hold it back) and gets
/// what the Hub would install. The release has no files: the program never downloads the site's files
/// itself; its page is the site's, which [`open_url`] opens through the Hub.
fn site_check() -> waraq_update::updater::CheckSource {
    let cfg = site_config();
    std::sync::Arc::new(move || {
        let found = waraq_update_notice::ask_now(&cfg).map_err(waraq_update::CheckError::Failed)?;
        Ok(found.map(|u| waraq_update::Release {
            tag: format!("v{}", u.version),
            version: waraq_update::parse_version(&u.version),
            name: format!("SheetsWaraq {}", u.version),
            html_url: waraq_update_notice::update_page(&cfg),
            notes: u.notes,
            ..Default::default()
        }))
    })
}

/// Ask for a check; the next frame's `tick` starts it. A manual one reports every outcome.
pub(crate) fn start(app: &mut SheetApp, manual: bool) {
    // The prompt names the app: in Arabic that is «جداول ورق».
    let arabic = app.ui.language == crate::i18n::Language::Ar;
    if app.updates_rt.arabic != arabic && matches!(app.updates_rt.updater.status(), Status::Idle) {
        app.updates_rt.arabic = arabic;
        app.updates_rt.updater = Updater::new(if arabic { &crate::UPDATE_APP_AR } else { &crate::UPDATE_APP }, VERSION).with_source(site_check());
    }
    // With the Waraq Hub installed, a check the user asked for is the Hub's: the update bar shows it.
    if manual && site_config().hub_installed() {
        app.hub_check_requested = true;
        return;
    }
    // The check at start is the update bar's: only Help ▸ Check for Updates… runs the updater.
    if manual {
        app.updates_rt.manual = true;
    } else {
        app.updates_rt.startup = true;
    }
}

pub(crate) fn tick(app: &mut SheetApp, ctx: &egui::Context) {
    let rt = &mut app.updates_rt;
    if std::mem::take(&mut rt.manual) {
        rt.updater.check_now();
    } else if std::mem::take(&mut rt.startup) {
        // What the last self-update came to (the result window shows it); no network.
        rt.updater.read_last_update();
    }
    rt.updater.tick(ctx);
}

/// Starts the helper of a ready update; it installs once the process has exited.
pub(crate) fn start_pending_update(app: &mut SheetApp) {
    app.updates_rt.updater.start_pending_update();
}

/// Whether the check result window shows: for every status but idle (a requested check, and the
/// first start after an update, which reports that it installed or why it failed), and never
/// over the startup prompt.
fn result_window_shows(status: &Status, prompt_open: bool) -> bool {
    !prompt_open && !matches!(status, Status::Idle)
}

/// One frame of the update flow, before the dialog host runs: answers the result dialog closed in
/// the last pass, drives the startup prompt, and keeps the result dialog open and current while the
/// updater has something to report.
pub(crate) fn show(app: &mut SheetApp, ctx: &egui::Context) {
    // The close for a ready update waits until no workbook holds unsaved work.
    let clean = !app.session.documents().iter().any(|d| d.is_dirty());
    // Answered before the dialog is kept open below, so a dismissed outcome does not open again at once.
    match app.framework_dialogs.take::<UpdateCheckDialog>() {
        Some(DialogResult::Ok(CheckChoice::CheckNow | CheckChoice::CheckAgain)) => app.updates_rt.manual = true,
        // The next `run` asks the window to close once nothing is unsaved.
        Some(DialogResult::Ok(CheckChoice::RestartToUpdate)) => app.updates_rt.updater.restart_to_update(),
        Some(DialogResult::Ok(CheckChoice::Update)) => {
            app.updates_rt.updater.request_install(clean);
        }
        Some(DialogResult::Ok(CheckChoice::Download)) => download(app, ctx),
        // Closing the dialog dismisses the outcome it showed.
        Some(_) => app.updates_rt.updater.dismiss_status(),
        None => {}
    }
    match app.updates_rt.updater.run(&mut app.framework_dialogs, clean) {
        Action::OpenUrl(url) => open_url(app, &url),
        // Quit closes every workbook window. The install helper starts once the app exits.
        Action::Close => app.request_quit(ctx),
        _ => {}
    }
    let updater = &app.updates_rt.updater;
    let shows = result_window_shows(updater.status(), updater.prompt_open());
    let (status, installing, message) = (updater.status().clone(), updater.is_installing(), updater.status_message());
    let dialogs = &mut app.framework_dialogs;
    if shows && !dialogs.is_open::<UpdateCheckDialog>() {
        dialogs.open(UpdateCheckDialog::new(VERSION));
    } else if !shows && dialogs.is_open::<UpdateCheckDialog>() {
        dialogs.cancel::<UpdateCheckDialog>(ctx);
    }
    if let Some(dialog) = dialogs.get_mut::<UpdateCheckDialog>() {
        dialog.set_status(status);
        dialog.set_installing(installing);
        dialog.set_message(message);
    }
}

/// The result window's Download. With the Waraq Hub installed nothing is opened: a downloaded update is
/// installed by restarting, and one still on its way is announced. Without it, the Hub's download page.
fn download(app: &mut SheetApp, ctx: &egui::Context) {
    let cfg = site_config();
    if !cfg.hub_installed() {
        open_url(app, &waraq_update_notice::download_page(&cfg));
    } else if waraq_update_notice::staged_update(&cfg).is_some() {
        app.restart_for_update = true;
        app.request_quit(ctx);
    } else {
        app.message = Some((
            "SheetsWaraq".into(),
            "The Waraq Hub is downloading the update. A restart button appears here when it is ready.".into(),
        ));
    }
}

/// Opens `url`; the site's update page opens the Hub instead, which installs the update.
fn open_url(app: &SheetApp, url: &str) {
    if waraq_update_notice::open_update(&site_config(), url) {
        return;
    }
    if let Some(open) = &app.services.open_url {
        open(url);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_window_shows_every_status_but_idle() {
        let shown = [
            Status::Checking,
            Status::UpToDate,
            Status::Failed("no network".into()),
            Status::Installing,
            Status::Ready,
            Status::Managed,
            Status::Updated("0.2.0".into()),
            Status::InstallFailed("disk full".into()),
        ];
        for status in &shown {
            assert!(result_window_shows(status, false), "{status:?}");
            assert!(!result_window_shows(status, true), "{status:?} over the prompt");
        }
        assert!(!result_window_shows(&Status::Idle, false));
    }
}
