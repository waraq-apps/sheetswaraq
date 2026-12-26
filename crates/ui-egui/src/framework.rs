//! The waraq-ui runtime, hosted from SheetsWaraq's own eframe `App` (waraq-libs docs/waraq-framework.md, section 2.2).
//! The desktop app calls [`install`] once, [`SheetApp::before_input`] in `raw_input_hook`, [`SheetApp::close_path`]
//! last in `logic`, and [`before_ui`] first in `ui`; the browser build and tests install with [`install_headless`].
//! The framework dialogs run on [`SheetApp::framework_dialogs`] after SheetsWaraq's own UI.
//!
//! The runtime takes Escape, Tab and the clipboard events for the whole window unless one of SheetsWaraq's own egui
//! widgets has the keyboard. The window's Escape is read with [`escape_pressed`] and taken with [`consume_escape`];
//! the grid is declared to the runtime with [`host_canvas`], which keeps Tab, the edit chords and the clipboard
//! events in egui's input for SheetsWaraq's shortcuts. A grid that holds egui focus keeps Escape and the clipboard
//! events in egui as one of SheetsWaraq's own widgets does.

use std::sync::{Arc, OnceLock};

use waraq_host::target::ShellInfo;
use waraq_host::{AppInfo, Host};
use waraq_keymap::Overrides;
use waraq_ui::fonts::{I18nScripts, SystemFonts, UiFonts};
use waraq_ui::runtime::commands::{CommandInput, CommandSet as _, QuitCommand};
use waraq_ui::runtime::env::{Direction, RootEnv, Scale};
use waraq_ui::runtime::focus::{EditSet, KeepKeys, KeyUse};
use waraq_ui::runtime::frame::{FrameInput, FrameOutput};
use waraq_ui::runtime::keys::{Intent, with_window_intents};
use waraq_ui::shell::embed;
use waraq_window::system::WindowSystem;

use crate::SheetApp;

/// Each pass of the root window, first in `App::ui`: hands the runtime the native window it answers the hit test of
/// (Windows) and fits the window to its monitor once.
#[cfg(not(target_arch = "wasm32"))]
pub use waraq_ui::shell::embed::before_ui;

/// The id every OS window of the app carries, as the main window's builder sets it.
const APP_ID: &str = "com.waraqapps.sheetswaraq";

/// The scripts of the interface languages, for the font stack.
static SCRIPTS: I18nScripts = I18nScripts;

/// The runtime's first font stack: egui's bundled faces and no installed system fonts. SheetsWaraq's own definitions
/// ([`SheetApp::setup_context_for_language`]) replace it before anything is drawn.
fn ui_fonts() -> UiFonts<'static> {
    UiFonts::new(&SCRIPTS).system_fonts(SystemFonts::Off)
}

thread_local! {
    /// The links the shared components asked to open, for [`SheetApp::before_input`] to hand to `Services::open_url`.
    static LINKS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Whether the pass that made the requests now being run took control-channel input.
    static SYNTHETIC_PASS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The runtime's link opener (since waraq-libs v1.0.38 a `Link` opens through it, not through an egui command): a
/// link opened by control-channel input opens no browser; any other goes to SheetsWaraq's own opener.
fn open_link(url: &str) -> Result<(), String> {
    if SYNTHETIC_PASS.with(std::cell::Cell::get) {
        return Err("control-channel input cannot open a browser".into());
    }
    LINKS.with(|links| links.borrow_mut().push(url.to_owned()));
    Ok(())
}

fn install_with(ctx: &egui::Context, shell: ShellInfo, windows: Arc<dyn WindowSystem>) -> Result<(), String> {
    let spec = waraq_ui::InstallSpec::new(shell, windows).app_id(APP_ID).open_links(open_link);
    embed::install(ctx, spec, &ui_fonts()).map(drop).map_err(|error| format!("the UI runtime could not be installed: {error}"))
}

/// Installs the runtime on the desktop window's context, once, before the first pass. SheetsWaraq draws its own title
/// bar (and, where the desktop leaves the frame to the app, its own window buttons), so no frame decision is handed
/// over and the runtime answers no hit test of the window.
#[cfg(not(target_arch = "wasm32"))]
pub fn install(ctx: &egui::Context) -> Result<(), String> {
    let shell = ShellInfo::default().backend(waraq_host::target::Backend::from_env());
    install_with(ctx, shell, Arc::new(waraq_window::system::SystemWindows))
}

/// Installs the runtime on a context with no native window of its own: the browser build's canvas and test windows.
pub fn install_headless(ctx: &egui::Context) {
    if let Err(error) = install_with(ctx, ShellInfo::default(), Arc::new(waraq_window::system::NoWindows)) {
        log::warn!("{error}");
    }
}

/// Who SheetsWaraq is to the framework's dialogs (the update dialogs show its name and icon).
pub(crate) fn host() -> Arc<Host> {
    host_named(false)
}

/// The same, naming the app «جداول ورق» when the interface is Arabic.
pub(crate) fn host_named(arabic: bool) -> Arc<Host> {
    Arc::new(
        Host::builder(AppInfo { id: "sheetswaraq", name: if arabic { "جداول ورق" } else { "SheetsWaraq" }, version: env!("CARGO_PKG_VERSION") })
            .icon_png(include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/com.waraqapps.sheetswaraq.png"))
            .build(),
    )
}

/// SheetsWaraq quits through its own Quit (the macOS app menu, the last window closing, an update's restart), which
/// asks about every unsaved workbook in its window, and Ctrl+Q is no quit key on Windows and Linux (Excel's Quick
/// Analysis), so the framework's `window.quit` is unbound. Overrides are keyed by command id, which the command set
/// gives.
fn command_overrides() -> Arc<Overrides> {
    static OVERRIDES: OnceLock<Arc<Overrides>> = OnceLock::new();
    OVERRIDES
        .get_or_init(|| {
            let mut overrides = Overrides::new();
            overrides.insert(QuitCommand::Quit.id(), Vec::new());
            Arc::new(overrides)
        })
        .clone()
}

impl SheetApp {
    /// The framework's part of `App::raw_input_hook`, once per frame before the first pass: takes what the runtime
    /// gathered since the last frame and gives the coming passes the root values (theme mode, interface scale).
    pub fn before_input(&mut self, ctx: &egui::Context) {
        embed::before_input(ctx, |output| self.frame_input(output));
        // The links the last pass asked for, opened by the runtime above through `open_link`.
        for url in LINKS.with(|links| std::mem::take(&mut *links.borrow_mut())) {
            if let Some(open) = &self.services.open_url {
                open(&url);
            }
        }
    }

    /// The root values of this frame. SheetsWaraq registers no commands with the runtime (it unbinds the framework's
    /// quit, [`command_overrides`]) and lets it toggle no chrome, so the output carries nothing it acts on. The
    /// interface scale is the Interface Size preference: the runtime is the one writer of egui's zoom factor.
    fn frame_input(&mut self, _output: FrameOutput) -> FrameInput {
        let mode = if self.effective_dark { waraq_theme::Mode::Dark } else { waraq_theme::Mode::Light };
        // The shared components (menus, galleries, dialogs) read the reading direction from here: Arabic mirrors them.
        let direction = if self.ui.language == crate::i18n::Language::Ar { Direction::Rtl } else { Direction::Ltr };
        let mut root = RootEnv::new().mode(mode).direction(direction).scale(Scale::new(self.ui.zoom_factor()));
        // SheetsWaraq's rule for every text field, the framework's ones included (the print page's Copies): Escape
        // leaves the field, and only the next Escape reaches the view (it closes File).
        root.escape_leaves_fields = true;
        FrameInput::new(root).commands(CommandInput::new().overrides(command_overrides())).host(Arc::clone(&self.framework_host))
    }

    /// The framework's part of `App::logic`, last, after SheetsWaraq's own logic and the native windows': the root
    /// window's close path, decided by [`SheetApp::close_decision`].
    pub fn close_path(&mut self, ctx: &egui::Context) {
        embed::logic(ctx, || self.close_decision(ctx));
    }

    /// The framework dialogs open on [`SheetApp::framework_dialogs`], once per frame after SheetsWaraq's own UI.
    pub(crate) fn run_framework_dialogs(&mut self, ui: &mut egui::Ui) {
        self.framework_dialogs.run(ui);
        // The links this pass asked for open at the next `before_input`; remember whose input they came from.
        SYNTHETIC_PASS.with(|pass| pass.set(self.synthetic_pending));
    }
}


/// Declares the grid `id`, drawn in this pass, as the window's document canvas. Tab, the edit chords and the
/// clipboard events stay in egui's input for SheetsWaraq's shortcuts, as do the arrows, Enter and the page keys.
pub(crate) fn host_canvas(ctx: &egui::Context, id: egui::Id) {
    const KEYS: KeyUse = KeyUse::CANVAS.with_keep(KeepKeys::Tab).with_edits(EditSet::ALL);
    waraq_ui::runtime::focus::host_canvas(ctx, id, KEYS);
}

/// Whether Escape was pressed in this pass: from egui while one of SheetsWaraq's own widgets or popups has the
/// keyboard, otherwise the window's cancel, which the runtime routes to no component. Leaves it for later readers.
pub(crate) fn escape_pressed(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.key_pressed(egui::Key::Escape)) || window_cancel(ctx, false)
}

/// Takes a plain Escape pressed in this pass, from egui or as the window's cancel: no later reader sees it.
pub(crate) fn consume_escape(ctx: &egui::Context) -> bool {
    ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) || take_window_cancel(ctx)
}

/// Takes the window's cancel (an Escape while nothing has framework focus) when it is there: no later reader sees it.
pub(crate) fn take_window_cancel(ctx: &egui::Context) -> bool {
    window_cancel(ctx, true)
}

/// Whether the window's cancel is there and untaken; `take` takes it.
fn window_cancel(ctx: &egui::Context, take: bool) -> bool {
    let mut pending = false;
    with_window_intents(ctx, false, |intents| {
        pending = if take { intents.take(Intent::Cancel) } else { intents.untaken(&Intent::Cancel) };
        take && pending
    });
    pending
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use waraq_ui::dialog::StartupStage;
    use waraq_update::{release::Release, stack_dialogs::UpdatePromptDialog};
    use egui_kittest::kittest::Queryable as _;

    use super::*;

    #[test]
    fn startup_release_notes_open_through_the_host() {
        const RELEASE_URL: &str = "https://github.com/waraq-apps/sheetswaraq/releases/tag/v0.20.0";

        let opened = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&opened);
        let services = crate::Services { open_url: Some(Box::new(move |url| sink.borrow_mut().push(url.to_owned()))), ..Default::default() };
        let mut app = SheetApp::new(sheetswaraq_engine::Session::new(), services);
        let release = Release { tag: "v0.20.0".into(), html_url: RELEASE_URL.into(), ..Default::default() };
        app.framework_dialogs.enqueue(StartupStage::Update, UpdatePromptDialog::new(release, "0.19.1", false));
        let ctx = egui::Context::default();
        install_headless(&ctx);
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(800.0, 600.0))
            .with_context(ctx)
            .build_ui_state(|ui, app: &mut SheetApp| app.run_framework_dialogs(ui), app);
        // As the desktop app runs a frame: the runtime's frame input (which runs the links the last pass asked
        // for), then the pass.
        let frames = |harness: &mut egui_kittest::Harness<'_, SheetApp>, n: usize| {
            for _ in 0..n {
                let ctx = harness.ctx.clone();
                harness.state_mut().before_input(&ctx);
                harness.step();
            }
        };
        frames(&mut harness, 4);
        assert!(opened.borrow().is_empty());

        harness.state_mut().synthetic_pending = true;
        harness.get_by_label("What's New").click();
        frames(&mut harness, 1);
        harness.state_mut().synthetic_pending = false;
        frames(&mut harness, 3);
        assert!(opened.borrow().is_empty(), "control-channel input cannot open a browser");

        harness.get_by_label("What's New").click();
        frames(&mut harness, 4);
        assert_eq!(opened.borrow().as_slice(), [RELEASE_URL], "the link opens once, through SheetsWaraq's opener");
        assert!(harness.state().framework_dialogs.is_open::<UpdatePromptDialog>());
    }

}
