//! The Day showcase (DESIGN.md Appendix A): every implemented piece behind a native navigation
//! host (docs/navigation.md): stack presentation on mobile, sidebar + detail split on desktop.
//!
//! This crate root wires the navigation together in [`root`] and owns the app-wide lifecycle
//! plumbing; each navigation destination lives in its own module under [`pages`], and reusable
//! pieces shared by several pages live in [`widgets`].

use day::prelude::*;

mod commands;
mod composition;
mod gallery;
mod pages;
mod palette;
pub(crate) mod support;
mod tls;
mod widgets;

use crate::pages::*;
use crate::tls::PREFS;

day::reactive::tls_root! {
    shared: crate::tls::TlsGroupSlots,
}

// The mobile / embedded entry point (DESIGN.md §17.4): the iOS and macOS Runners bind `day_main`,
// DayBridge binds the `Java_…` natives, the HarmonyOS ArkTS host binds `day_arkui_start`, and the
// web host page binds `day_dom_main`. One macro expands to all of them, and to nothing at all on a
// plain cargo desktop build, where src/main.rs is the entry instead.
day::day_start!(options: window(), root);

/// The window every entry point opens (docs/windows.md): the generated options carry the locale
/// catalog, the localized title and the version. The size is a desktop default (the sidebar +
/// detail split wants room; mobile fills the screen), and the App menu / About show "Showcase",
/// not the toolkit-tagged window title.
pub fn window() -> day::WindowOptions {
    res::window_options()
        .size(1000.0, 720.0)
        .min_size(640.0, 480.0)
        .app_name("Showcase")
}

/// Typed constants for the files under `resource/`, generated at build time by `day-build` (§18.5):
/// `res::images::<stem>`, `res::assets::<file>`, `res::fonts::<family>`. The showcase references its
/// bundled resources through these, so a renamed/removed file is a compile error, not a runtime miss.
pub mod res {
    include!(concat!(env!("OUT_DIR"), "/day_resources.rs"));
}

/// Typed constructors for the SwiftUI views exported by the `swiftui/` package (docs/swiftui.md),
/// generated at build time by `day-build` from the `[package.metadata.day.ios/macos]` declaration:
/// `crate::swiftui::BenchGridsView(…)` mirrors `public struct BenchGridsView`'s init exactly, so a
/// renamed view or a changed parameter is a compile error here, not a runtime miss there.
pub mod swiftui {
    include!(concat!(env!("OUT_DIR"), "/day_swiftui.rs"));
}

pub(crate) fn lifecycle_log() -> Signal<String> {
    LifecycleLog::app().0
}

/// Everything a single window owns (docs/state.md): which page it is on, and the per-page
/// editor state that belongs to a view rather than to the app.
///
/// The showcase keeps two tiers. App-wide (`Ambient::app`) are the things one process has one
/// of: the lifecycle and menu logs, the SQLite container behind the Query page, the model
/// store, and the persisted preferences (starred pages, Day's appearance). Per-window are
/// the ones a second window should get its own of: the sidebar selection, the scripting buffer,
/// the toolbar demo's controls, the benchmark's parameters and the webview's fields.
#[derive(Clone, Copy)]
pub(crate) struct Scene {
    /// The sidebar's selection: the app's routing signal, hoisted so every surface can read
    /// it reactively (see `commands::section`).
    pub(crate) section: Signal<Option<crate::Section>>,
    /// The Scripting page's working buffer, its saved baseline, and the file it came from.
    pub(crate) script_buf: Signal<String>,
    pub(crate) script_baseline: Signal<String>,
    pub(crate) script_file: Signal<Option<String>>,
    /// The Benchmark page's `(scale, count)` parameters.
    pub(crate) bench: (Signal<f64>, Signal<f64>),
    /// The WebView page's `(url, script, result)`, its selected tab, and the embedded tab's
    /// status.
    pub(crate) web: (Signal<String>, Signal<String>, Signal<String>),
    pub(crate) web_tab: Signal<crate::pages::WebTab>,
    pub(crate) web_embed_status: Signal<(u8, String)>,
    /// The app-level Back demo stays visible when phone navigation returns to the section list.
    pub(crate) back_pending: Signal<i64>,
    pub(crate) back_handled: Signal<i64>,
}

impl Ambient for Scene {
    fn create() -> Self {
        Scene {
            section: Signal::new(
                std::env::var("DAY_DEMO_ROUTE").ok().and_then(|r| {
                    crate::Section::from_key(r.split(['/', '?']).next().unwrap_or(""))
                }),
            ),
            script_buf: Signal::new(day::record::script()),
            // Seeded to the initial buffer, so a page with nothing new is not dirty.
            script_baseline: Signal::new(day::record::script()),
            script_file: Signal::new(None),
            bench: (
                Signal::new(1.0),
                Signal::new(crate::pages::benchmark::DEFAULT_COUNT),
            ),
            web: (
                Signal::new("https://daybrite.dev".to_string()),
                Signal::new("document.title".to_string()),
                Signal::new(String::new()),
            ),
            web_tab: Signal::new(crate::pages::WebTab::Embedded),
            web_embed_status: Signal::new((0, String::new())),
            back_pending: Signal::new(0),
            back_handled: Signal::new(0),
        }
    }
}

/// This window's `Scene`: the ambient one while a piece builds, the focused window's when a
/// command runs later from a handler that belongs to no scope (docs/state.md).
pub(crate) fn scene() -> Scene {
    try_scene().expect("no window is open, so there is no Scene to act on")
}

/// [`scene`] without the panic, for the app-wide surfaces (the menu bar) whose builders can be
/// evaluated before any window has built, which is where the Android app-bar menu is lowered
/// from. A command with no front window has nothing to act on and reports so.
pub(crate) fn try_scene() -> Option<Scene> {
    Scene::try_ambient().or_else(Scene::focused)
}

/// The most recent app-lifecycle phase, shown live on the About page (docs/lifecycle.md).
/// App-wide: it records the APP's phases, not a window's.
#[derive(Clone, Copy)]
struct LifecycleLog(Signal<String>);

impl Ambient for LifecycleLog {
    fn create() -> Self {
        LifecycleLog(Signal::new("—".into()))
    }
}

/// Register app-lifecycle handlers (docs/lifecycle.md). Call this from `main` before `day::launch`
/// so the launch phases are captured. Each handler logs to the console and to a live UI readout.
///
/// The mobile-only phases are registered only where the compiled-in backend actually delivers them,
/// using the compile-time-accurate guard `day::lifecycle::supported(..)`. On desktop those `if`s
/// are `false` and the handlers are never registered, so no "unsupported phase" warning is
/// produced.
pub fn install_lifecycle_handlers() {
    use day::Lifecycle::*;

    // Idempotent: desktop calls this from `main` (to catch WillLaunch), mobile from `root`.
    // A run-once latch, not app state; `Once` says that directly.
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    let mut first = false;
    INSTALLED.call_once(|| first = true);
    if !first {
        return;
    }

    let note = |phase: day::Lifecycle| {
        move || {
            // `info!`, because a lifecycle phase is normal operation (docs/logging.md). This was
            // a `println!` for a reason worth recording: day-toolkit-material maps fd 1 to logcat INFO and
            // fd 2 to `ERROR`, so `eprintln!` made every phase surface as `E Day` and drowned
            // the level out as a filter. Choosing stdout to mean "info" is exactly the
            // workaround a logging level replaces, and the line now reaches the browser console
            // too, where `println!` was silently dropped.
            info!("lifecycle: {}", phase.name());
            lifecycle_log().set(phase.name().into());
        }
    };

    // Universal phases; every backend delivers these.
    for phase in [
        WillLaunch,
        DidLaunch,
        DidBecomeActive,
        WillResignActive,
        WillTerminate,
    ] {
        day::on_lifecycle(phase, note(phase));
    }
    // Mobile-only phases; guard so we register only where they're delivered (iOS / Android).
    for phase in [
        WillEnterForeground,
        DidEnterBackground,
        DidReceiveMemoryWarning,
    ] {
        if day::lifecycle::supported(phase) {
            day::on_lifecycle(phase, note(phase));
        }
    }
}

day::routes! {
    /// The top-level sections, typed (docs/navigation.md): each variant's key is what deep
    /// links, dayscript, and `current_route()` speak; the `.item(Section::…)` declarations
    /// and any `navigate_to`/`route` call sites are compile-checked against this enum.
    pub(crate) enum Section {
        Controls => "controls",
        Dates => "dates",
        Focus => "focus",
        Keyboard => "keyboard",
        Text => "text",
        TextAreas => "textareas",
        TextFields => "textfields",
        Toolbars => "toolbars",
        Localization => "localization",
        Canvas => "canvas",
        GpuSurface => "gpu-surface",
        Styles => "styles",
        Images => "images",
        Gestures => "gestures",
        Charts => "charts",
        Animation => "animation",
        Physics => "physics",
        Benchmark => "benchmark",
        Grid => "grid",
        Collections => "collections",
        Layout => "layout",
        Split => "split",
        List => "list",
        Feeds => "feeds",
        Tree => "tree",
        DragDrop => "drag-drop",
        Model => "model",
        Query => "query",
        Tabs => "tabs",
        Pager => "pager",
        Stack => "stack",
        ContentList => "content-list",
        Media => "media",
        Lottie => "lottie",
        Map => "map",
        Pdf => "pdf",
        WebView => "webview",
        Menus => "menus",
        Feedback => "feedback",
        System => "system",
        Location => "location",
        Network => "network",
        Notify => "notify",
        Push => "push",
        Speech => "speech",
        Camera => "camera",
        Cursors => "cursors",
        Files => "files",
        Security => "security",
        SignIn => "signin",
        Scripting => "scripting",
        Resources => "resources",
        Tweaks => "tweaks",
        CrashReporting => "crash",
        About => "about",
        Settings => "settings",
    }
}

/// The GitHub repository the "Show Source" action opens.
const SOURCE_REPO: &str = "https://github.com/daybrite/Day-Showcase";
/// The git ref "Show Source" links against: `vX.Y.Z` for a tagged release, else `main` for a
/// development build. Baked by `build.rs` from the release pipeline's `GITHUB_REF` (see there).
const SOURCE_REF: &str = env!("DAY_SHOWCASE_SOURCE_REF");

impl Section {
    /// One line saying what the section's page shows, under its title in the page header.
    /// Kept exhaustive by the compiler, so a new section must say what it shows.
    fn detail(self) -> Option<fn() -> day::LocalizedText> {
        Some(match self {
            Section::Controls => crate::res::str::detail_controls,
            Section::Dates => crate::res::str::detail_dates,
            Section::Focus => crate::res::str::detail_focus,
            Section::Keyboard => crate::res::str::detail_keyboard,
            Section::Text => crate::res::str::detail_text,
            Section::TextAreas => crate::res::str::detail_text_areas,
            Section::TextFields => crate::res::str::detail_text_fields,
            Section::Toolbars => crate::res::str::detail_toolbars,
            Section::Localization => crate::res::str::detail_localization,
            Section::Canvas => crate::res::str::detail_canvas,
            Section::GpuSurface => crate::res::str::detail_gpu_surface,
            Section::Styles => crate::res::str::detail_styles,
            Section::Images => crate::res::str::detail_images,
            Section::Gestures => crate::res::str::detail_gestures,
            Section::Charts => crate::res::str::detail_charts,
            Section::Animation => crate::res::str::detail_animation,
            Section::Physics => crate::res::str::detail_physics,
            Section::Benchmark => crate::res::str::detail_benchmark,
            Section::Grid => crate::res::str::detail_grid,
            Section::Collections => crate::res::str::detail_collections,
            Section::Layout => crate::res::str::detail_layout,
            Section::Split => crate::res::str::detail_split,
            Section::List => crate::res::str::detail_list,
            Section::Feeds => crate::res::str::detail_feeds,
            Section::Tree => crate::res::str::detail_tree,
            Section::DragDrop => crate::res::str::detail_drag_drop,
            Section::Model => crate::res::str::detail_model,
            Section::Query => crate::res::str::detail_query,
            Section::Tabs => crate::res::str::detail_tabs,
            Section::Pager => crate::res::str::detail_pager,
            Section::Stack => crate::res::str::detail_stack,
            Section::ContentList => crate::res::str::detail_content_list,
            Section::Media => crate::res::str::detail_media,
            Section::Lottie => crate::res::str::detail_lottie,
            Section::Map => crate::res::str::detail_map,
            Section::Pdf => crate::res::str::detail_pdf,
            Section::WebView => crate::res::str::detail_web_view,
            Section::Menus => crate::res::str::detail_menus,
            Section::Feedback => crate::res::str::detail_feedback,
            Section::System => crate::res::str::detail_system,
            Section::Location => crate::res::str::detail_location,
            Section::Network => crate::res::str::detail_network,
            Section::Notify => crate::res::str::detail_notify,
            Section::Push => crate::res::str::detail_push,
            Section::Speech => crate::res::str::detail_speech,
            Section::Camera => crate::res::str::detail_camera,
            Section::Cursors => crate::res::str::detail_cursors,
            Section::Files => crate::res::str::detail_files,
            Section::Security => crate::res::str::detail_security,
            Section::SignIn => crate::res::str::detail_sign_in,
            Section::Scripting => crate::res::str::detail_scripting,
            Section::Resources => crate::res::str::detail_resources,
            Section::Tweaks => crate::res::str::detail_tweaks,
            Section::CrashReporting => crate::res::str::detail_crash_reporting,
            Section::About => return None,
            Section::Settings => crate::res::str::detail_settings,
        })
    }

    /// The repo-relative source file whose page this section shows, the "Show Source" target.
    /// Kept exhaustive by the compiler, so a new section must name its file here.
    fn source_file(self) -> &'static str {
        match self {
            Section::About => "src/pages/about.rs",
            // The settings declaration lives beside `root`, not on a page of its own.
            Section::Settings => "src/lib.rs",
            Section::Animation => "src/pages/animation.rs",
            Section::Styles => "src/pages/styles.rs",
            Section::Images => "src/pages/images.rs",
            Section::Gestures => "src/pages/gestures.rs",
            Section::Physics => "src/pages/physics.rs",
            Section::Benchmark => "src/pages/benchmark.rs",
            Section::Canvas => "src/pages/canvas.rs",
            Section::GpuSurface => "src/pages/gpu_surface.rs",
            Section::Charts => "src/pages/charts.rs",
            Section::ContentList => "src/pages/content_list/mod.rs",
            Section::Controls => "src/pages/controls.rs",
            Section::Cursors => "src/pages/cursors.rs",
            Section::CrashReporting => "src/pages/crash.rs",
            Section::Dates => "src/pages/dates.rs",
            Section::Focus => "src/pages/focus.rs",
            Section::Keyboard => "src/pages/keyboard.rs",
            Section::Grid => "src/pages/grid.rs",
            Section::Collections => "src/pages/collections.rs",
            Section::Layout => "src/pages/layout.rs",
            Section::Split => "src/pages/split.rs",
            Section::List => "src/pages/list.rs",
            Section::Feeds => "src/pages/feeds.rs",
            Section::Model => "src/pages/model.rs",
            Section::Localization => "src/pages/localization.rs",
            Section::Media => "src/pages/media.rs",
            Section::Lottie => "src/pages/lottie.rs",
            Section::Map => "src/pages/map.rs",
            Section::Pdf => "src/pages/pdf.rs",
            Section::Menus => "src/pages/menus.rs",
            Section::Feedback => "src/pages/feedback.rs",
            Section::Query => "src/pages/query.rs",
            Section::Resources => "src/pages/resources.rs",
            Section::Scripting => "src/pages/scripting.rs",
            Section::Network => "src/pages/services.rs",
            Section::Notify => "src/pages/services.rs",
            Section::Push => "src/pages/push.rs",
            Section::Speech => "src/pages/services.rs",
            Section::Camera => "src/pages/camera.rs",
            Section::Files => "src/pages/services.rs",
            Section::Security => "src/pages/security.rs",
            Section::SignIn => "src/pages/signin.rs",
            Section::Stack => "src/pages/stack.rs",
            Section::System => "src/pages/system.rs",
            Section::Location => "src/pages/location.rs",
            Section::Tabs => "src/pages/tabs.rs",
            Section::Pager => "src/pages/pager.rs",
            Section::Text => "src/pages/text.rs",
            Section::TextAreas => "src/pages/text_areas.rs",
            Section::TextFields => "src/pages/text_fields.rs",
            Section::Toolbars => "src/pages/toolbars.rs",
            Section::Tree => "src/pages/tree.rs",
            Section::DragDrop => "src/pages/drag_drop.rs",
            Section::Tweaks => "src/pages/tweaks.rs",
            Section::WebView => "src/pages/webview.rs",
        }
    }
}

/// Open one section's source on GitHub, pinned to this build's ref (a release tag, else `main`).
///
/// Every caller names its own section: the sidebar rows' context-menu "Show Source"
/// (docs/menus.md) so a right-click on any row works without navigating there first, and the
/// page's own toolbar button (pages/toolbars.rs) because a page-declared command knows which page
/// it is on. Nothing here reads the live route.
pub(crate) fn open_source_of(section: Section) {
    open_url(&format!(
        "{SOURCE_REPO}/blob/{SOURCE_REF}/{}",
        section.source_file()
    ));
}

/// Arm crash reporting (docs/break.md); the Crash Reporting page demonstrates it. Idempotent
/// (day-piece-crash-reporter's `init` is single-shot); safe to call from every entry point.
pub fn install_crash_reporting() {
    let _ = day_piece_crash_reporter::Config::new()
        // "Send report" opens a prefilled email to the developer (no server needed).
        .reporter(day_piece_crash_reporter::EmailReporter::new(
            "crashdemo@daybrite.dev",
        ))
        .init();
}

pub fn root() -> impl Piece {
    pages::menus::install_share_receiver();
    // Arm crash capture before the UI mounts so the Crash Reporting page's crashes are recorded.
    install_crash_reporting();
    // Narrate every action to the console for the app's whole life (§14.6): the same lines the
    // Scripting page's recorder echoes, in the same dayscript vocabulary:
    //
    //     dayscript ▸ navigate → dates  "Date & time"
    //     dayscript ▸ tap list-shuffle  "Shuffle"
    //
    // Nothing is retained, so it costs the same as the recorder's observer and never grows. The
    // showcase leaves it on because it is a demonstration: the log is a live reading of what a
    // recording would capture, which makes the Scripting page's output legible before you record
    // anything. Set DAY_LOG_ACTIONS=0 to silence it; the env is read first, so a launch can
    // override the app.
    if std::env::var("DAY_LOG_ACTIONS").as_deref() != Ok("0") {
        // The Scripting page's own controls stay out, exactly as they stay out of a recording.
        day::record::exclude_prefix("scripting_");
        day::record::log_actions(true);
    }
    // Every locale under `resource/locales/` (en, fr, ar, zh-CN), embedded and registered by the
    // generated catalog (§18.5), so adding a language is a new directory, nothing to edit here.
    res::locales::install();
    // Settings and About (docs/settings.md): the shared surface, declared once. Appearance and
    // language are Day's own prefs (the View ▸ Appearance menu and the toolbar's segmented
    // control write the same `APPEARANCE`, commands.rs), and the launch env wins at boot, so CI
    // variant loops with DAY_THEME/--locale stay deterministic. On a desktop this registers the
    // App menu's Settings…/⌘, and About items and their windows, before the menu installs so
    // its items lower live; on a phone it is the Settings section `destinations` lists.
    install_settings();
    // The Files & storage page's launch count (pages/services.rs) counts launches, so it is
    // taken here and not when its card is first built.
    crate::pages::services::count_launch();
    // Write the bundled sample dayscripts into the app container on launch (absent-only), so the
    // Scripting page's dropdown demonstrates record/playback out of the box (pages/scripting.rs).
    crate::pages::scripting::seed_sample_scripts();
    // Fixture mode (SHOWCASE_FIXTURES=1): the NASA pictures come from the bundle, before any
    // page asks for one (gallery.rs `sky`).
    crate::gallery::sky::install_fixtures();
    // File ▸ New Window / the macOS tab-bar "+" (docs/windows.md).
    day::register_new_window(|| window_root(false));
    // Lifecycle handlers (docs/lifecycle.md). On mobile this is the registration point; on desktop
    // `main` already registered them before launch (to also catch WillLaunch); the call is
    // idempotent.
    install_lifecycle_handlers();
    window_root(true)
}

/// The simulation on the global HTTP session (docs/http.md "Programmatic interception"), which
/// answers chosen addresses inside the app. The session holds one simulation, so the app keeps
/// one and each user adds its routes to it: the Map page's sample island, and fixture mode's
/// NASA pictures. It is not strict, so an address no route matches still reaches the network.
/// The Network page runs a session of its own.
pub(crate) fn http_simulation() -> day_part_http::simulation::Simulation {
    use day_part_http::{Session, simulation::Simulation};
    static SIMULATION: std::sync::OnceLock<Simulation> = std::sync::OnceLock::new();
    SIMULATION
        .get_or_init(|| {
            let simulation = Simulation::new();
            simulation.set_strict(false);
            Session::global().set_simulation(Some(simulation.clone()));
            simulation
        })
        .clone()
}

/// The installed settings handle. `root` installs it before any window builds, so a page
/// asking for it finds one; a caller that somehow runs first installs it on the spot rather
/// than panicking in a build path.
pub(crate) fn prefs() -> day_piece_settings::Prefs {
    PREFS
        .with(|p| p.borrow().clone())
        .unwrap_or_else(install_settings)
}

static TITLE_MODE: day_piece_settings::Pref<String> =
    day_piece_settings::Pref::new("showcase.title-mode", || "automatic".into());

fn title_mode() -> NavTitleMode {
    match TITLE_MODE.get().as_str() {
        "inline" => NavTitleMode::Inline,
        "large" => NavTitleMode::Large,
        _ => NavTitleMode::Automatic,
    }
}

static SHOW_PAGE_DESCRIPTIONS: day_piece_settings::Pref<bool> =
    day_piece_settings::Pref::new("showcase.show-page-descriptions", || false);
/// A sample text setting and a sample number setting: each shows the platform's row for its
/// kind, edited in the row on a desktop and in a dialog the row opens on Android.
static DISPLAY_NAME: day_piece_settings::Pref<String> =
    day_piece_settings::Pref::new("showcase.display-name", String::new);
static SAMPLE_COUNT: day_piece_settings::Pref<i64> =
    day_piece_settings::Pref::new("showcase.sample-count", || 5);

/// Declare and install the settings surface: About, General, Catalog and Diagnostics
/// (docs/settings.md). The groups are the route segments `settings/<id>`, the element ids
/// `prefs-group-<id>`.
fn install_settings() -> day_piece_settings::Prefs {
    use day_piece_settings::{Group, Preferences, general_group, rows};
    // The platform identity, read once (day-part-device; values vary per host).
    let d = day_part_device::info::get();
    // XAML's 240-point navigation pane needs room beside the settings cards.
    let window_width = if cfg!(any(feature = "xaml", feature = "winui")) {
        760.0
    } else {
        520.0
    };
    let prefs = Preferences::new()
        // The window title the showcase has always used for this surface, and its size: the
        // height is a ceiling, the panel fits each page.
        .title(res::str::prefs_window_title())
        .window_size(window_width, 420.0)
        .about(about())
        // Appearance (`theme-picker`, where the toolkit honors an override) and Language
        // (`language-picker`), from Day's catalog.
        .group(
            general_group(res::locales::ALL)
                .icon(crate::res::vectors::gearshape.symbol())
                .row(
                    rows::choice(
                        &TITLE_MODE,
                        res::str::settings_nav_title(),
                        [
                            (
                                "automatic".to_owned(),
                                res::str::settings_nav_title_automatic(),
                            ),
                            ("inline".to_owned(), res::str::settings_nav_title_inline()),
                            ("large".to_owned(), res::str::settings_nav_title_large()),
                        ],
                    )
                    .available(|| capability(Cap::NavLargeTitle) != Support::Unsupported)
                    .id(day::id!(settings_nav_title)),
                )
                .row(
                    rows::toggle(
                        &SHOW_PAGE_DESCRIPTIONS,
                        res::str::settings_show_page_descriptions(),
                    )
                    .id(day::id!(settings_show_page_descriptions)),
                )
                .row(
                    rows::text(&DISPLAY_NAME, res::str::settings_display_name())
                        .placeholder(res::str::settings_display_name_placeholder())
                        .id(day::id!(settings_display_name)),
                )
                .row(
                    rows::stepper(&SAMPLE_COUNT, res::str::settings_sample_count(), 1..=20)
                        .id(day::id!(settings_sample_count)),
                ),
        )
        .group(
            Group::new("catalog", res::str::settings_catalog())
                .icon(crate::res::vectors::star.symbol())
                .subtitle(res::str::settings_catalog_subtitle())
                // Live: starring a page from the sidebar, the toolbar or the menu moves it.
                .row(
                    rows::info(res::str::settings_starred_count(), || {
                        crate::commands::starred_count().to_string()
                    })
                    .id(day::id!(settings_starred_count)),
                )
                .row(
                    rows::action(
                        res::str::settings_clear_starred(),
                        crate::commands::clear_starred,
                    )
                    .destructive()
                    .confirm(res::str::settings_clear_starred_confirm())
                    .id(day::id!(settings_clear_starred)),
                ),
        )
        .group(
            // The facts the About page used to list about this build and the platform it landed
            // on: the native toolkit compiled into the binary, the OS and device, the bundle id,
            // the active locale and the most recent app-lifecycle phase (docs/lifecycle.md).
            Group::new("diagnostics", res::str::settings_diagnostics())
                .icon(crate::res::vectors::info_circle.symbol())
                .subtitle(res::str::settings_diagnostics_subtitle())
                .row(
                    rows::info(res::str::about_toolkit(), day::toolkit_name().to_string())
                        .id(day::id!(about_toolkit)),
                )
                .row(
                    rows::info(
                        res::str::about_os(),
                        format!("{} {}", d.system_name, d.system_version),
                    )
                    .id(day::id!(about_os)),
                )
                .row(rows::info(res::str::about_model(), d.model).id(day::id!(about_model)))
                .row(
                    // Baked from Day.toml's [app].id by build.rs (DAY_APP_ID, set by `day
                    // build`); a bare `cargo` build has no identity to show.
                    rows::info(
                        res::str::about_id(),
                        option_env!("DAY_SHOWCASE_APP_ID").unwrap_or("\u{2014}"),
                    )
                    .copyable()
                    .id(day::id!(about_id)),
                )
                .row(
                    // Live: switching on the Localization page re-renders this tag on the spot.
                    rows::info(res::str::about_locale(), || day::locale().get())
                        .id(day::id!(about_locale)),
                )
                .row(
                    rows::info(res::str::menus_lifecycle(), || lifecycle_log().get())
                        .id(day::id!(about_lifecycle)),
                )
                .row(
                    // Live: a foldable reports its fold as it opens, folds or changes posture
                    // (docs/size-classes.md "Folds").
                    rows::info(res::str::about_fold(), fold_text).id(day::id!(about_fold)),
                ),
        )
        .install();
    PREFS.with(|p| *p.borrow_mut() = Some(prefs.clone()));
    prefs
}

/// Where the window's fold lies, across the axis it divides, and how far the device is open.
fn fold_text() -> String {
    let Some(fold) = day::fold() else {
        return res::str::about_fold_none().format();
    };
    let (start, end) = fold.span(false);
    let (start, end) = (day::format_decimal(start, 0), day::format_decimal(end, 0));
    match fold.posture {
        FoldPosture::HalfOpened => {
            res::str::about_fold_half(res::str::AboutFoldHalf { start, end }).format()
        }
        FoldPosture::Flat => {
            res::str::about_fold_flat(res::str::AboutFoldFlat { start, end }).format()
        }
    }
}

/// The app's About (docs/settings.md), the first destination and the About entry in Settings:
/// the identity hero, then what this build is made of, where to read more, and the license.
/// Name, version and build come from Day.toml via `day build`.
fn about() -> day_piece_settings::About {
    use day_piece_settings::{About, Section as Rows, rows};
    // The address under a link's title on Android, as a Material list item's supporting text;
    // an iOS link cell is its tinted title alone.
    let link = |title: day::LocalizedText, url: &'static str, icon: day::ImageName| {
        let row = rows::link(title, url).icon(icon);
        if cfg!(target_os = "android") {
            row.caption(url.trim_start_matches("https://"))
        } else {
            row
        }
    };
    // Counted when the row draws: the destination table reads the installed settings, and
    // this runs while they install.
    let pages = || {
        destinations()
            .iter()
            .filter(|d| d.section != Section::About)
            .count()
            .to_string()
    };
    About::from_manifest()
        .icon(res::vectors::day_mark)
        .tagline(res::str::about_text())
        .section(
            Rows::new()
                .title(res::str::about_details())
                .row(
                    rows::info(res::str::about_day_version(), day::VERSION)
                        .id(day::id!(about_day_version)),
                )
                .row(
                    rows::info(res::str::about_toolkit(), day::toolkit_name())
                        .id(day::id!(about_native_toolkit)),
                )
                .row(rows::info(res::str::about_pages(), pages).id(day::id!(about_pages)))
                .row(
                    rows::info(res::str::about_license(), "Apache License 2.0")
                        .id(day::id!(about_license)),
                ),
        )
        .section(
            Rows::new()
                .title(res::str::about_links())
                .row(
                    link(
                        res::str::day_about_website(),
                        "https://daybrite.dev",
                        crate::res::vectors::house.symbol(),
                    )
                    .id(day::id!(about_website)),
                )
                .row(
                    link(
                        res::str::about_docs(),
                        "https://daybrite.dev/docs",
                        crate::res::vectors::book.symbol(),
                    )
                    .id(day::id!(about_docs)),
                )
                .row(
                    link(
                        res::str::day_about_source(),
                        SOURCE_REPO,
                        crate::res::vectors::chevron_left_forwardslash_chevron_right.symbol(),
                    )
                    .id(day::id!(about_source)),
                ),
        )
        .licenses(unwrap_paragraphs(include_str!("../LICENSE")))
        .copyright("© The Daybrite Project")
}

/// A plain-text license with its hard line breaks taken out of each paragraph, so it wraps at
/// the width of the page that shows it instead of at column 80. Blank lines still part the
/// paragraphs.
fn unwrap_paragraphs(text: &str) -> String {
    text.split("\n\n")
        .map(|para| {
            para.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|para| !para.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The Settings section's page on a phone: the navigation presentation (the About header,
/// then the groups), `prefs.page()` behind a `fn` pointer the destination table can hold.
fn settings_page() -> AnyPiece {
    prefs().page()
}

/// One sidebar destination: the row's title and icon, and the page it opens.
///
/// The sidebar's groups, in the order the sidebar shows them: what a page is made of, how
/// pages are arranged, how the app moves between them, what it holds, what it draws, what the
/// OS gives it, and the tooling around the app. One tint per group (palette.rs): on the
/// toolkits whose nav rows ignore section headers and show one flat list, the tint is the only
/// grouping signal a row carries, so neighbouring groups never share a hue family.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Group {
    Overview,
    Controls,
    Layout,
    Navigation,
    Data,
    Graphics,
    Platform,
    App,
}

impl Group {
    fn id(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Controls => "controls",
            Self::Layout => "layout",
            Self::Navigation => "navigation",
            Self::Data => "data",
            Self::Graphics => "graphics",
            Self::Platform => "platform",
            Self::App => "app",
        }
    }

    /// The header the sidebar shows over the group's first row: a `res::str` accessor, not a
    /// resolved `String`, so it re-resolves on every derive and follows a locale switch.
    fn title(self) -> fn() -> day::LocalizedText {
        match self {
            Group::Overview => crate::res::str::group_overview,
            Group::Controls => crate::res::str::group_controls,
            Group::Layout => crate::res::str::group_layout,
            Group::Navigation => crate::res::str::group_navigation,
            Group::Data => crate::res::str::group_data,
            Group::Graphics => crate::res::str::group_graphics,
            Group::Platform => crate::res::str::group_platform,
            Group::App => crate::res::str::group_app,
        }
    }

    /// The group's icon tint: high-chroma mid-value hues, since a pastel reads as washed out
    /// on a glyph this small (docs/vectors.md).
    fn tint(self) -> Color {
        match self {
            Group::Overview => crate::palette::SKY,
            Group::Controls => crate::palette::TEAL,
            Group::Layout => crate::palette::SKY,
            Group::Navigation => crate::palette::VIOLET,
            Group::Data => crate::palette::AMBER,
            Group::Graphics => crate::palette::CORAL,
            Group::Platform => crate::palette::RUST,
            Group::App => crate::palette::SLATE,
        }
    }
}

/// `Clone` because `nav_items(…)` re-derives the list on every query keystroke; the fields are
/// a key, two fn pointers and a name, so a clone is cheap.
///
/// A table, not a tuple of `item(…).icon(…)` values, because the sidebar is filterable: its rows
/// are derived from the search query, and `nav_items(…)` wants a list it can re-derive. The table
/// is also what `.destination` looks a key up in, so a row and its page can never drift apart.
#[derive(Clone)]
struct Dest {
    section: Section,
    group: Group,
    /// The generated `res::str` accessor, not a resolved `String`: the title has to be
    /// re-resolved on every derive so the rows re-title (and re-filter) on a locale switch.
    title: fn() -> day::LocalizedText,
    /// A `resource/vectors/` glyph (docs/vectors.md): resolution-independent, staged per backend
    /// as whatever its nav rows load natively (VectorDrawable / catalog entry / raster cache).
    /// Marked vectors request their SF Symbol on UIKit and AppKit.
    icon: day::ImageName,
    page: fn() -> AnyPiece,
}

/// One derived sidebar row: a destination and, on the first row of each group, the header
/// the nav opens above it.
#[derive(Clone)]
struct Row {
    dest: Dest,
    header: Option<fn() -> day::LocalizedText>,
}

/// Every destination, in the order the sidebar shows them: by group (see [`Group`]), and
/// within a group from the general to the specialised. About is both first and the desktop
/// split's default detail (the split selects the first row when nothing is chosen).
///
/// A page whose central feature this target cannot run is not listed at all (a target with
/// no toolbar has nothing to show on a Toolbars page), while a section inside a page that the
/// target cannot run keeps its banner (support.rs). Two of the four such pages are decided at
/// compile time because their crates carry no runtime probe (Lottie), three at runtime.
fn destinations() -> Vec<Dest> {
    use crate::res::vectors;
    use Group::*;
    fn d(
        group: Group,
        section: Section,
        title: fn() -> day::LocalizedText,
        icon: impl Into<day::ImageName>,
        page: fn() -> AnyPiece,
    ) -> Dest {
        Dest {
            section,
            group,
            title,
            icon: icon.into(),
            page,
        }
    }
    let mut all = vec![
        d(
            Overview,
            Section::About,
            crate::res::str::nav_about,
            crate::res::vectors::info_circle.symbol(),
            about_page,
        ),
        d(
            Controls,
            Section::Controls,
            crate::res::str::nav_controls,
            vectors::nav_controls,
            controls_page,
        ),
        d(
            Controls,
            Section::TextFields,
            crate::res::str::nav_textfields,
            vectors::nav_textfields,
            text_fields_page,
        ),
        d(
            Controls,
            Section::Text,
            crate::res::str::nav_text,
            vectors::nav_text,
            text_page,
        ),
        d(
            Controls,
            Section::TextAreas,
            crate::res::str::nav_textareas,
            vectors::nav_textareas,
            text_areas_page,
        ),
        d(
            Controls,
            Section::Dates,
            crate::res::str::nav_dates,
            vectors::nav_dates,
            dates_page,
        ),
        d(
            Controls,
            Section::Focus,
            crate::res::str::nav_focus,
            vectors::nav_focus,
            focus_page,
        ),
        d(
            Controls,
            Section::Keyboard,
            crate::res::str::nav_keyboard,
            vectors::nav_keyboard,
            keyboard_page,
        ),
        d(
            Controls,
            Section::Cursors,
            crate::res::str::nav_cursors,
            vectors::nav_cursor,
            cursors_page,
        ),
        d(
            Layout,
            Section::Layout,
            crate::res::str::nav_layout,
            vectors::nav_layout,
            layout_page,
        ),
        d(
            Layout,
            Section::Split,
            crate::res::str::nav_split,
            vectors::nav_split,
            split_page,
        ),
        d(
            Layout,
            Section::Grid,
            crate::res::str::nav_grid,
            vectors::nav_grid,
            grid_page,
        ),
        d(
            Layout,
            Section::Collections,
            crate::res::str::nav_collections,
            vectors::nav_grid,
            collections_page,
        ),
        d(
            Navigation,
            Section::Stack,
            crate::res::str::nav_stack,
            vectors::nav_stack,
            stack_page,
        ),
        d(
            Navigation,
            Section::Tabs,
            crate::res::str::nav_tabs,
            vectors::nav_tabs,
            tabs_page,
        ),
        d(
            Navigation,
            Section::Pager,
            crate::res::str::nav_pager,
            vectors::nav_pager,
            pager_page,
        ),
        d(
            Navigation,
            Section::Menus,
            crate::res::str::nav_menus,
            vectors::nav_menus,
            menus_page,
        ),
        d(
            Navigation,
            Section::Feedback,
            crate::res::str::nav_feedback,
            vectors::info,
            pages::feedback::feedback_page,
        ),
        d(
            Navigation,
            Section::Toolbars,
            crate::res::str::nav_toolbars,
            vectors::nav_toolbars,
            toolbars_page,
        ),
        d(
            Navigation,
            Section::ContentList,
            crate::res::str::nav_content_list,
            vectors::nav_content_list,
            content_list_page,
        ),
        d(
            Data,
            Section::List,
            crate::res::str::nav_list,
            vectors::nav_list,
            list_page,
        ),
        d(
            Data,
            Section::Feeds,
            crate::res::str::nav_feeds,
            vectors::nav_feeds,
            feeds_page,
        ),
        d(
            Data,
            Section::DragDrop,
            crate::res::str::nav_drag_drop,
            vectors::nav_drag_drop,
            drag_drop_page,
        ),
        d(
            Data,
            Section::Tree,
            crate::res::str::nav_tree,
            vectors::nav_tree,
            tree_page,
        ),
        d(
            Data,
            Section::Model,
            crate::res::str::nav_model,
            vectors::nav_model,
            model_page,
        ),
        d(
            Data,
            Section::Query,
            crate::res::str::nav_query,
            vectors::nav_query,
            query_page,
        ),
        d(
            Graphics,
            Section::Canvas,
            crate::res::str::nav_canvas,
            vectors::nav_canvas,
            canvas_page,
        ),
        d(
            Graphics,
            Section::GpuSurface,
            crate::res::str::nav_gpu_surface,
            crate::res::vectors::star.symbol(),
            pages::gpu_surface::gpu_surface_page,
        ),
        d(
            Graphics,
            Section::Styles,
            crate::res::str::nav_styles,
            vectors::nav_styles,
            styles_page,
        ),
        d(
            Graphics,
            Section::Charts,
            crate::res::str::nav_charts,
            vectors::nav_charts,
            charts_page,
        ),
        d(
            Graphics,
            Section::Animation,
            crate::res::str::nav_animation,
            vectors::nav_animation,
            animation_page,
        ),
        d(
            Graphics,
            Section::Physics,
            crate::res::str::nav_physics,
            vectors::nav_physics,
            physics_page,
        ),
        d(
            Graphics,
            Section::Gestures,
            crate::res::str::nav_gestures,
            vectors::nav_gestures,
            gestures_page,
        ),
        d(
            Graphics,
            Section::Images,
            crate::res::str::nav_images,
            vectors::nav_images,
            images_page,
        ),
        d(
            Graphics,
            Section::Resources,
            crate::res::str::nav_resources,
            vectors::nav_resources,
            resources_page,
        ),
        d(
            Graphics,
            Section::Media,
            crate::res::str::nav_media,
            vectors::nav_media,
            media_page,
        ),
        #[cfg(not(all(feature = "gtk", target_os = "macos")))]
        d(
            Graphics,
            Section::Lottie,
            crate::res::str::nav_lottie,
            vectors::nav_lottie,
            lottie_page,
        ),
        d(
            Graphics,
            Section::Map,
            crate::res::str::nav_map,
            vectors::nav_map,
            map_page,
        ),
        d(
            Graphics,
            Section::Pdf,
            crate::res::str::nav_pdf,
            vectors::nav_pdf,
            pdf_page,
        ),
        d(
            Graphics,
            Section::WebView,
            crate::res::str::nav_webview,
            vectors::nav_webview,
            webview_page,
        ),
        d(
            Platform,
            Section::System,
            crate::res::str::nav_system,
            vectors::nav_system,
            system_page,
        ),
        d(
            Platform,
            Section::Location,
            crate::res::str::nav_location,
            vectors::nav_location,
            location_page,
        ),
        d(
            Platform,
            Section::Network,
            crate::res::str::nav_network_http,
            vectors::nav_network,
            network_page,
        ),
        d(
            Platform,
            Section::Notify,
            crate::res::str::nav_notify_badge,
            vectors::nav_notify,
            notify_page,
        ),
        d(
            Platform,
            Section::Push,
            crate::res::str::nav_push,
            vectors::nav_push,
            push_page,
        ),
        d(
            Platform,
            Section::Speech,
            crate::res::str::nav_speech_haptics,
            vectors::nav_speech,
            speech_page,
        ),
        d(
            Platform,
            Section::Files,
            crate::res::str::nav_files_storage,
            vectors::nav_files,
            files_page,
        ),
        d(
            Platform,
            Section::Security,
            crate::res::str::nav_security,
            vectors::nav_security,
            security_page,
        ),
        d(
            Platform,
            Section::SignIn,
            crate::res::str::nav_signin,
            vectors::nav_signin,
            signin_page,
        ),
        d(
            Platform,
            Section::Camera,
            crate::res::str::nav_camera,
            vectors::nav_camera,
            camera_page,
        ),
        d(
            App,
            Section::Localization,
            crate::res::str::nav_localization,
            vectors::nav_localization,
            localization_page,
        ),
        d(
            App,
            Section::Scripting,
            crate::res::str::nav_scripting,
            vectors::nav_scripting,
            scripting_page,
        ),
        d(
            App,
            Section::Tweaks,
            crate::res::str::nav_tweaks,
            vectors::nav_tweaks,
            tweaks_page,
        ),
        d(
            App,
            Section::Benchmark,
            crate::res::str::nav_benchmark,
            vectors::nav_benchmark,
            benchmark_page,
        ),
        d(
            App,
            Section::CrashReporting,
            crate::res::str::nav_crash,
            vectors::nav_crash,
            crash_page,
        ),
    ];
    // Settings joins the list where the platform gives no menu bar to open the window from
    // (the phones, HarmonyOS, the web; docs/settings.md): the same source compiles everywhere
    // and the row appears only where it should. Last, so it closes the App group the way the
    // platforms' own settings sit at the end of a list.
    if prefs().in_nav() {
        all.push(d(
            App,
            Section::Settings,
            crate::res::str::prefs_window_title,
            crate::res::vectors::gearshape.symbol(),
            settings_page,
        ));
    }
    // The runtime-decided omissions. Each answer is constant for a binary, so the tracked
    // derive that calls this pays nothing for asking every time.
    all.retain(|d| match d.section {
        Section::Toolbars => capability(Cap::Toolbar) != Support::Unsupported,
        Section::CrashReporting => crate::support::crash_reporting() != Support::Unsupported,
        // The piece's own probe: it renders on the mobile toolkits and nowhere else.
        Section::Camera => day_piece_camera::support() != Support::Unsupported,
        // Only APNs (iOS) and FCM (Android) deliver push; the part says which this build has.
        Section::Push => day_part_push::supported(),
        _ => true,
    });
    all
}

/// One showcase shell: the primary window's content, and (via `register_new_window`) each
/// File ▸ New Window's. Every call creates its own section signal, so windows navigate
/// independently; app-global state (menu log, lifecycle log, controls prefs) is shared.
/// Only the primary shell joins the route namespace; secondary windows are `.local()`
/// (docs/navigation.md), so `navigate()`/dayscript keep driving the primary unambiguously.
fn window_root(primary: bool) -> impl Piece {
    // One `Scene` per window (docs/state.md): the sidebar selection, the scripting buffer, the
    // toolbar demo's controls, the benchmark parameters and the webview's fields all belong to
    // this window. What one process has one of (the logs, the SQLite container, the model
    // store, the persisted preferences) stays app-wide behind `Ambient::app`.
    Scene::scoped(move |_scene| {
        // The Content List page's document and selection: the scaffold's own `Scene`,
        // one per window like the showcase's, saved by the primary window only
        // (src/pages/content_list/model.rs).
        pages::content_list::Scene::scoped(move |items| {
            if primary {
                items.persist();
            }
            crate::pages::toolbars::ToolbarDemo::scoped(move |_bar| window_body(primary))
        })
    })
}

fn window_body(primary: bool) -> impl Piece {
    // The app menu is one bar for the app, but its titles and enabled states read the front
    // page, so it installs from inside a window's scope, once. Before any window exists there
    // is no page to describe.
    static MENU_ONCE: std::sync::Once = std::sync::Once::new();
    MENU_ONCE.call_once(install_app_menu);
    // Remember the last-opened section across launches (docs/navigation.md). Web only, matching
    // this app's prefs policy (controls.rs): a browser reload is normal life on the web, so the
    // store is installed there and the top-level nav's `.restore` persists the section;
    // native launches install no store, so `.restore` is a silent no-op and every run starts
    // fresh, which is what the walkthrough asserts.
    #[cfg(target_arch = "wasm32")]
    day::prefs::install_nav_store();
    // Deep-link: open directly on a section when `DAY_DEMO_ROUTE` is set (`day launch --env
    // DAY_DEMO_ROUTE=canvas`), else start at the root menu. Handy for driving the emulator when
    // synthetic input is unreliable.
    // The selection lives in commands.rs (hoisted there so the toolbar and the app menu can read
    // it reactively; see `commands::section`); it still seeds from DAY_DEMO_ROUTE.
    let section = crate::commands::section();
    // Each destination carries a bundled vector glyph (resource/vectors/nav_*.svg) shown in the
    // native nav where the backend supports it (e.g. the Windows NavigationView pane).
    // The sidebar filters live on what its own search field holds (docs/localization.md
    // "Searching"): a row survives when the query is a case-insensitive prefix of one of its
    // title's words, with the words found by the current locale's own segmentation.
    let query = pages::toolbars::search_query();
    // Formatting the titles and finding word boundaries depends on the locale and available
    // destinations. Neither typing nor starring a row changes the index.
    let search = day::reactive::Memo::new_with_eq(
        || {
            let entries = destinations().into_iter().map(|d| {
                let title = (d.title)().format();
                ((d, title.clone()), title)
            });
            day::SearchIndex::new(&day::locale().get(), entries)
        },
        |_, _| false,
    );
    // The Content List page's list is this host's own content-list pane (docs/navigation.md):
    // a third column on a desktop, the pushed middle layer on a phone, collapsed on every other
    // page. Its commands ride the pane, so they come and go with it (docs/toolbars.md).
    let items = pages::content_list::Scene::ambient();
    // Native grouped navigation keeps every group open, with floating section headers.
    // Do not opt into `Sections::collapsible`: that replaces the table with a disclosure tree.
    let nav = nav(section)
        .style(NavStyle::Sidebar)
        .title(crate::res::str::app_title())
        .title_mode(title_mode)
        .content_list(
            ContentList::new(pages::content_list::item_list_pane)
                .width(320.0)
                .only_for(|k: &Option<Section>| matches!(k, Some(Section::ContentList)))
                .detail_visible(items.detail_open)
                // The pushed detail's bar title on a phone: the open item's name on the Content
                // List page (live, as the scaffold titles its editor), the section's own title
                // elsewhere.
                .detail_title(move || match section.get() {
                    Some(Section::ContentList) => pages::content_list::detail_title(items),
                    Some(sec) => destinations()
                        .into_iter()
                        .find(|d| d.section == sec)
                        .map(|d| (d.title)().format())
                        .unwrap_or_default(),
                    None => crate::res::str::app_title().format(),
                }),
        )
        // Search belongs to the surface it filters (docs/search.md). On a phone it is the
        // platform's own search bar at the top of the list, out of the way until a pull brings
        // it down and gone again as the list scrolls: a `UISearchController` under the large
        // title on iOS, a Material search bar in the collapsing app bar on Android. Desktop
        // placement stays in the window toolbar.
        .searchable(
            Search::new(query)
                .reveal(SearchReveal::OnPull)
                .prompt(crate::res::str::toolbar_search_placeholder())
                // Completions, drawn by whatever the platform's search field already has for
                // them (a QCompleter popup, a <datalist>, an AutoSuggestBox; docs/search.md).
                // Every section title that starts with what has been typed, localized, so they
                // follow a language switch like the rows do.
                .suggestions(move |q: &str| {
                    if q.trim().is_empty() {
                        return Vec::new();
                    }
                    search.with(|index| {
                        index
                            .matching_label_prefix(q)
                            .take(8)
                            .map(|(_, title)| title.clone())
                            .collect()
                    })
                }),
        )
        // Where the app opens, and where a back from any other page returns, on a platform
        // that keeps a destination on screen (docs/navigation.md "The home destination").
        .home(Some(Section::About))
        // Reopen on the last-viewed section (web only; see the install_nav_store note above).
        .restore("nav.section")
        .items(nav_items(
            move || {
                let rows = search.with(|index| {
                    index
                        .matching(&query.get())
                        .map(|(d, _)| d.clone())
                        .collect::<Vec<_>>()
                });
                // Starred pages leave their groups for a Starred section at the top (the
                // way a feed reader keeps its smart feeds above the subscriptions) and keep
                // their table order there. The rest keep table order under their group's
                // header, which the first surviving row of each group carries, so a group
                // whose rows the search filtered out disappears with them. Reading
                // `is_starred` here is what subscribes this derive to the starred set.
                let (starred, rest): (Vec<Dest>, Vec<Dest>) = rows
                    .into_iter()
                    .partition(|d| crate::commands::is_starred(d.section));
                let mut out: Vec<Row> = Vec::with_capacity(starred.len() + rest.len());
                // Home leads the list under no heading, above the starred pages: it is where
                // the app opens and where a back from any other page returns.
                let (home, rest): (Vec<Dest>, Vec<Dest>) =
                    rest.into_iter().partition(|d| d.group == Group::Overview);
                for dest in home {
                    out.push(Row { dest, header: None });
                }
                let mut header: Option<fn() -> day::LocalizedText> =
                    Some(crate::res::str::group_starred);
                for dest in starred {
                    out.push(Row {
                        dest,
                        header: header.take(),
                    });
                }
                let mut last: Option<Group> = None;
                for dest in rest {
                    let header = (last != Some(dest.group)).then(|| dest.group.title());
                    last = Some(dest.group);
                    out.push(Row { dest, header });
                }
                out
            },
            |r: &Row| {
                // Each row's context menu (docs/menus.md): "Show Source" opens this row's
                // page source on GitHub, the same handler surface as the toolbar button,
                // but per destination, so no navigation is needed first. The label re-lowers
                // localized on every derive (locale switches re-run this mapper).
                let d = &r.dest;
                let section = d.section;
                let starred = crate::commands::is_starred(section);
                let row = item(d.section, (d.title)()).icon(d.icon.clone());
                // The row names the app; its page's bar says "About", as the platforms' own
                // About screens do, with the app's name in the hero right below.
                let row = if section == Section::About {
                    row.page_title(crate::res::str::about_title())
                } else {
                    row
                };
                // A phone's or tablet's own apps draw menu icons in one color, the platform's;
                // a desktop sidebar keeps the group hues, its only grouping signal where the
                // toolkit shows one flat list.
                let row = if cfg!(any(target_os = "android", target_os = "ios")) {
                    row
                } else {
                    row.icon_tint(d.group.tint())
                };
                let row = row
                    // Star/Unstar per row, so any page can be starred without navigating to it
                    // first, through the same handler surface "Show Source" already uses here.
                    .context_menu(vec![
                        crate::commands::star_page(section).menu_item(),
                        menu_item(crate::res::str::show_source())
                            .action(move || open_source_of(section)),
                    ]);
                // The group header rides the group's first row (docs/navigation.md): the
                // nav opens a section there, and the flat-list toolkits ignore it.
                let row = match r.header {
                    Some(h) => row.section_id(if starred { "starred" } else { d.group.id() }, h()),
                    None => row,
                };
                // The marker itself: the app's star, tinted the color a star is rather
                // than a theme accent (palette.rs `AMBER`).
                if starred {
                    row.badge_icon(res::vectors::star.clone())
                        .badge_tint(crate::palette::AMBER)
                } else {
                    row
                }
            },
        ))
        // Dynamic rows carry no page builder of their own; the key is looked up here. Each
        // page carries the three commands that act on it (docs/toolbars.md), so they arrive and
        // leave with the page and every one of them knows its own section without asking the
        // route.
        .destination(|key: &Option<Section>| match key {
            Some(sec) => {
                let sec = *sec;
                destinations()
                    .into_iter()
                    .find(|d| d.section == sec)
                    .map(|d| {
                        gallery::with_page(sec, d.page)
                            .toolbar(move || pages::toolbars::page_commands(sec))
                            .any()
                    })
                    .unwrap_or_else(|| column(()).any())
            }
            None => column(()).any(),
        });
    // The window's commands ride this host's chrome (docs/toolbars.md): the sidebar column
    // where the presentation has one, the root list's bar when it collapses. No capability
    // probe: a contribution always has a chrome to land on, so the fallback branch this used to
    // carry for HarmonyOS and the web is gone.
    let nav = nav.toolbar(pages::toolbars::window_items());
    let nav = if primary { nav } else { nav.local() };
    let state = scene();
    column((
        nav.id(day::id!(nav)).grow(Dimension::Both),
        when(
            move || state.back_pending.get() > 0,
            move || {
                row((
                    label(move || {
                        res::str::system_back_status(res::str::SystemBackStatus {
                            remaining: state.back_pending.get(),
                            handled: state.back_handled.get(),
                        })
                        .format()
                    })
                    .id(day::id!(system_back_status))
                    .grow(Dimension::Width),
                    button(res::str::system_back_press())
                        .icon(crate::res::vectors::clock_arrow_circlepath.symbol())
                        .action(|| {
                            nav_back();
                        })
                        .id(day::id!(system_back_press)),
                    button(res::str::system_back_stop())
                        .action(move || state.back_pending.set(0))
                        .id(day::id!(system_back_stop)),
                ))
                .spacing(Space::S)
                .fit(RowFit::Wrap { run_spacing: 8.0 })
                .padding(Space::S)
            },
        ),
    ))
    .on_system_back(
        move || state.back_pending.get() > 0,
        move || {
            state.back_pending.update(|n| *n -= 1);
            state.back_handled.update(|n| *n += 1);
        },
    )
}
