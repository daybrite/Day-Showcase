use std::cell::RefCell;
use std::rc::Rc;

use day::prelude::*;
use day_part_haptics::Haptic;
use day_part_local_notify::{Channel, Importance, Notification, Trigger};
use day_part_sound::{AssetName, Play};

// Platform services (docs/clipboard.md, docs/prefs.md, docs/sound.md, docs/haptics.md,
// docs/files.md, docs/notify.md, docs/bridge.md): the headless parts that do something with the
// OS, one card each, on three pages.

/// Notifications & badge: a local notification through the OS, its permission, and the app
/// icon's badge.
pub(crate) fn notify_page() -> AnyPiece {
    crate::widgets::page_cards(
        crate::res::str::nav_notify_badge(),
        day::id!(notify_page_title),
        crate::gallery::deck(2, vec![notify_section().any(), badge_section().any()]).any(),
    )
    .any()
}

/// Speech, sound & haptics: the parts that talk to the person, meaning the platform's voice, its
/// sound engine, and its haptic engine.
pub(crate) fn speech_page() -> AnyPiece {
    crate::widgets::page_cards(
        crate::res::str::nav_speech_haptics(),
        day::id!(speech_title),
        crate::gallery::balanced(
            2,
            vec![
                speech_section().any(),
                sound_section().any(),
                haptics_section().any(),
            ],
        )
        .any(),
    )
    .any()
}

/// Files & storage: the clipboard, key-value preferences, the native file pickers, and the
/// app-local file store (OPFS on the web).
pub(crate) fn files_page() -> AnyPiece {
    crate::widgets::page_cards(
        crate::res::str::nav_files_storage(),
        day::id!(files_title),
        crate::gallery::balanced(
            2,
            vec![
                clipboard_section().any(),
                prefs_section(),
                files_section().any(),
                storage_section().any(),
            ],
        )
        .any(),
    )
    .any()
}

/// Text to speech (docs/bridge.md): day-part-speech is daybridge's reference part, one Rust API
/// whose implementation is Swift on Apple, Java on Android, ArkTS on HarmonyOS, JavaScript on the
/// web, C++ (SAPI) on Windows, and C on Linux, all declared in one file. This section is the
/// simplest thing that proves a bridged call ran: type a line (or take the placeholder's) and
/// the device says it.
///
/// `available()` reports what this target's arm promises, so the label is the right answer on a
/// target with no arm (Unsupported) or a partial one (HarmonyOS, whose voices are zh-CN only).
///
/// The state line is the callback tier at work (docs/bridge.md "Callbacks"): `speak_future`
/// resolves when the engine reports the end of the utterance, so "Speaking…" holds exactly as
/// long as the voice does and then says how it ended: finished, or stopped by the Stop button.
fn speech_section() -> impl Piece {
    // Empty means "say the localized sample", which is exactly what the placeholder shows.
    let phrase = Signal::new(String::new());
    // What the engine is doing, in the user's words; empty until the first tap.
    let state = Signal::new(String::new());
    let support = crate::support::speech();
    let support_text = match support {
        Support::Native => crate::res::str::speech_native(),
        Support::Emulated => crate::res::str::speech_emulated(),
        Support::Unsupported => crate::res::str::speech_unsupported(),
    };

    crate::gallery::panel(
        crate::res::str::speech_title(),
        (
            crate::widgets::support_message(day::id!(speech_support), support_text),
            text_field(phrase)
                .placeholder(crate::res::str::speech_phrase())
                .a11y(|a| a.label(crate::res::str::speech_phrase_label()))
                .id(day::id!(speech_text)),
            row((
                button(crate::res::str::speech_speak())
                    .action(move || {
                        let typed = phrase.with(|t| t.trim().to_string());
                        let text = if typed.is_empty() {
                            crate::res::str::speech_phrase().format()
                        } else {
                            typed
                        };
                        // The future starts the utterance at once and resumes on the UI thread
                        // when the engine reports its end (docs/async.md), so the state is a plain
                        // signal write on both sides of the await. An `Unsupported` here is the
                        // fallback arm answering, which the support label above already said.
                        state.set(crate::res::str::speech_state_speaking().format());
                        day::task(async move {
                            let ended = day_part_speech::speak_future(&text).await;
                            state.set(match ended {
                                Ok(day_part_speech::SpeechEnd::Finished)
                                | Ok(day_part_speech::SpeechEnd::Unobserved) => {
                                    crate::res::str::speech_state_finished().format()
                                }
                                Ok(day_part_speech::SpeechEnd::Stopped) => {
                                    crate::res::str::speech_state_stopped().format()
                                }
                                Err(e) => e.to_string(),
                            });
                        });
                    })
                    .prominent()
                    .id(day::id!(speech_speak)),
                button(crate::res::str::speech_stop())
                    .bordered()
                    .action(day_part_speech::stop)
                    .id(day::id!(speech_stop)),
            ))
            .spacing(Space::S),
            label(move || state.get())
                .font(Font::Footnote)
                .id(day::id!(speech_state)),
        ),
    )
}

fn clipboard_section() -> impl Piece {
    let draft = Signal::new(String::new());
    let pasted = Signal::new(String::new());
    let status = Signal::new(crate::res::str::clipboard_idle().format());
    crate::gallery::panel(
        crate::res::str::nav_clipboard(),
        (
            text_field(draft)
                .placeholder(crate::res::str::clipboard_placeholder())
                .a11y(|a| a.label(crate::res::str::clipboard_field_label()))
                .id(day::id!(clipboard_field)),
            row((
                button(crate::res::str::clipboard_copy())
                    .action(move || {
                        let ok = draft.with(|t| day_part_clipboard::set_text(t));
                        let msg = if ok {
                            crate::res::str::clipboard_copied()
                        } else {
                            crate::res::str::clipboard_copy_failed()
                        };
                        status.set(msg.format());
                    })
                    .prominent()
                    .id(day::id!(clipboard_copy)),
                button(crate::res::str::clipboard_paste())
                    .bordered()
                    .action(move || match day_part_clipboard::get_text() {
                        Some(text) => {
                            pasted.set(text);
                            status.set(crate::res::str::clipboard_pasted().format());
                        }
                        None => status.set(crate::res::str::clipboard_empty().format()),
                    })
                    .id(day::id!(clipboard_paste)),
                label(move || status.get()).id(day::id!(clipboard_status)),
            ))
            .spacing(Space::S),
            label(move || pasted.get()).id(day::id!(clipboard_pasted)),
        ),
    )
}

/// The store key of the card's switch, which `day::prefs::bind` reads and writes.
const TRACKING_KEY: &str = "showcase.prefs.tracking";

/// The card's note. A `Pref` persists every write to its signal, so the field bound to it
/// saves on each keystroke.
static NOTE: day::prefs::Pref<String> = day::prefs::Pref::new("showcase.prefs.note", String::new);

/// How many times the app has been launched, this launch included.
static LAUNCHES: day::prefs::Pref<u64> = day::prefs::Pref::new("showcase.prefs.launches", || 0);

/// Counts this launch in [`LAUNCHES`], once per process however often it is called. The app's
/// root calls it, so every launch counts whether or not the page is opened.
pub(crate) fn count_launch() {
    static COUNTED: std::sync::Once = std::sync::Once::new();
    COUNTED.call_once(|| LAUNCHES.set(LAUNCHES.get_untracked() + 1));
}

/// Preferences (docs/prefs.md): a switch bound to the store with `bind`, a note held by a typed
/// `Pref<String>`, and a launch count held by a `Pref<u64>`.
///
/// The three values persist on every target, since surviving a relaunch is what the card shows.
/// That differs from the Controls page, whose state persists on the web only so that a native run
/// starts fresh. A script stays independent of earlier runs by tapping Reset first: it returns
/// the switch and the note to their defaults and starts the count again at this launch.
fn prefs_section() -> AnyPiece {
    count_launch();
    let tracking = Signal::new(false);
    day::prefs::bind(TRACKING_KEY, tracking);
    let note = NOTE.signal();
    // What the store holds for the note. The read runs in a task, after the write that the
    // note's change triggers, so the readout is the store's answer and not the signal's.
    let stored = Signal::new(day::prefs::get(NOTE.key()));
    // The pending read stops with the page, so it never writes a disposed signal.
    let reading: Rc<RefCell<Option<day::TaskHandle>>> = Rc::default();
    watch(move || note.get(), {
        let reading = reading.clone();
        move |_, _| {
            let read = day::task(async move { stored.set(day::prefs::get(NOTE.key())) });
            if let Some(earlier) = reading.borrow_mut().replace(read) {
                earlier.abort();
            }
        }
    });
    Scope::current().on_cleanup(move || {
        if let Some(read) = reading.borrow_mut().take() {
            read.abort();
        }
    });
    crate::gallery::panel(
        crate::res::str::nav_prefs(),
        (
            labeled(
                crate::res::str::prefs_tracking(),
                toggle(tracking).id(day::id!(prefs_toggle)),
            ),
            labeled(
                crate::res::str::prefs_note_label(),
                text_field(note)
                    .placeholder(crate::res::str::prefs_placeholder())
                    .id(day::id!(prefs_field)),
            ),
            labeled(
                crate::res::str::prefs_value_label(),
                label(move || {
                    stored
                        .get()
                        .unwrap_or_else(|| crate::res::str::prefs_empty().format())
                })
                .id(day::id!(prefs_value)),
            ),
            labeled(
                crate::res::str::prefs_launches(),
                label(|| LAUNCHES.get().to_string())
                    .tabular()
                    .id(day::id!(prefs_launches)),
            ),
            button(crate::res::str::prefs_reset())
                .action(move || {
                    tracking.set(false);
                    day::prefs::remove(TRACKING_KEY);
                    NOTE.reset();
                    LAUNCHES.set(1);
                })
                .destructive()
                .id(day::id!(prefs_reset)),
        ),
    )
    .id(day::id!(prefs_card))
    .any()
}

/// One button that plays a bundled clip at `pan` and shows the part's record of the play in
/// `#sound-last-played`.
fn sound_button(
    id: day::ElementId,
    title: LocalizedText,
    clip: AssetName,
    pan: f32,
    last: Signal<String>,
) -> impl Piece + use<> {
    button(title)
        .bordered()
        .action(move || {
            day_part_sound::play_with(
                &clip,
                Play {
                    pan,
                    ..Play::default()
                },
            );
            // What the part recorded rather than what was asked, so the readout proves the call
            // arrived (docs/sound.md: a play counts once it passes the switch and the volume).
            if let Some(played) = day_part_sound::recent().pop() {
                last.set(crate::res::str::sound_last_played(played).format());
            }
        })
        .id(id)
        .grow(Dimension::Width)
}

/// Sound effects: six bundled clips, one clip panned across the stereo field, the master volume
/// every play is scaled by, and a clip that loops until its switch goes off.
fn sound_section() -> impl Piece {
    use crate::res::assets::sounds;
    let last = Signal::new(crate::res::str::sound_none().format());
    let volume = Signal::new(f64::from(day_part_sound::volume()));
    Effect::new(move || day_part_sound::set_volume(volume.get() as f32));
    // Decoded ahead, so the first tap sounds at once.
    day_part_sound::preload(&[
        sounds::click_wav,
        sounds::confirm_wav,
        sounds::error_wav,
        sounds::glass_wav,
        sounds::card_wav,
        sounds::jingle_wav,
        sounds::hum_wav,
    ]);

    // A loop sounds for as long as its `Loop` handle lives (docs/sound.md "Loops"): the switch
    // makes the handle and drops it, the slider retunes it, and leaving the page drops it too.
    let looping = Signal::new(false);
    let loop_volume = Signal::new(0.5);
    let looping_now = Signal::new(crate::res::str::sound_looping_none().format());
    let hum: Rc<RefCell<Option<day_part_sound::Loop>>> = Rc::new(RefCell::new(None));
    Effect::new({
        let hum = hum.clone();
        move || {
            if !looping.get() {
                hum.borrow_mut().take();
            } else if hum.borrow().is_none() {
                let level = loop_volume.get_untracked() as f32;
                *hum.borrow_mut() =
                    Some(day_part_sound::play_loop(&sounds::hum_wav, Play::at(level)));
            }
            // What the part says is looping rather than what the switch asked for, so the
            // readout proves the call arrived.
            looping_now.set(match day_part_sound::loops().pop() {
                Some(clip) => crate::res::str::sound_looping_clip(clip).format(),
                None => crate::res::str::sound_looping_none().format(),
            });
        }
    });
    Effect::new({
        let hum = hum.clone();
        move || {
            let level = loop_volume.get() as f32;
            if let Some(hum) = hum.borrow().as_ref() {
                hum.set_volume(level);
            }
        }
    });
    Scope::current().on_cleanup(move || drop(hum.borrow_mut().take()));
    let clip = |id, title, clip| sound_button(id, title, clip, 0.0, last);
    let panned = |id, title, pan| sound_button(id, title, sounds::glass_wav, pan, last);
    crate::gallery::panel(
        crate::res::str::nav_sound(),
        (
            crate::widgets::support_banner(crate::support::sound()),
            // Equal-width cells, as in the haptics grid below.
            grid((
                grid_row((
                    clip(
                        day::id!(sound_click),
                        crate::res::str::sound_click(),
                        sounds::click_wav,
                    ),
                    clip(
                        day::id!(sound_confirm),
                        crate::res::str::sound_confirm(),
                        sounds::confirm_wav,
                    ),
                    clip(
                        day::id!(sound_error),
                        crate::res::str::sound_error(),
                        sounds::error_wav,
                    ),
                )),
                grid_row((
                    clip(
                        day::id!(sound_glass),
                        crate::res::str::sound_glass(),
                        sounds::glass_wav,
                    ),
                    clip(
                        day::id!(sound_card),
                        crate::res::str::sound_card(),
                        sounds::card_wav,
                    ),
                    clip(
                        day::id!(sound_jingle),
                        crate::res::str::sound_jingle(),
                        sounds::jingle_wav,
                    ),
                )),
            ))
            .spacing(Space::S),
            crate::gallery::note(crate::res::str::sound_pan_caption()),
            grid((grid_row((
                panned(day::id!(sound_left), crate::res::str::sound_left(), -1.0),
                panned(day::id!(sound_center), crate::res::str::sound_center(), 0.0),
                panned(day::id!(sound_right), crate::res::str::sound_right(), 1.0),
            )),))
            .spacing(Space::S),
            labeled(
                crate::res::str::sound_volume(),
                slider(volume).range(0.0..=1.0).id(day::id!(sound_volume)),
            ),
            labeled(
                crate::res::str::sound_last(),
                label(move || last.get()).id(day::id!(sound_last_played)),
            ),
            labeled(
                crate::res::str::sound_loop(),
                toggle(looping).id(day::id!(sound_loop)),
            ),
            labeled(
                crate::res::str::sound_loop_volume(),
                slider(loop_volume)
                    .range(0.0..=1.0)
                    .id(day::id!(sound_loop_volume)),
            ),
            labeled(
                crate::res::str::sound_looping(),
                label(move || looping_now.get()).id(day::id!(sound_looping)),
            ),
        ),
    )
}

/// One button that plays a haptic and records the style name into `#haptics-last-played`.
fn haptic_button(
    id: day::ElementId,
    title: LocalizedText,
    h: Haptic,
    playing: Signal<bool>,
    last: Signal<String>,
) -> impl Piece + use<> {
    button(title)
        .bordered()
        // A single tap fired mid-song would land inside the rhythm and read as part of it, so every
        // haptic control greys out for the duration. The native control does the greying.
        .enabled(move || !playing.get())
        .action(move || {
            day_part_haptics::play(h);
            last.set(crate::res::str::haptics_last_played(format!("{h:?}")).format());
        })
        .id(id)
        // `.grow(Dimension::Width)` is what makes the grid column flexible. With every cell flexible the layout
        // splits the leftover width evenly between the columns (docs/grid.md §3), so the buttons
        // come out identical whatever the label length or screen width. That is the reason a
        // `row` was wrong here: it sized each button to its own text and ran off the edge.
        .grow(Dimension::Width)
}

/// One step of a haptic "song": wait `delay_ms`, then fire `haptic`.
type Beat = (u32, Haptic);

/// Play a timed sequence on `day::task` (docs/async.md), which polls on the UI thread, where
/// `day_part_haptics::play` has to be called anyway, so no thread hop is needed. `playing` guards
/// against a second tap overlapping the first, which would garble the rhythm into noise.
fn play_song(
    name: &'static str,
    beats: &'static [Beat],
    playing: Signal<bool>,
    last: Signal<String>,
) {
    if playing.get() {
        return;
    }
    playing.set(true);
    last.set(crate::res::str::haptics_last_played(name.to_string()).format());
    day::task(async move {
        for (delay, h) in beats {
            day::sleep(*delay).await;
            day_part_haptics::play(*h);
        }
        playing.set(false);
    });
}

// The songs.
//
// Tempo grid. The beats are written against 120 BPM rather than in ad-hoc milliseconds, because
// that is what separates a rhythm from a list of buzzes: repetition on a grid is what the ear
// (and the hand) hears as musical. Accelerandos leave the grid, which is why those runs carry
// explicit millisecond gaps.
//
// Dynamic range, and what varies per platform. iOS maps the seven styles onto three
// impact intensities plus three multi-tap notification patterns, so all seven feel distinct.
// Android collapses them: Light/Selection are both EFFECT_TICK, Heavy and Warning are both
// EFFECT_HEAVY_CLICK, Success and Error are both EFFECT_DOUBLE_CLICK. So the palette these
// songs compose against is four sensations (tick (quietest), click, heavy click (loudest single
// hit), and double click (the accent)), and the contrast is built from Selection/Light against
// Heavy, with Error reserved for phrase-ending crashes. Leaning on Warning-vs-Heavy would have
// sounded like a difference on iPhone and like nothing at all on a Pixel.
//
// A notification-style haptic (Success/Error) plays its own multi-tap pattern over ~150-300 ms, so
// nothing is scheduled tight behind one; it would collide rather than syncopate.

/// Quarter note at 120 BPM.
const Q: u32 = 500;
/// Eighth.
const E: u32 = 250;
/// Sixteenth.
const S: u32 = 125;
/// Thirty-second, around the floor where the engine still resolves separate taps rather than
/// smearing them into one buzz.
const T: u32 = 63;

/// 5.6 s. The Duolingo shape: a pickup that rises into a downbeat, a two-bar phrase answered by a
/// denser repeat, a crash, and a resolve. Maximum contrast: near-silent Selection ticks a beat
/// away from full Heavy hits.
const CELEBRATION: &[Beat] = &[
    // Pickup: three rising sixteenths into the bar line.
    (0, Haptic::Selection),
    (S, Haptic::Light),
    (S, Haptic::Medium),
    (S, Haptic::Heavy), // downbeat, full force
    (E, Haptic::Light),
    (S, Haptic::Selection),
    (S, Haptic::Light),
    (E, Haptic::Heavy), // beat 2
    (E, Haptic::Selection),
    (T, Haptic::Selection),
    (T, Haptic::Selection),
    (E, Haptic::Heavy),
    (S, Haptic::Medium),
    (S, Haptic::Heavy),
    (E, Haptic::Success), // phrase accent
    // Second bar: same skeleton, twice the density.
    (Q, Haptic::Heavy),
    (T, Haptic::Light),
    (T, Haptic::Light),
    (T, Haptic::Light),
    (E, Haptic::Heavy),
    (T, Haptic::Light),
    (T, Haptic::Light),
    (T, Haptic::Light),
    (E, Haptic::Heavy),
    (E, Haptic::Heavy),
    (E, Haptic::Error), // crash
    (Q, Haptic::Success),
    (E, Haptic::Selection),
    (E, Haptic::Selection),
    (Q, Haptic::Success),
];

/// 7.5 s. A riser and a drop. The pulse accelerates from a quarter note to a near-continuous buzz
/// while the intensity climbs tick → click → heavy, then everything stops dead for most of a second
/// before the hit lands. The silence is the loudest part.
const LEVEL_UP: &[Beat] = &[
    (0, Haptic::Selection),
    (Q, Haptic::Selection),
    (450, Haptic::Light),
    (400, Haptic::Light),
    (350, Haptic::Medium),
    (300, Haptic::Medium),
    (260, Haptic::Medium),
    (220, Haptic::Heavy),
    (190, Haptic::Heavy),
    (160, Haptic::Heavy),
    (135, Haptic::Heavy),
    (115, Haptic::Heavy),
    (100, Haptic::Heavy),
    (85, Haptic::Heavy),
    (75, Haptic::Heavy),
    (65, Haptic::Heavy),
    (58, Haptic::Heavy),
    (52, Haptic::Heavy),
    (48, Haptic::Heavy),
    (45, Haptic::Heavy),
    (45, Haptic::Heavy),
    (45, Haptic::Heavy),
    // The drop: dead air, then the biggest thing the platform has.
    (750, Haptic::Error),
    (Q, Haptic::Heavy),
    (E, Haptic::Heavy),
    (E, Haptic::Heavy),
    // Fanfare, back on the grid.
    (Q, Haptic::Success),
    (E, Haptic::Medium),
    (E, Haptic::Heavy),
    (Q, Haptic::Success),
    (Q, Haptic::Error),
];

/// 8.0 s. Resting pulse, exertion, panic, flatline, one last beat. The widest dynamic swing of the
/// four: a 12-tick flatline buzz at the noise floor sits directly between full-force Heavy pairs.
const HEARTBEAT: &[Beat] = &[
    // At rest: lub-dub, slow.
    (0, Haptic::Heavy),
    (180, Haptic::Medium),
    (900, Haptic::Heavy),
    (180, Haptic::Medium),
    (820, Haptic::Heavy),
    (170, Haptic::Medium),
    // Quickening.
    (680, Haptic::Heavy),
    (160, Haptic::Medium),
    (560, Haptic::Heavy),
    (150, Haptic::Medium),
    (460, Haptic::Heavy),
    (140, Haptic::Medium),
    (380, Haptic::Heavy),
    (130, Haptic::Medium),
    // Panic: both halves of the beat at full force.
    (300, Haptic::Heavy),
    (120, Haptic::Heavy),
    (240, Haptic::Heavy),
    (110, Haptic::Heavy),
    (200, Haptic::Heavy),
    (100, Haptic::Heavy),
    // Flatline: the quietest sensation the platform has, held.
    (280, Haptic::Selection),
    (55, Haptic::Selection),
    (55, Haptic::Selection),
    (55, Haptic::Selection),
    (55, Haptic::Selection),
    (55, Haptic::Selection),
    (55, Haptic::Selection),
    (55, Haptic::Selection),
    (55, Haptic::Selection),
    // One last beat, then release.
    (620, Haptic::Heavy),
    (700, Haptic::Success),
];

/// 5.4 s. A fall and a climb, mirrored: heavy hits tumble away into a near-continuous tick, hold
/// at the bottom, then rebuild (decelerating as they intensify) into a crash.
const CASCADE: &[Beat] = &[
    // Fall: loud and slow to quiet and fast.
    (0, Haptic::Heavy),
    (E, Haptic::Heavy),
    (S + T, Haptic::Medium),
    (S, Haptic::Medium),
    (100, Haptic::Light),
    (85, Haptic::Light),
    (70, Haptic::Selection),
    (60, Haptic::Selection),
    (52, Haptic::Selection),
    (46, Haptic::Selection),
    (42, Haptic::Selection),
    (40, Haptic::Selection),
    (40, Haptic::Selection),
    (40, Haptic::Selection),
    // Bottom of the arc.
    (Q, Haptic::Selection),
    // Climb: the fall run backwards, slowing down as it gets heavier.
    (42, Haptic::Selection),
    (48, Haptic::Selection),
    (58, Haptic::Light),
    (72, Haptic::Light),
    (92, Haptic::Medium),
    (118, Haptic::Medium),
    (150, Haptic::Heavy),
    (195, Haptic::Heavy),
    (250, Haptic::Heavy),
    (E, Haptic::Error),
    // Second fall, heavier and shorter: the pattern the ear now expects, delivered harder.
    (Q, Haptic::Heavy),
    (S, Haptic::Heavy),
    (S, Haptic::Heavy),
    (100, Haptic::Medium),
    (80, Haptic::Medium),
    (65, Haptic::Light),
    (52, Haptic::Selection),
    (44, Haptic::Selection),
    (40, Haptic::Selection),
    (40, Haptic::Selection),
    (40, Haptic::Selection),
    (E, Haptic::Heavy),
    (S, Haptic::Heavy),
    (S, Haptic::Heavy),
    (E, Haptic::Error),
    (Q, Haptic::Success),
];

fn haptics_section() -> impl Piece {
    let last = Signal::new(crate::res::str::haptics_none().format());
    let playing = Signal::new(false);
    // Report whether this platform has a haptic engine (each branch a full `tr(...)` for `day lint`).
    let supported = if day_part_haptics::is_supported() {
        crate::res::str::haptics_supported_yes()
    } else {
        crate::res::str::haptics_supported_no()
    };
    crate::gallery::panel(
        crate::res::str::nav_haptics(),
        (
            crate::widgets::support_banner(crate::support::haptics()),
            label(supported)
                .font(Font::Footnote)
                .id(day::id!(haptics_supported)),
            // A grid, not rows: every cell is `grow_w`, so all three columns are flexible and the
            // layout divides the width evenly between them. Buttons stay the same size and none can
            // overflow, whatever the label or the screen. The trailing `spacer()`s are inert cells that
            // hold the last row's columns open so its buttons match the rows above.
            grid((
                grid_row((
                    haptic_button(
                        day::id!(haptics_light),
                        crate::res::str::haptics_light(),
                        Haptic::Light,
                        playing,
                        last,
                    ),
                    haptic_button(
                        day::id!(haptics_medium),
                        crate::res::str::haptics_medium(),
                        Haptic::Medium,
                        playing,
                        last,
                    ),
                    haptic_button(
                        day::id!(haptics_heavy),
                        crate::res::str::haptics_heavy(),
                        Haptic::Heavy,
                        playing,
                        last,
                    ),
                )),
                grid_row((
                    haptic_button(
                        day::id!(haptics_success),
                        crate::res::str::haptics_success(),
                        Haptic::Success,
                        playing,
                        last,
                    ),
                    haptic_button(
                        day::id!(haptics_warning),
                        crate::res::str::haptics_warning(),
                        Haptic::Warning,
                        playing,
                        last,
                    ),
                    haptic_button(
                        day::id!(haptics_error),
                        crate::res::str::haptics_error(),
                        Haptic::Error,
                        playing,
                        last,
                    ),
                )),
                grid_row((
                    haptic_button(
                        day::id!(haptics_selection),
                        crate::res::str::haptics_selection(),
                        Haptic::Selection,
                        playing,
                        last,
                    ),
                    spacer(),
                    spacer(),
                )),
            ))
            .spacing(Space::S),
            crate::gallery::note(crate::res::str::haptics_songs_caption()),
            // The songs get filled colors so they read as a different kind of control from the single
            // taps above. Each fill picks its own label color: the three saturated ones take white,
            // and `AMBER` takes `tinted_pale`, which swaps in `INK` text; white on a pale fill is the
            // contrast case that variant exists for.
            grid((
                grid_row((
                    song_button(
                        day::id!(haptics_song_celebration),
                        crate::res::str::haptics_song_celebration(),
                        Song {
                            name: "Celebration",
                            beats: CELEBRATION,
                            tint: crate::palette::TEAL,
                        },
                        playing,
                        last,
                    ),
                    song_button(
                        day::id!(haptics_song_levelup),
                        crate::res::str::haptics_song_levelup(),
                        Song {
                            name: "Level up",
                            beats: LEVEL_UP,
                            tint: crate::palette::VIOLET,
                        },
                        playing,
                        last,
                    ),
                )),
                grid_row((
                    song_button(
                        day::id!(haptics_song_heartbeat),
                        crate::res::str::haptics_song_heartbeat(),
                        Song {
                            name: "Heartbeat",
                            beats: HEARTBEAT,
                            tint: crate::palette::CORAL,
                        },
                        playing,
                        last,
                    ),
                    song_button(
                        day::id!(haptics_song_cascade),
                        crate::res::str::haptics_song_cascade(),
                        Song {
                            name: "Cascade",
                            beats: CASCADE,
                            tint: crate::palette::AMBER,
                        },
                        playing,
                        last,
                    ),
                )),
            ))
            .spacing(Space::S),
            labeled(
                crate::res::str::haptics_last(),
                label(move || last.get()).id(day::id!(haptics_last_played)),
            ),
        ),
    )
}

/// A haptic song: the name its readout shows, its beats, and the color of its button.
#[derive(Clone, Copy)]
struct Song {
    name: &'static str,
    beats: &'static [Beat],
    tint: Color,
}

/// A colored button that plays one haptic song.
fn song_button(
    id: day::ElementId,
    title: LocalizedText,
    song: Song,
    playing: Signal<bool>,
    last: Signal<String>,
) -> impl Piece + use<> {
    // `.tint` is a Button method, so it comes before the Decorate modifiers; the grid modifier
    // goes last, per docs/grid.md's ordering rule.
    button(title)
        .enabled(move || !playing.get())
        .action(move || play_song(song.name, song.beats, playing, last))
        .tint(song.tint)
        .id(id)
        .grow(Dimension::Width)
}

fn notify_section() -> impl Piece {
    let caps = day_part_local_notify::capabilities();
    let levels = [
        Importance::Low,
        Importance::Default,
        Importance::High,
        Importance::Urgent,
    ];

    let title = Signal::new(crate::res::str::notify_title_default().format());
    let body = Signal::new(crate::res::str::notify_body_default().format());
    // The delay before the notification fires, in seconds.
    let delay = Signal::new(0u64);
    // High, not Default: Android only shows a heads-up banner from IMPORTANCE_HIGH up, and a
    // notification that lands silently in the shade reads as "the button did nothing".
    let level_idx = Signal::new(2usize);
    let sound = Signal::new(true);
    let badge = Signal::new(0.0f64);
    let status = Signal::new(crate::res::str::notify_status_idle().format());
    // Whether this platform keeps a consent record at all. Static: a target does not grow a
    // permissions database at runtime.
    let prompts = day_part_permissions::gate(day_part_permissions::Permission::Notifications)
        == day_part_permissions::Gate::Prompts;
    let granted = Signal::new(
        day_part_permissions::status(day_part_permissions::Permission::Notifications)
            == day_part_permissions::Status::Granted,
    );
    // Reactive, because a denial flips it: `request` stops showing a dialog once the answer is
    // final and the affordance must switch to Open Settings.
    let can_prompt = Signal::new(day_part_permissions::can_prompt(
        day_part_permissions::Permission::Notifications,
    ));
    // Prime both from the authoritative status. Notifications are the one Apple permission with no
    // synchronous accessor: the first `status()` answers `Unknown` while it fills its cache in the
    // background, so `can_prompt()` (which is `status == Prompt` there) reads false on a fresh
    // install and the button would offer Open Settings when a real prompt was still available.
    {
        let g = granted.setter();
        let c = can_prompt.setter();
        day_part_permissions::status_async(
            day_part_permissions::Permission::Notifications,
            move |s| {
                g.set(s == day_part_permissions::Status::Granted);
                // Re-read rather than derive: the cache is primed now, and Android computes
                // can_prompt from its own rationale rules rather than from the status alone.
                c.set(day_part_permissions::can_prompt(
                    day_part_permissions::Permission::Notifications,
                ));
            },
        );
    }

    let supported = if caps.post {
        crate::res::str::notify_caps_post()
    } else {
        crate::res::str::notify_caps_unsupported()
    };
    let scheduling = if caps.schedule_while_dead {
        crate::res::str::notify_caps_schedule_os()
    } else {
        crate::res::str::notify_caps_schedule_process()
    };

    crate::gallery::panel(
        crate::res::str::nav_notify(),
        (
            crate::widgets::support_banner(crate::support::notifications()),
            label(supported)
                .font(Font::Footnote)
                .id(day::id!(notify_supported)),
            label(scheduling)
                .font(Font::Footnote)
                .id(day::id!(notify_scheduling)),
            labeled(
                crate::res::str::notify_title_label(),
                text_field(title)
                    .placeholder(crate::res::str::notify_title_placeholder())
                    .id(day::id!(notify_title)),
            ),
            labeled(
                crate::res::str::notify_body_label(),
                text_field(body)
                    .placeholder(crate::res::str::notify_body_placeholder())
                    .id(day::id!(notify_body)),
            ),
            labeled(
                crate::res::str::notify_delay(),
                picker(
                    delay,
                    [
                        (0, crate::res::str::notify_delay_now()),
                        (5, crate::res::str::notify_delay_5s()),
                        (15, crate::res::str::notify_delay_15s()),
                        (60, crate::res::str::notify_delay_60s()),
                    ],
                )
                .id(day::id!(notify_delay)),
            ),
            labeled(
                crate::res::str::notify_importance(),
                picker(
                    level_idx,
                    [
                        (0, crate::res::str::notify_importance_low()),
                        (1, crate::res::str::notify_importance_default()),
                        (2, crate::res::str::notify_importance_high()),
                        (3, crate::res::str::notify_importance_urgent()),
                    ],
                )
                .id(day::id!(notify_importance)),
            ),
            labeled(
                crate::res::str::notify_sound(),
                toggle(sound).id(day::id!(notify_sound)),
            ),
            // Badge is Apple-only among the wired backends. Day's Decorate trait has no `disabled`,
            // so the control is omitted where it would do nothing rather than shown doing nothing.
            when(
                move || caps.badge,
                move || {
                    labeled(
                        crate::res::str::notify_badge(),
                        slider(badge)
                            .range(0.0..=9.0)
                            .step(1.0)
                            .id(day::id!(notify_badge)),
                    )
                },
            ),
            // The consent line, ahead of the controls: on Apple an unauthorized post is accepted and
            // then dropped by the system with no error, so without this the page would look broken.
            //
            // What is offered depends on what the platform actually does about this permission
            // (docs/permissions.md). `Gate::Absent`/`Ungated` mean no consent record exists (desktop
            // Linux and Windows have no database to ask), so a Request button there would be a
            // control that provably does nothing, and none is shown. Where the OS does prompt, the
            // affordance still changes: once the answer is final, `request` no longer puts a dialog
            // on screen and Settings is the only remedy, which is why `can_prompt` picks the label
            // and the action.
            when(
                move || prompts,
                move || {
                    // A column, not a row: the status sentence is long enough that sharing a line
                    // squeezed the button off the edge of a phone screen.
                    column((
                        label(move || {
                            if granted.get() {
                                crate::res::str::notify_perm_granted().format()
                            } else {
                                crate::res::str::notify_perm_missing().format()
                            }
                        })
                        .font(Font::Footnote)
                        .id(day::id!(notify_perm)),
                        when(
                            move || !granted.get(),
                            move || {
                                button(move || {
                                    if can_prompt.get() {
                                        crate::res::str::notify_perm_request().format()
                                    } else {
                                        crate::res::str::perm_open_settings().format()
                                    }
                                })
                                .bordered()
                                .action(move || {
                                    if can_prompt.get() {
                                        // The callback can land on another thread, and Signal is
                                        // !Send; a Setter is the sanctioned cross-thread door
                                        // (DESIGN.md §3.3).
                                        let set = granted.setter();
                                        let still = can_prompt.setter();
                                        day_part_permissions::request(
                                            day_part_permissions::Permission::Notifications,
                                            move |s| {
                                                set.set(s == day_part_permissions::Status::Granted);
                                                // A denial usually makes the answer final, so the
                                                // button has to become Open Settings.
                                                still.set(day_part_permissions::can_prompt(
                                                    day_part_permissions::Permission::Notifications,
                                                ));
                                            },
                                        );
                                    } else {
                                        day_part_permissions::open_settings(
                                            day_part_permissions::Permission::Notifications,
                                        );
                                    }
                                })
                                .id(day::id!(notify_perm_request))
                            },
                        ),
                    ))
                    .spacing(6.0)
                    .align(HAlign::Leading)
                },
            ),
            row((
                button(crate::res::str::notify_post())
                    .prominent()
                    .action(move || {
                        let level = levels[level_idx.get().min(levels.len() - 1)];
                        // Re-register on every post so the sound toggle takes effect; registration is
                        // idempotent, and each level keeps its own channel id.
                        let chan = format!("showcase-{}", level.as_str());
                        Channel::new(chan.clone(), level)
                            .sound(sound.get())
                            .register();
                        let secs = delay.get();
                        let trigger = if secs == 0 {
                            Trigger::Now
                        } else {
                            Trigger::In(std::time::Duration::from_secs(secs))
                        };
                        let mut n = Notification::new(title.get())
                            .body(body.get())
                            .channel(chan)
                            .route("notify")
                            .trigger(trigger);
                        let count = badge.get() as u32;
                        if count > 0 {
                            n = n.badge(count);
                        }
                        let msg = match n.post() {
                            Ok(id) => {
                                let head = if secs == 0 {
                                    crate::res::str::notify_status_posted()
                                } else {
                                    crate::res::str::notify_status_scheduled()
                                };
                                format!("{} (#{})", head.format(), id.0)
                            }
                            Err(e) => {
                                format!("{}: {e}", crate::res::str::notify_status_failed().format())
                            }
                        };
                        status.set(msg);
                    })
                    .prominent()
                    .id(day::id!(notify_post)),
                button(crate::res::str::notify_cancel())
                    .bordered()
                    .action(move || {
                        day_part_local_notify::cancel_all();
                        status.set(crate::res::str::notify_status_cancelled().format());
                    })
                    .id(day::id!(notify_cancel)),
            ))
            .spacing(Space::S),
            labeled(
                crate::res::str::notify_last(),
                label(move || status.get()).id(day::id!(notify_status)),
            ),
        ),
    )
}

/// App-icon badge (docs/badge.md). The capability line comes first because this is the feature
/// whose support varies most: macOS renders arbitrary text, iOS and the web take a number,
/// Android has no API for it at all and says so.
fn badge_section() -> impl Piece {
    let count = Signal::new(0.0f64);
    let status = Signal::new(crate::res::str::badge_status_idle().format());

    let can_count = capability(Cap::AppBadgeCount);
    let can_text = capability(Cap::AppBadgeText) == Support::Native;
    let supported = can_count != Support::Unsupported;

    // Three states, not two: `Emulated` means the call is made and the shell may ignore it (the
    // web unless installed, and desktop Linux under a shell that skips the Unity protocol).
    let caps_line = match can_count {
        Support::Native => crate::res::str::badge_caps_native(),
        Support::Emulated => crate::res::str::badge_caps_emulated(),
        Support::Unsupported => crate::res::str::badge_caps_none(),
    };

    crate::gallery::panel(
        crate::res::str::nav_badge(),
        (
            crate::widgets::support_banner(crate::support::cap(Cap::AppBadgeCount)),
            label(caps_line)
                .font(Font::Footnote)
                .id(day::id!(badge_supported)),
            // Named so a user on Android reads why rather than assuming it is broken.
            when(
                move || !supported,
                move || {
                    label(crate::res::str::badge_android_note())
                        .font(Font::Footnote)
                        .id(day::id!(badge_unsupported_why))
                },
            ),
            labeled(
                crate::res::str::badge_count_label(),
                row((
                    button(crate::res::str::badge_minus())
                        .bordered()
                        // The title is a bare sign; the spoken name says what it does.
                        .a11y(|a| a.label(crate::res::str::decrement()))
                        .enabled(move || supported && count.get() > 0.0)
                        .action(move || count.set((count.get() - 1.0).max(0.0)))
                        .id(day::id!(badge_minus)),
                    label(move || format!("{}", count.get() as u32))
                        .tabular()
                        .id(day::id!(badge_value)),
                    button(crate::res::str::badge_plus())
                        .bordered()
                        .a11y(|a| a.label(crate::res::str::increment()))
                        .enabled(move || supported && count.get() < 99.0)
                        .action(move || count.set((count.get() + 1.0).min(99.0)))
                        .id(day::id!(badge_plus)),
                ))
                .spacing(Space::S),
            ),
            row((
                button(crate::res::str::badge_set())
                    .prominent()
                    .enabled(supported)
                    .action(move || {
                        let n = count.get() as u32;
                        day::set_app_badge(&day::AppBadge::Count(n));
                        status.set(crate::res::str::badge_status_set(n.to_string()).format());
                    })
                    .id(day::id!(badge_set)),
                button(crate::res::str::badge_clear())
                    .bordered()
                    .enabled(supported)
                    .action(move || {
                        day::set_app_badge(&day::AppBadge::None);
                        status.set(crate::res::str::badge_status_cleared().format());
                    })
                    .id(day::id!(badge_clear)),
                // Text is macOS-only, so the control is not offered elsewhere rather than
                // sitting there doing nothing.
                when(
                    move || can_text,
                    move || {
                        button(crate::res::str::badge_set_text())
                            .bordered()
                            .action(move || {
                                day::set_app_badge(&day::AppBadge::Text("beta".into()));
                                status.set(crate::res::str::badge_status_text().format());
                            })
                            .id(day::id!(badge_set_text))
                    },
                ),
            ))
            .spacing(Space::S),
            labeled(
                crate::res::str::badge_last(),
                label(move || status.get()).id(day::id!(badge_status)),
            ),
        ),
    )
}

fn files_section() -> impl Piece {
    const BOOKMARK: &str = "showcase.files.security-bookmark";
    // The editor text: what "Save" writes and what "Open" loads into.
    let content = Signal::new(crate::res::str::files_initial_content().format());
    let status = Signal::new(String::new());
    let opened = Signal::new(String::new());
    let remembered = Signal::new(day::prefs::get(BOOKMARK).is_some());
    crate::gallery::panel(
        crate::res::str::nav_files(),
        (
            crate::widgets::support_banner(crate::support::cap(Cap::FileDialogs)),
            text_field(content)
                .placeholder(crate::res::str::files_placeholder())
                .a11y(|a| a.label(crate::res::str::files_field_label()))
                .id(day::id!(files_content)),
            row((
                button(crate::res::str::files_open())
                    .action(move || {
                        day::task(async move {
                            match open_file()
                                .title(crate::res::str::files_open())
                                .filter("Text", &["txt", "md"])
                                .await
                            {
                                Some(file) => match file.read_to_string() {
                                    Ok(text) => {
                                        content.set(text);
                                        opened.set(file.file_name().unwrap_or_default());
                                        status.set("opened".into());
                                        if let Ok(bytes) = file.bookmark(true)
                                            && let Ok(saved) = serde_json::to_string(&bytes)
                                            && day::prefs::set(BOOKMARK, &saved)
                                        {
                                            remembered.set(true);
                                        }
                                    }
                                    Err(_) => status.set("open-error".into()),
                                },
                                None => status.set("open-cancel".into()),
                            }
                        });
                    })
                    .prominent()
                    .id(day::id!(btn_open_file)),
                button(crate::res::str::files_save())
                    .bordered()
                    .action(move || {
                        day::task(async move {
                            let data = content.get_untracked().into_bytes();
                            match save_file(data)
                                .title(crate::res::str::files_save())
                                .suggested_name("day-notes.txt")
                                .filter("Text", &["txt"])
                                .await
                            {
                                Some(dest) => status
                                    .set(format!("saved:{}", dest.file_name().unwrap_or_default())),
                                None => status.set("save-cancel".into()),
                            }
                        });
                    })
                    .id(day::id!(btn_save_file)),
                when(
                    || cfg!(target_os = "macos"),
                    move || {
                        button(crate::res::str::files_reopen())
                            .enabled(move || remembered.get())
                            .action(move || {
                                // Keep the access guard alive through reading and bookmark renewal.
                                let restored = (|| {
                                    let saved = day::prefs::get(BOOKMARK)?;
                                    let bytes: Vec<u8> = serde_json::from_str(&saved).ok()?;
                                    let access = FileUrl::resolve_bookmark(&bytes).ok()?;
                                    let text = access.file().read_to_string().ok()?;
                                    if access.was_stale()
                                        && let Ok(bytes) = access.file().bookmark(true)
                                        && let Ok(saved) = serde_json::to_string(&bytes)
                                    {
                                        day::prefs::set(BOOKMARK, &saved);
                                    }
                                    content.set(text);
                                    opened.set(access.file().file_name().unwrap_or_default());
                                    Some(())
                                })();
                                status.set(if restored.is_some() {
                                    "opened".into()
                                } else {
                                    crate::res::str::files_bookmark_failed().format()
                                });
                            })
                            .id(day::id!(btn_reopen_file))
                    },
                ),
                label(move || status.get()).id(day::id!(files_status)),
            ))
            .spacing(Space::S),
            when(
                move || !opened.with(|s| s.is_empty()),
                move || {
                    label(crate::res::str::files_opened(opened)).id(day::id!(files_opened_name))
                },
            ),
        ),
    )
}

fn storage_section() -> impl Piece {
    const FILE: &str = "demo/showcase-note.txt";
    let note = Signal::new(String::new());
    let status = Signal::new(crate::res::str::storage_idle().format());
    let files = Signal::new("\u{2014}".to_string());

    // Re-list the demo directory after every operation ("\u{2014}" = nothing stored).
    let refresh = move || {
        day::task(async move {
            match day_part_filesystem::list_future("demo").await {
                Ok(names) if names.is_empty() => files.set("\u{2014}".into()),
                Ok(names) => files.set(names.join(", ")),
                Err(e) => files.set(format!("error: {e}")),
            }
        });
    };
    refresh();

    crate::gallery::panel(
        crate::res::str::storage_title(),
        (
            text_field(note)
                .placeholder(crate::res::str::storage_placeholder())
                .a11y(|a| a.label(crate::res::str::storage_placeholder()))
                .id(day::id!(fs_note)),
            row((
                button(crate::res::str::storage_save())
                    .action(move || {
                        let data = note.get_untracked().into_bytes();
                        day::task(async move {
                            let text = match day_part_filesystem::write_future(FILE, data).await {
                                Ok(()) => "saved".to_string(),
                                Err(e) => format!("error: {e}"),
                            };
                            status.set(text);
                            refresh();
                        });
                    })
                    .prominent()
                    .id(day::id!(fs_save)),
                button(crate::res::str::storage_load())
                    .bordered()
                    .action(move || {
                        day::task(async move {
                            let text = match day_part_filesystem::read_future(FILE).await {
                                Ok(bytes) => {
                                    format!("loaded:{}", String::from_utf8_lossy(&bytes))
                                }
                                Err(e) => format!("error: {e}"),
                            };
                            status.set(text);
                        });
                    })
                    .id(day::id!(fs_load)),
                button(crate::res::str::storage_delete())
                    .action(move || {
                        day::task(async move {
                            let text = match day_part_filesystem::remove_future(FILE).await {
                                Ok(()) => "deleted".to_string(),
                                Err(e) => format!("error: {e}"),
                            };
                            status.set(text);
                            refresh();
                        });
                    })
                    .destructive()
                    .id(day::id!(fs_delete)),
                label(move || status.get()).id(day::id!(fs_status)),
            ))
            .spacing(Space::S),
            labeled(
                crate::res::str::storage_files_label(),
                label(move || files.get())
                    .font(Font::Footnote)
                    .id(day::id!(fs_list)),
            ),
        ),
    )
}

/// Connectivity (docs/network.md): online, metered, and the interface kind, read on demand.
pub(super) fn network_section() -> impl Piece {
    let reading = Signal::new(network_line().format());
    crate::gallery::panel(
        crate::res::str::network_status_section(),
        (row((
            button(crate::res::str::network_refresh())
                .bordered()
                .action(move || reading.set(network_line().format()))
                .id(day::id!(network_refresh)),
            label(move || reading.get()).id(day::id!(network_reading)),
        ))
        .spacing(Space::S),),
    )
}

/// The current connectivity snapshot as a localized line (Fluent; kind stays the API's enum
/// debug form; it is a value, not prose).
fn network_line() -> LocalizedText {
    match day_part_connectivity::status() {
        Some(n) => {
            if n.online {
                crate::res::str::network_reading_online(crate::res::str::NetworkReadingOnline {
                    kind: format!("{:?}", n.kind),
                    expensive: match n.expensive {
                        Some(true) => "yes",
                        Some(false) => "no",
                        None => "?",
                    },
                })
            } else {
                crate::res::str::network_reading_offline()
            }
        }
        None => crate::res::str::network_reading_none(),
    }
}
