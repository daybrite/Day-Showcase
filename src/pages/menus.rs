use day::prelude::*;

/// The last menu action fired, shared between the app menu and this page, so both demonstrate
/// action dispatch. App-wide (docs/state.md): it records what the app's one menu bar did.
#[derive(Clone, Copy)]
struct MenuLog(Signal<String>);

impl Ambient for MenuLog {
    fn create() -> Self {
        // An em dash, not an empty string: the readout is a label, and an empty one has no
        // frame at all, which is a walkthrough failure rather than a blank line.
        MenuLog(Signal::new("—".into()))
    }
}

fn menu_log() -> Signal<String> {
    // App-scoped, not page-scoped: the readout and the app menu both reach it, and a
    // scope-owned signal would die with whichever page created it, which is what wedged the
    // walkthrough's second and subsequent variants.
    MenuLog::app().0
}

/// The application menu bar (native NSMenu / GtkPopoverMenuBar / QMenuBar; app-bar overflow on Android;
/// UIMenuBuilder on iPadOS). Custom items carry keyboard shortcuts and update the shared `menu_log`;
/// the Edit menu uses standard roles so Cut/Copy/Paste target the focused control natively.
/// Installed reactively (docs/menus.md): the builder's localized reads re-run on a runtime
/// language change (the Preferences window's language picker), rebuilding the whole bar in
/// the new language.
pub(crate) fn install_app_menu() {
    app_menu(build_app_menu);
}

fn build_app_menu() -> Vec<MenuEntry> {
    let log = |what: String| move || menu_log().set(what.clone());
    // Localized menu names, resolved per install (the reactive builder re-resolves them on a
    // locale change). The `menu_log` readout composes from the same strings so it always
    // matches the visible menus; `menu_role` items are localized by the OS itself.
    // `report.pdf`/`budget.xlsx` are fixture file names (data, not prose) and stay raw.
    let file = crate::res::str::menu_file().format();
    let open = crate::res::str::menu_open().format();
    let recent = crate::res::str::menu_open_recent().format();
    let clear = crate::res::str::menu_clear_menu().format();
    let save = crate::res::str::menu_save().format();
    let save_as = crate::res::str::menu_save_as().format();
    let view = crate::res::str::menu_view().format();
    let reload = crate::res::str::menu_reload().format();
    let actual_size = crate::res::str::menu_actual_size().format();
    vec![
        // `.bar_role(...)` claims the platform's standard slot for this menu, which is what puts
        // File/Edit/View in the platform's own order and stops the backend adding its stock copy
        // beside them. The tag, not the title, identifies the slot: day's catalog and this app's
        // may translate the same menu differently (day's `day_view` is "Présentation", this app's
        // is "Affichage"), and a bar showing both is exactly the bug that taught us so.
        sub_menu(
            file.clone(),
            vec![
                // File ▸ New Window (⌘N; also the macOS tab-bar "+"): opens another
                // showcase shell through the `register_new_window` builder
                // (docs/windows.md); lowers disabled where no builder is registered.
                menu_role(MenuRole::NewWindow),
                menu_item(open.clone())
                    .key("o")
                    .action(log(format!("{file} ▸ {open}"))),
                // A nested submenu with keyboard shortcuts.
                sub_menu(
                    recent.clone(),
                    vec![
                        menu_item("report.pdf").action(log(format!("{recent} ▸ report.pdf"))),
                        menu_item("budget.xlsx").action(log(format!("{recent} ▸ budget.xlsx"))),
                        menu_separator(),
                        menu_item(clear.clone()).action(log(format!("{recent} ▸ {clear}"))),
                    ],
                ),
                menu_separator(),
                menu_item(save.clone())
                    .key("s")
                    .action(log(format!("{file} ▸ {save}"))),
                menu_item(save_as.clone())
                    .shortcut(Shortcut::primary("s").shift())
                    .action(log(format!("{file} ▸ {save_as}"))),
                menu_separator(),
                menu_role(MenuRole::CloseWindow),
                // Quit is a standard role: ⌘Q / Ctrl+Q, it exits the app and fires the
                // `WillTerminate` lifecycle phase (docs/lifecycle.md). macOS also keeps the
                // conventional Quit in the App menu.
                menu_role(MenuRole::Quit),
            ],
        )
        .bar_role(MenuBarRole::File),
        // Standard edit commands: native items that target the focused control (default shortcuts).
        sub_menu(
            crate::res::str::menu_edit(),
            vec![
                menu_role(MenuRole::Undo),
                menu_role(MenuRole::Redo),
                menu_separator(),
                menu_role(MenuRole::Cut),
                menu_role(MenuRole::Copy),
                menu_role(MenuRole::Paste),
                menu_role(MenuRole::SelectAll),
                menu_separator(),
                // The Content List page's row command, as the scaffold's Edit menu carries it
                // (src/pages/content_list): it acts on the front window's open item, and does
                // nothing when that window has none open.
                menu_item(crate::res::str::cmd_delete()).action(|| {
                    if let Some(items) = crate::pages::content_list::Scene::focused() {
                        items.delete_selected();
                    }
                }),
            ],
        )
        .bar_role(MenuBarRole::Edit),
        sub_menu(
            view.clone(),
            vec![
                // The Star command (commands.rs). Its title is the command's, so this item reads
                // "Star" or "Unstar" for the page that is showing; `app_menu` re-lowers
                // the bar when the starred set changes, which is what keeps it in step with the
                // toolbar button and the sidebar rows without any of them knowing about the
                // others. ⌘D / Ctrl+D, the platform's usual "bookmark this" key.
                //
                // The title carries the state here because "Star" / "Unstar" is the platform
                // idiom for a command whose two directions are one item, where the check mark
                // below is for a setting that is on or off. Both spellings are right; which one
                // an item wants is a question about the command, not about what the menu model
                // can express.
                crate::commands::star().menu_item(),
                crate::commands::screenshot().menu_item(),
                menu_separator(),
                // A plain on/off setting, with the platform's check mark: every string in
                // the app re-renders accented and expanded as this is toggled, live, because the
                // locale is a signal every binding reads.
                crate::commands::pseudo_locale_command().menu_item(),
                menu_separator(),
                // Appearance (commands.rs): the same three commands the toolbar's segmented
                // control carries. ⌘⌥1/2/3: the digits are the group's order, and ⌥ keeps them
                // clear of the tab-switching ⌘1..9 every desktop browser and editor already owns.
                sub_menu(
                    crate::res::str::menu_appearance(),
                    vec![
                        crate::commands::appearance_command(crate::commands::Appearance::Light)
                            .menu_item(),
                        crate::commands::appearance_command(crate::commands::Appearance::System)
                            .menu_item(),
                        crate::commands::appearance_command(crate::commands::Appearance::Dark)
                            .menu_item(),
                    ],
                ),
                menu_separator(),
                menu_item(reload.clone())
                    .key("r")
                    .action(log(format!("{view} ▸ {reload}"))),
                menu_item(actual_size.clone())
                    .key("0")
                    .action(log(format!("{view} ▸ {actual_size}"))),
                menu_separator(),
                menu_role(MenuRole::Fullscreen),
            ],
        )
        .bar_role(MenuBarRole::View),
        // A menu of its own for the recorder and the scripting page (docs/agent.md): neither a
        // File nor a View command, and burying a transport in another menu is how it stops being
        // found. No `bar_role`: there is no standard slot for it, so it takes an ordinary custom
        // menu. It is the only home for these commands: they act on the app's recording, not on
        // any page, so they earn no room on a page's bar.
        sub_menu(
            crate::res::str::menu_script(),
            vec![
                // ⌘⇧R / ⌘⇧P: the recording pair, shifted clear of View ▸ Reload (⌘R) and the
                // platform's Print (⌘P). Both titles carry their state, so one item is
                // Record ▸ Stop and the other Play ▸ Pause ▸ Resume.
                crate::commands::record().menu_item(),
                crate::commands::play_pause().menu_item(),
                menu_separator(),
                crate::commands::clear_recording().menu_item(),
                menu_separator(),
                menu_item(crate::res::str::toolbar_menu_open_scripting()).action(|| {
                    navigate_to(&crate::Section::Scripting);
                }),
                {
                    // Moved off the toolbar with the transport: it acts on the recording, and
                    // the Script menu is where the recording lives now.
                    menu_item(crate::res::str::toolbar_menu_copy_script())
                        .enabled(crate::pages::scripting::has_script)
                        .action(|| {
                            crate::pages::scripting::buf_signal()
                                .with(|t| day_part_clipboard::set_text(t));
                        })
                },
            ],
        ),
    ]
}

/// Menus & dialogs, the app's transient native surfaces in one place: the menu bar and
/// context menus (docs/menus.md), and the imperative dialogs (docs/dialogs.md), each in its own
/// themed section with a live result readout.
pub(crate) fn menus_page() -> AnyPiece {
    crate::widgets::page_cards(
        crate::res::str::nav_menus(),
        day::id!(menus_title),
        crate::gallery::balanced(
            2,
            vec![
                app_menu_section().any(),
                sharing_section().any(),
                commands_section().any(),
                context_section().any(),
                messages_section().any(),
                photo_section().any(),
                dialogs_section().any(),
            ],
        )
        .any(),
    )
    .any()
}

/// The incoming payload belongs to the app, so leaving this page does not discard a share.
#[derive(Clone, Copy)]
struct SharedReceipt(Signal<Option<String>>);

impl Ambient for SharedReceipt {
    fn create() -> Self {
        Self(Signal::new(None))
    }
}

pub(crate) fn install_share_receiver() {
    let received = SharedReceipt::app().0;
    day::on_shared_text(move |text| {
        received.set(Some(text.to_owned()));
        navigate_to(&crate::Section::Menus);
    });
    day::on_open_url(move |url| {
        if url.split_once(':').is_some_and(|(scheme, _)| {
            scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http")
        }) {
            received.set(Some(url.to_owned()));
            navigate_to(&crate::Section::Menus);
            true
        } else {
            false
        }
    });
}

fn sharing_section() -> impl Piece {
    use crate::res::str as t;
    // App-owned state survives a native chooser outliving the page that opened it.
    let last = menu_log();
    let received = SharedReceipt::app().0;
    let custom = capability(Cap::ShareActions) == Support::Native;
    let remember = move || last.set(t::share_demo_remembered().format());
    let clear = move || last.set(t::share_demo_cleared().format());
    crate::gallery::panel(
        t::share_demo_title(),
        (
            when(
                move || !custom,
                || crate::gallery::note(t::share_demo_fallback()),
            ),
            button(t::share_demo_open())
                .icon(crate::res::vectors::square_and_arrow_up.symbol())
                .enabled(share_support() != Support::Unsupported)
                .id(day::id!(share_demo_open))
                .action(move || {
                    if !Share::url("https://daybrite.dev")
                        .title(t::app_title().format())
                        .action(
                            share_action(t::share_demo_remember())
                                .symbol(crate::res::vectors::book.symbol())
                                .action(remember),
                        )
                        .action(
                            share_action(t::share_demo_clear())
                                .symbol(crate::res::vectors::clock_arrow_circlepath.symbol())
                                .action(clear),
                        )
                        .anchor(day::id!(share_demo_open))
                        .present()
                    {
                        last.set(t::share_demo_failed().format());
                    }
                }),
            when(
                move || !custom,
                move || {
                    row((
                        button(t::share_demo_remember())
                            .action(remember)
                            .id(day::id!(share_demo_remember)),
                        button(t::share_demo_clear())
                            .action(clear)
                            .id(day::id!(share_demo_clear)),
                    ))
                    .spacing(Space::S)
                    .fit(RowFit::Wrap { run_spacing: 8.0 })
                },
            ),
            // Only Android hands this app what another app shares.
            when(
                || cfg!(target_os = "android"),
                || crate::gallery::note(t::share_demo_receive_hint()),
            ),
            label(move || {
                received
                    .get()
                    .unwrap_or_else(|| t::share_demo_none().format())
            })
            .id(day::id!(share_demo_received)),
        ),
    )
}

/// The app-menu section: a live readout of the last action fired from the menu bar (or the
/// context menu below), plus the keyboard-shortcut hint.
fn app_menu_section() -> impl Piece {
    crate::gallery::panel(
        crate::res::str::menus_appmenu_section(),
        (labeled(
            crate::res::str::menus_last(),
            label(move || menu_log().get()).id(day::id!(menus_last)),
        ),),
    )
}

/// The context-menu section: a visually delineated target the user secondary-clicks
/// (long-presses on mobile), with a nested submenu, a separator, and a standard role.
fn context_section() -> impl Piece {
    // Localized like the app menu above; the log readout composes from the same strings.
    let log = |what: String| move || menu_log().set(what.clone());
    let context = crate::res::str::menu_context().format();
    let rename = crate::res::str::menu_rename().format();
    let duplicate = crate::res::str::menu_duplicate().format();
    let move_to = crate::res::str::menu_move_to().format();
    let inbox = crate::res::str::menu_inbox().format();
    let archive = crate::res::str::menu_archive().format();
    let delete = crate::res::str::delete().format();
    // Order matters: `.background`/`.corner_radius` build the pill container (a native
    // view), and `.context_menu` after them attaches to that container, so the whole padded
    // pill is the right-click / long-press surface rather than only the label's text run.
    crate::gallery::panel(
        crate::res::str::menus_context_section(),
        (label(crate::res::str::menus_target())
            .padding(Space::XL)
            // A translucent brand-blue wash: tinted enough to read as "this spot is interactive"
            // over both the light and dark grounds.
            .background(Color::rgba(0.184, 0.435, 0.871, 0.13))
            .corner_radius(10.0)
            .id(day::id!(menus_context_target))
            .context_menu(vec![
                menu_item(rename.clone()).action(log(format!("{context} ▸ {rename}"))),
                menu_item(duplicate.clone())
                    .key("d")
                    .action(log(format!("{context} ▸ {duplicate}"))),
                menu_separator(),
                sub_menu(
                    move_to.clone(),
                    vec![
                        menu_item(inbox.clone())
                            .action(log(format!("{context} ▸ {move_to} ▸ {inbox}"))),
                        menu_item(archive.clone())
                            .action(log(format!("{context} ▸ {move_to} ▸ {archive}"))),
                    ],
                ),
                menu_separator(),
                menu_role(MenuRole::Copy),
                menu_item(delete.clone())
                    .shortcut(Shortcut::plain("Delete"))
                    .action(log(format!("{context} ▸ {delete}"))),
            ]),),
    )
}

/// Per-row menus (docs/menus.md): every message row carries its own context menu, so the
/// action names the row it came from, the mail-list idiom. The senders are fixture
/// data (like the file names above) and stay raw; everything the user reads as UI is
/// localized.
fn messages_section() -> impl Piece {
    let log = |what: String| move || menu_log().set(what.clone());
    let reply = crate::res::str::menu_reply().format();
    let forward = crate::res::str::menu_forward().format();
    let archive = crate::res::str::menu_archive().format();
    let delete = crate::res::str::delete().format();
    let message_row = move |i: usize, sender: &'static str, subject: String| {
        let menu = vec![
            menu_item(reply.clone()).action(log(format!("{reply} ▸ {sender}"))),
            menu_item(forward.clone()).action(log(format!("{forward} ▸ {sender}"))),
            menu_separator(),
            menu_item(archive.clone()).action(log(format!("{archive} ▸ {sender}"))),
            menu_item(delete.clone()).action(log(format!("{delete} ▸ {sender}"))),
        ];
        column((label(sender), label(subject).font(Font::Footnote)))
            .spacing(2.0)
            .padding(Insets::symmetric(14.0, 10.0))
            .background(Color::rgba(0.5, 0.5, 0.5, 0.10))
            .corner_radius(8.0)
            .id(day::id!(menus_message, i))
            .context_menu(menu)
    };
    crate::gallery::panel(
        crate::res::str::menus_messages_section(),
        (column((
            message_row(0, "Maya Chen", crate::res::str::msg_subject_one().format()),
            message_row(
                1,
                "Tomás Rivera",
                crate::res::str::msg_subject_two().format(),
            ),
            message_row(
                2,
                "Aiko Tanaka",
                crate::res::str::msg_subject_three().format(),
            ),
        ))
        .spacing(Space::S),),
    )
}

/// A media card with the sharing-flavored menu every photo grid grows eventually. The
/// context target is the image itself (the decorator attaches to whatever piece it follows).
fn photo_section() -> impl Piece {
    let log = |what: String| move || menu_log().set(what.clone());
    let share = crate::res::str::menu_share().format();
    let copy_image = crate::res::str::menu_copy_image().format();
    let save_image = crate::res::str::menu_save_image().format();
    let info = crate::res::str::menu_get_info().format();
    crate::gallery::panel(
        crate::res::str::menus_photo_section(),
        (image(crate::res::images::day_logo)
            .a11y(|a| a.label(crate::res::str::menus_photo_label()))
            .frame(96.0, 96.0)
            .corner_radius(12.0)
            .id(day::id!(menus_photo_target))
            .context_menu(vec![
                menu_item(share.clone()).action(log(share.clone())),
                menu_item(copy_image.clone()).action(log(copy_image.clone())),
                menu_item(save_image.clone()).action(log(save_image.clone())),
                menu_separator(),
                menu_item(info.clone()).action(log(info.clone())),
            ]),),
    )
}

/// Imperative dialogs (docs/dialogs.md): each button opens a native dialog from within an
/// async task and writes a fixed result token to `modal-result` (locale-independent so the
/// walkthrough can assert it).
fn dialogs_section() -> impl Piece {
    let last = Signal::new(String::new());
    crate::gallery::panel(
        crate::res::str::menus_dialogs_section(),
        (
            row((
                button(crate::res::str::modal_alert())
                    .action(move || {
                        day::task(async move {
                            alert(crate::res::str::alert_title())
                                .message(crate::res::str::alert_body())
                                .button(crate::res::str::ok(), ())
                                .present()
                                .await;
                            last.set("alert-ok".into());
                        });
                    })
                    .prominent()
                    .id(day::id!(btn_alert)),
                button(crate::res::str::modal_confirm())
                    .bordered()
                    .action(move || {
                        day::task(async move {
                            let ok = confirm(crate::res::str::confirm_title())
                                .message(crate::res::str::confirm_body())
                                .await;
                            last.set(if ok { "confirm-yes" } else { "confirm-no" }.into());
                        });
                    })
                    .id(day::id!(btn_confirm)),
                button(crate::res::str::modal_delete())
                    .action(move || {
                        day::task(async move {
                            let ok = confirm(crate::res::str::delete_title())
                                .message(crate::res::str::delete_body())
                                .confirm_label(crate::res::str::delete())
                                .destructive()
                                .await;
                            last.set(if ok { "delete-yes" } else { "delete-no" }.into());
                        });
                    })
                    .destructive()
                    .id(day::id!(btn_delete)),
            ))
            .spacing(Space::S),
            row((
                button(crate::res::str::modal_sheet())
                    .bordered()
                    .action(move || {
                        day::task(async move {
                            let choice = Alert::new(crate::res::str::flavor_title())
                                .sheet()
                                .button(crate::res::str::vanilla(), 0i64)
                                .button(crate::res::str::pistachio(), 1i64)
                                .cancel(crate::res::str::cancel())
                                .present()
                                .await;
                            last.set(match choice {
                                Some(i) => format!("sheet-{i}"),
                                None => "sheet-cancel".into(),
                            });
                        });
                    })
                    .id(day::id!(btn_sheet)),
                button(crate::res::str::modal_prompt())
                    .bordered()
                    .action(move || {
                        day::task(async move {
                            let name = prompt(crate::res::str::name_placeholder()).await;
                            last.set(match name {
                                Some(t) => format!("prompt-{t}"),
                                None => "prompt-none".into(),
                            });
                        });
                    })
                    .id(day::id!(btn_prompt)),
            ))
            .spacing(Space::S),
            labeled(
                crate::res::str::modal_result_label(),
                label(move || {
                    let v = last.get();
                    if v.is_empty() { "—".into() } else { v }
                })
                .id(day::id!(modal_result)),
            ),
        ),
    )
}

/// One definition per operation, presented as content buttons, a context menu, and toolbar items.
fn commands_section() -> impl Piece {
    let count = Signal::new(0i64);
    let add = Command::new(
        day::id!(command_add),
        crate::res::str::commands_add(),
        move || count.update(|n| *n += 1),
    )
    .enabled(move || count.get() < 3)
    .icon(crate::res::vectors::plus.symbol());
    let reset = Command::new(
        day::id!(command_reset),
        crate::res::str::anim_reset_label(),
        move || count.set(0),
    )
    .enabled(move || count.get() != 0)
    .icon(crate::res::vectors::arrow_clockwise.symbol());
    let (menu_add, menu_reset) = (add.clone(), reset.clone());
    crate::gallery::panel(
        crate::res::str::commands_title(),
        (
            label(move || count.get().to_string())
                .tabular()
                .id(day::id!(commands_count)),
            row((
                add.button().grow(Dimension::Width),
                reset.button().grow(Dimension::Width),
            ))
            .spacing(10.0),
            label(crate::res::str::menus_target())
                .padding(Space::L)
                .id(day::id!(commands_context))
                .context_menu(move || vec![menu_add.menu_item(), menu_reset.menu_item()]),
        ),
    )
    .id(day::id!(commands_demo))
    .toolbar(move || {
        vec![
            add.toolbar_item().id(day::id!(command_add_toolbar)),
            reset.toolbar_item().id(day::id!(command_reset_toolbar)),
        ]
    })
}
