// Copyright © The Daybrite Project
// SPDX-License-Identifier: MPL-2.0

//! PDF (day-piece-pdf): a document viewer, opened on a bundled tour of what a PDF holds.
//!
//! The piece is Hayro, a PDF renderer written in Rust, drawing pages onto Day's canvas, so this
//! page is the same code on every target: there is no platform PDF library behind it, and
//! nothing here is gated by a capability. The viewer scrolls, zooms, selects text and follows
//! links by itself. The page adds the few controls that live outside it (which page, how large,
//! which file) and binds each to a signal the viewer keeps current.
//!
//! The tour is `resource/assets/pdf/tour.pdf`, written by `scripts/sample-pdf.py` from fonts and
//! pictures this app already bundles: three embedded font subsets, two photographs, a picture
//! with transparency, gradients, patterns, blending, links, notes and an outline, on pages of
//! two shapes. Open reads any other PDF, and a document that needs a password asks for it.

use day::prelude::*;
use day_piece_pdf::{PdfController, PdfSource, PdfState, PdfZoom, pdf};

use crate::widgets::heading;

/// The largest file Open reads. The viewer holds a whole document in memory while it shows it,
/// so a larger file is refused before it is read.
const MAX_BYTES: usize = 256 * 1024 * 1024;

/// What the page knows about the open document. The viewer is bound to every signal here, and
/// the state lives as long as the page: coming back to the section opens the tour again.
#[derive(Clone, Copy)]
struct Reader {
    source: Signal<PdfSource>,
    /// The picked file's name. Empty while the bundled tour is the open document.
    name: Signal<String>,
    page: Signal<usize>,
    pages: Signal<usize>,
    zoom: Signal<PdfZoom>,
    state: Signal<PdfState>,
    /// The password the viewer tries, set from the one being typed when Unlock is pressed.
    password: Signal<String>,
    typed: Signal<String>,
    /// A picked file could not be read. The viewer never hears of it, so the page says so.
    unread: Signal<bool>,
    viewer: PdfController,
}

impl Reader {
    fn new() -> Self {
        Reader {
            source: Signal::new(tour()),
            name: Signal::new(String::new()),
            page: Signal::new(0),
            pages: Signal::new(0),
            zoom: Signal::new(PdfZoom::FitWidth),
            state: Signal::new(PdfState::Empty),
            password: Signal::new(String::new()),
            typed: Signal::new(String::new()),
            unread: Signal::new(false),
            viewer: PdfController::new(),
        }
    }

    /// Show a document from its first page, forgetting what belonged to the one before it.
    fn show(self, source: PdfSource, name: String) {
        self.password.set(String::new());
        self.typed.set(String::new());
        self.unread.set(false);
        self.page.set(0);
        self.zoom.set(PdfZoom::FitWidth);
        self.name.set(name);
        self.source.set(source);
    }

    /// The platform's file picker, limited to PDF documents.
    fn open(self) {
        day::task(async move {
            let Some(file) = open_file()
                .title(crate::res::str::pdf_open())
                .filter(crate::res::str::pdf_documents().format(), &["pdf"])
                .await
            else {
                return;
            };
            // The bytes, not the path: a browser's picker has no path to give, and an Apple
            // sandbox grants a picked file only for the length of a read.
            match file.read_limited(MAX_BYTES).await {
                Ok(bytes) => self.show(
                    PdfSource::bytes(bytes),
                    file.file_name().unwrap_or_default(),
                ),
                Err(_) => self.unread.set(true),
            }
        });
    }
}

/// The bundled tour.
fn tour() -> PdfSource {
    resource(crate::res::assets::pdf::tour_pdf)
        .map_or(PdfSource::None, |bytes| PdfSource::bytes(bytes.to_vec()))
}

pub(crate) fn pdf_page() -> AnyPiece {
    let r = Reader::new();
    // Not `widgets::page`: that scrolls, and the viewer is itself a scrolling view that takes
    // the room it is given.
    column((
        heading(crate::res::str::nav_pdf(), day::id!(pdf_title)),
        controls(r),
        // Over the document, where a file that would not open is noticed.
        label(move || status(r))
            .font(Font::Footnote)
            .secondary()
            .single_line()
            .id(day::id!(pdf_status)),
        when(
            move || matches!(r.state.get(), PdfState::Locked),
            move || unlock(r),
        ),
        pdf(r.source)
            .password(r.password)
            .page(r.page)
            .page_count(r.pages)
            .zoom(r.zoom)
            .state(r.state)
            .controller(r.viewer)
            .id(day::id!(pdf_viewer))
            .grow(Dimension::Both),
    ))
    .spacing(8.0)
    .align(HAlign::Leading)
    .padding(Space::L)
    .grow(Dimension::Both)
    .any()
}

/// The row over the document: which file, which page, how large. In three groups, so a phone
/// wraps between them and never inside one.
fn controls(r: Reader) -> impl Piece {
    // A document is open once it has reported its pages.
    let showing = move || r.pages.get() > 0;
    let open = row((
        button(crate::res::str::pdf_open())
            .icon(crate::res::vectors::open__folder.symbol())
            .bordered()
            .action(move || r.open())
            .id(day::id!(pdf_open)),
        // Back to the tour, once something else is open.
        button(crate::res::str::pdf_sample())
            .bordered()
            .enabled(move || !r.name.get().is_empty())
            .action(move || r.show(tour(), String::new()))
            .id(day::id!(pdf_sample)),
    ))
    .spacing(Space::S)
    .align(VAlign::Center);
    let pages = row((
        button(crate::res::str::pdf_previous())
            .icon(crate::res::vectors::chevron_up.symbol())
            .icon_only()
            .bordered()
            .enabled(move || r.page.get() > 0)
            .action(move || r.viewer.previous_page())
            .id(day::id!(pdf_previous)),
        label(move || position(r))
            .tabular()
            .single_line()
            .id(day::id!(pdf_position)),
        button(crate::res::str::pdf_next())
            .icon(crate::res::vectors::chevron_down.symbol())
            .icon_only()
            .bordered()
            .enabled(move || r.page.get() + 1 < r.pages.get())
            .action(move || r.viewer.next_page())
            .id(day::id!(pdf_next)),
    ))
    .spacing(Space::S)
    .align(VAlign::Center);
    let zoom = row((
        button(crate::res::str::pdf_zoom_out())
            .icon(crate::res::vectors::minus_magnifyingglass.symbol())
            .icon_only()
            .bordered()
            .enabled(showing)
            .action(move || r.viewer.zoom_out())
            .id(day::id!(pdf_zoom_out)),
        button(crate::res::str::pdf_zoom_fit())
            .icon(crate::res::vectors::zoom__1_magnifyingglass.symbol())
            .icon_only()
            .bordered()
            .enabled(move || showing() && r.zoom.get() != PdfZoom::FitWidth)
            .action(move || r.zoom.set(PdfZoom::FitWidth))
            .id(day::id!(pdf_zoom_fit)),
        button(crate::res::str::pdf_zoom_in())
            .icon(crate::res::vectors::plus_magnifyingglass.symbol())
            .icon_only()
            .bordered()
            .enabled(showing)
            .action(move || r.viewer.zoom_in())
            .id(day::id!(pdf_zoom_in)),
    ))
    .spacing(Space::S)
    .align(VAlign::Center);
    row((open, pages, zoom))
        .spacing(Space::L)
        .align(VAlign::Center)
        .fit(RowFit::Wrap { run_spacing: 8.0 })
}

/// Shown over a document that needs a password: the field, and the button that tries it.
fn unlock(r: Reader) -> impl Piece {
    row((
        secure_field(r.typed)
            .placeholder(crate::res::str::pdf_password())
            .a11y(|a| a.label(crate::res::str::pdf_password()))
            .id(day::id!(pdf_password))
            .min_width(170.0)
            .grow(Dimension::Width),
        button(crate::res::str::pdf_unlock())
            .prominent()
            .action(move || r.password.set(r.typed.get_untracked()))
            .id(day::id!(pdf_unlock)),
    ))
    .spacing(Space::S)
    .align(VAlign::Center)
}

/// "2 of 5"; nothing until a document has reported its pages.
fn position(r: Reader) -> String {
    // Both are read before the early return, so a label drawn while no document was open
    // still follows the page once one is.
    let (page, count) = (r.page.get(), r.pages.get());
    if count == 0 {
        return String::new();
    }
    // Numbers, not text, so each language writes them with its own digits.
    crate::res::str::pdf_position(crate::res::str::PdfPosition {
        page: page as i64 + 1,
        count: count as i64,
    })
    .format()
}

/// The line over the document: its name once it is open, and until then what is in the way.
fn status(r: Reader) -> String {
    if r.unread.get() {
        return crate::res::str::pdf_failed().format();
    }
    match r.state.get() {
        PdfState::Empty => String::new(),
        PdfState::Loading => crate::res::str::pdf_opening().format(),
        PdfState::Locked => crate::res::str::pdf_locked().format(),
        PdfState::Failed(_) => crate::res::str::pdf_failed().format(),
        PdfState::Ready => {
            let name = r.name.get();
            if name.is_empty() {
                crate::res::str::pdf_sample_name().format()
            } else {
                name
            }
        }
    }
}
