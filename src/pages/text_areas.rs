use day::colorpicker::color_picker;
use day::prelude::*;
use day_piece_text_editor::highlight::{Language, Palette, highlight};
use day_piece_text_editor::text_editor;

use crate::gallery;
use crate::widgets::page_cards;

// Demo filler for the seed buttons: sample documents rather than interface text, so the two long
// ones stay in English on every locale, the way a document a user opened would. The short one is
// different: it is what the editor holds before anyone presses anything, so under a French UI it
// is the page's own copy and it goes through the catalog (docs/localization.md).
const LONG: &str = "\
Day lays out native widgets from a declarative description — you write the shape of the UI once and \
each platform's real toolkit draws it. There is no webview and no custom renderer; a button is the \
platform's button, a text area is the platform's editor.

State is reactive: a signal drives the tree, and only the widgets that depend on a changed value are \
touched. Text you type here flows back into the bound signal, and programmatic writes flow back out — \
a controlled input, in both directions.

Scroll this text if it outgrows the editor's height band. The band grows with the content between a \
minimum and a maximum number of lines, then the editor scrolls internally.";
const MARKDOWN: &str = "\
# Text areas

A `text_area` is a native multi-line editor with three controllable attributes:

- **editable** — read-only when off
- **selectable** — copyable even when read-only
- **spell-check** — the red squiggles, where the toolkit has them

See the [documentation](https://daybrite.dev/docs/reference/textarea) for the per-toolkit support matrix.

    // a fenced code sample renders as plain text here
    text_area(content).editable(false).spellcheck(false)";

/// The formatted note the styled editor opens on: Markdown, parsed into runs and paragraphs by
/// `StyledText::markdown`, which is the same parse a `.markdown()` label does.
const NOTE: &str = "\
# Release notes

The **styled editor** is the platform's own rich-text view: `NSTextView` on macOS, `UITextView` on \
iOS, a `GtkTextView` over its tag table, `QTextEdit`, an Android `EditText` over its live span \
buffer, a XAML `RichEditBox`, the ArkTS `RichEditor`, and a `contenteditable` element on the web.

- Select some text and press *B*, *I* or *U*.
- Everything the toolbar does is a pure function over the bound document.
- Nothing here is drawn by Day: the caret, the selection handles and the IME are the toolkit's.

> A quotation, to show a paragraph attribute travelling with its text.";

/// The syntax-highlighting sample. Small, because it is re-tokenized on every keystroke; it is
/// here to show that re-styling does not disturb the caret.
const CODE: &str = "\
// A counter, in Day.
fn counter() -> impl Piece{
    let n = Signal::new(0);
    column((
        label(move || format!(\"Count: {}\", n.get())),
        button(\"Add one\").action(move || n.update(|v| *v += 1)),
    ))
    .spacing(Space::S)
    
}";

/// Which document the styled editor is showing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Doc {
    Note,
    Code,
    Empty,
}

pub(crate) fn text_areas_page() -> AnyPiece {
    page_cards(
        crate::res::str::nav_textareas(),
        day::id!(textareas_title),
        {
            // The styled editor leads: it is what the page is now about, and the plain
            // `text_area` below it is the simpler control it grew out of.
            let (editor, seed, attrs) = plain_sections();
            let (toolbar, styled, export) = styled_sections();
            gallery::balanced(
                2,
                vec![
                    toolbar,
                    styled,
                    export,
                    editor.any(),
                    seed.any(),
                    attrs.any(),
                ],
            )
        },
    )
    .any()
}

// ---------------------------------------------------------------------------
// The plain editor: still the right control for a chat composer, a commit message, a note.
// ---------------------------------------------------------------------------

/// The plain editor and its two control sections, unchanged from the page this one grew out of,
/// because `text_area` is still the right control for a chat composer or a commit message.
fn plain_sections() -> (impl Piece, impl Piece, impl Piece) {
    // What the running toolkit can honor; an unsupported attribute grays out its toggle.
    // `Emulated` counts as honored: the attribute behaves, it just isn't one native property behind
    // the scenes (XAML has no TextBox selection flag, so it collapses selections as they form).
    let cap_editable = capability(Cap::TextEditable) != Support::Unsupported;
    let cap_selectable = capability(Cap::TextSelectable) != Support::Unsupported;
    let cap_spellcheck = capability(Cap::TextSpellCheck) != Support::Unsupported;

    let content = Signal::new(crate::res::str::textareas_sample_short().format());
    // The three attributes, each bound to a toggle. Live: flipping a toggle patches the editor.
    // Spell-check starts off where the toolkit has none (Qt/GTK), so the disabled toggle reads
    // "off" rather than falsely showing an active checker.
    let editable = Signal::new(true);
    let selectable = Signal::new(true);
    let spellcheck = Signal::new(cap_spellcheck);

    // Editing implies selection: no backend can present editable-but-unselectable text (on
    // Android an editable field is always selectable, so read-only is the only way to stop
    // selection). So turning Selectable off also turns Editable off, and the Editable toggle
    // disables while it is.
    Effect::new(move || {
        if !selectable.get() {
            editable.set(false);
        }
    });

    // A fixed five-line editor: it scrolls internally, so seeding short vs. long text never changes
    // its height.
    let editor = crate::gallery::panel(
        crate::res::str::textareas_editor_section(),
        (text_area(content)
            .editable(editable)
            .selectable(selectable)
            .spellcheck(spellcheck)
            .min_lines(5)
            .max_lines(5)
            .a11y(|a| a.label(crate::res::str::textareas_editor_section()))
            .id(day::id!(textareas_editor)),),
    );

    let seed = crate::gallery::panel(
        crate::res::str::textareas_seed_section(),
        (row((
            button(crate::res::str::textareas_seed_short())
                .action(move || content.set(crate::res::str::textareas_sample_short().format()))
                .id(day::id!(ta_seed_short)),
            button(crate::res::str::textareas_seed_long())
                .action(move || content.set(LONG.into()))
                .id(day::id!(ta_seed_long)),
            button(crate::res::str::textareas_seed_markdown())
                .action(move || content.set(MARKDOWN.into()))
                .prominent()
                .id(day::id!(ta_seed_markdown)),
        ))
        .spacing(Space::S)
        .fit(RowFit::Wrap { run_spacing: 8.0 }),),
    );

    // Each toggle is disabled where the running toolkit can't honor the attribute (GTK can't stop
    // selection; GTK/Qt/ArkUI have no spell-check): the `capability()` gating idiom. Editable also
    // disables whenever Selectable is off, since editing without selection is not a valid state.
    let attrs = crate::gallery::panel(
        crate::res::str::textareas_attrs_section(),
        (
            labeled(
                crate::res::str::textareas_editable(),
                toggle(editable)
                    .enabled(move || cap_editable && selectable.get())
                    .id(day::id!(ta_editable)),
            ),
            labeled(
                crate::res::str::textareas_selectable(),
                toggle(selectable)
                    .enabled(cap_selectable)
                    .id(day::id!(ta_selectable)),
            ),
            labeled(
                crate::res::str::textareas_spellcheck(),
                toggle(spellcheck)
                    .enabled(cap_spellcheck)
                    .id(day::id!(ta_spellcheck)),
            ),
        ),
    );

    (editor, seed, attrs)
}

// ---------------------------------------------------------------------------
// The styled editor (docs/texteditor.md).
// ---------------------------------------------------------------------------

fn styled_sections() -> (AnyPiece, AnyPiece, AnyPiece) {
    let doc = Signal::new(StyledText::markdown(NOTE, Font::Body));
    let sel = Signal::new(0..0);
    let typing = Signal::new(RunStyle::plain(Font::Body));
    let which = Signal::new(Doc::Note);
    // The document the export section last wrote, and which format it used.
    let exported = Signal::new(String::new());

    // Live syntax highlighting: re-tokenize whenever the text changes, and only then. The guard is
    // what makes this terminate: writing runs back into `doc` re-runs this effect, and the second
    // pass sees the same text and stops. Because only the attributes changed, the piece sends an
    // attributes patch rather than a document one, so the caret never moves.
    let last = Signal::new(String::new());
    Effect::new(move || {
        let text = doc.with(|d| d.text.clone());
        if which.get() != Doc::Code || last.get_untracked() == text {
            return;
        }
        last.set(text.clone());
        let runs = highlight_rust(&text);
        doc.update(|d| d.runs = runs);
    });

    let toolbar = crate::gallery::panel(
        crate::res::str::textareas_toolbar_section(),
        (
            row((
                style_button("B", day::id!(ed_bold), doc, sel, typing, |s| {
                    s.set_bold(!s.bold());
                }),
                style_button("I", day::id!(ed_italic), doc, sel, typing, |s| {
                    s.set_italic(!s.italic());
                }),
                style_button("U", day::id!(ed_underline), doc, sel, typing, |s| {
                    s.set_underline(s.underline.is_none());
                }),
                style_button("S", day::id!(ed_strike), doc, sel, typing, |s| {
                    s.set_strikethrough(s.strikethrough.is_none());
                }),
                style_button("A+", day::id!(ed_bigger), doc, sel, typing, |s| {
                    s.font.scale = (s.font.scale * 1.25).min(4.0);
                }),
                style_button("A-", day::id!(ed_smaller), doc, sel, typing, |s| {
                    s.font.scale = (s.font.scale / 1.25).max(0.5);
                }),
                style_button("H", day::id!(ed_highlight), doc, sel, typing, |s| {
                    s.background = match s.background {
                        Some(_) => None,
                        None => Some(crate::palette::AMBER),
                    };
                }),
            ))
            .spacing(6.0)
            .fit(RowFit::Wrap { run_spacing: 6.0 }),
            // The color picker piece, driving the selection's text color. Composed, so the page shows
            // the same panel on every target rather than depending on which of the nine has a native
            // chooser (docs/colorpicker.md).
            labeled(crate::res::str::textareas_text_color(), {
                let pen = Signal::new(crate::palette::VIOLET);
                Effect::new(move || {
                    let color = pen.get();
                    let range = sel.get_untracked();
                    if range.is_empty() {
                        typing.update(|s| s.color = Some(color));
                    } else {
                        doc.update(|d| {
                            d.apply(range.clone(), Font::Body, |s| s.color = Some(color))
                        });
                    }
                });
                color_picker(pen)
                    .composed()
                    .title(crate::res::str::textareas_text_color())
                    .id(day::id!(ed_color))
            }),
            labeled(
                crate::res::str::textareas_align(),
                picker(
                    {
                        let align = Signal::new(TextAlign::Leading);
                        Effect::new(move || {
                            let pick = align.get();
                            let range = sel.get_untracked();
                            doc.update(|d| d.apply_paragraph(range.clone(), |p| p.align = pick));
                        });
                        align
                    },
                    [
                        (
                            TextAlign::Leading,
                            crate::res::str::textareas_align_natural(),
                        ),
                        (TextAlign::Center, crate::res::str::textareas_align_center()),
                        (
                            TextAlign::Trailing,
                            crate::res::str::textareas_align_trailing(),
                        ),
                    ],
                )
                .segmented()
                .id(day::id!(ed_align)),
            ),
        ),
    );

    let editor = crate::gallery::panel(
        crate::res::str::textareas_styled_section(),
        (
            text_editor(doc)
                .selection(sel)
                .typing_style(typing)
                .placeholder(crate::res::str::textareas_placeholder())
                // Spell-check stays on, the default: prose wants the squiggles.
                .min_lines(8)
                .max_lines(14)
                .id(day::id!(styled_editor)),
            // The selection inspector: what the app knows about the caret, with no round trip into
            // the toolkit; `style_of` is a pure function over the document.
            label(move || {
                let range = sel.get();
                let style = doc.with(|d| d.style_of(range.clone(), Font::Body));
                // Translated, not hard-coded: this line is the page's own copy, so it goes through
                // the catalog like every other string (docs/localization.md).
                let mut marks = Vec::new();
                if style.bold() {
                    marks.push(crate::res::str::textareas_mark_bold().format());
                }
                if style.italic() {
                    marks.push(crate::res::str::textareas_mark_italic().format());
                }
                if style.underline.is_some() {
                    marks.push(crate::res::str::textareas_mark_underline().format());
                }
                if style.strikethrough.is_some() {
                    marks.push(crate::res::str::textareas_mark_strike().format());
                }
                let marks = if marks.is_empty() {
                    crate::res::str::textareas_mark_plain().format()
                } else {
                    marks.join(" + ")
                };
                crate::res::str::textareas_inspector(crate::res::str::TextareasInspector {
                    start: range.start as i64,
                    end: range.end as i64,
                    marks,
                    scale: format!("{:.2}", style.font.scale),
                })
                .format()
            })
            .font(Font::Footnote)
            .id(day::id!(ed_inspector)),
            // What the selection actually covers. Together with the button beside it this is the
            // regression guard for a class of bug the web arm had: a restyle that rebuilds the view
            // has to put the selection back on the same characters, and this line says which ones.
            row((
                button(crate::res::str::textareas_select_word())
                    .action(move || {
                        let range = doc.with_untracked(|d| word_past_first_break(&d.text));
                        sel.set(range);
                    })
                    .id(day::id!(ed_select_word)),
                label(move || {
                    let range = sel.get();
                    doc.with(|d| {
                        d.text
                            .get(range)
                            .filter(|s| !s.is_empty())
                            .map(str::to_string)
                            .unwrap_or_else(|| crate::res::str::textareas_no_selection().format())
                    })
                })
                .font(Font::Footnote)
                .id(day::id!(ed_selection_text)),
            ))
            .spacing(Space::S)
            .align(VAlign::Center),
            row((picker(
                which,
                [
                    (Doc::Note, crate::res::str::textareas_doc_note()),
                    (Doc::Code, crate::res::str::textareas_doc_code()),
                    (Doc::Empty, crate::res::str::textareas_doc_empty()),
                ],
            )
            .segmented()
            .id(day::id!(ed_document)),)),
        ),
    );

    // Swapping the document. The code sample arrives unstyled and the highlighter dresses it on
    // the next pass, which is exactly what happens when a file is opened.
    Effect::new(move || {
        let pick = which.get();
        last.set(String::new());
        doc.set(match pick {
            Doc::Note => StyledText::markdown(NOTE, Font::Body),
            Doc::Code => StyledText::plain(CODE),
            Doc::Empty => StyledText::default(),
        });
    });

    let export = crate::gallery::panel(
        crate::res::str::textareas_export_section(),
        (
            row((
                button(crate::res::str::textareas_export_markdown())
                    .action(move || exported.set(doc.with_untracked(|d| d.to_markdown(Font::Body))))
                    .id(day::id!(ed_export_md)),
                button(crate::res::str::textareas_export_html())
                    .action(move || exported.set(doc.with_untracked(|d| d.to_html(Font::Body))))
                    .id(day::id!(ed_export_html)),
                button(crate::res::str::textareas_export_rtf())
                    .action(move || exported.set(doc.with_untracked(|d| d.to_rtf(Font::Body))))
                    .id(day::id!(ed_export_rtf)),
                // The round trip: read the exported text back in as the document. It is lossy; see
                // docs/texteditor.md for what each format cannot carry.
                button(crate::res::str::textareas_import())
                    .action(move || {
                        let text = exported.get_untracked();
                        if text.is_empty() {
                            return;
                        }
                        last.set(String::new());
                        doc.set(if text.starts_with("{\\rtf") {
                            StyledText::rtf(&text, Font::Body)
                        } else if text.contains("<p") || text.contains("<span") {
                            StyledText::html(&text, Font::Body)
                        } else {
                            StyledText::markdown(&text, Font::Body)
                        });
                    })
                    .prominent()
                    .id(day::id!(ed_import)),
            ))
            .spacing(Space::S)
            .fit(RowFit::Wrap { run_spacing: 8.0 }),
            text_area(exported)
                .a11y(|a| a.label(crate::res::str::textareas_export_output()))
                .editable(false)
                .min_lines(4)
                .max_lines(8)
                .id(day::id!(ed_export_out)),
        ),
    );

    (toolbar, editor, export)
}

/// The byte range of the first word after the document's first line break, which is what the
/// "Select a word" button selects.
///
/// Past a line break because a backend that rebuilds its view to restyle has to put the
/// selection back by offset, and the web arm's two offset directions once disagreed by one byte
/// per line above the selection, a bug the first line of the document cannot show.
fn word_past_first_break(text: &str) -> std::ops::Range<usize> {
    let from = text.find('\n').map(|i| i + 1).unwrap_or(0);
    let start = text[from..]
        .char_indices()
        .find(|(_, c)| c.is_alphanumeric())
        .map(|(i, _)| from + i)
        .unwrap_or(from);
    let end = text[start..]
        .char_indices()
        .find(|(_, c)| !c.is_alphanumeric())
        .map(|(i, _)| start + i)
        .unwrap_or(text.len());
    start..end
}

/// One toolbar button: apply `f` to the selection's style, or to what the next character will take
/// when the caret is collapsed.
///
/// This is the whole toolbar contract, and none of it reaches the toolkit: the document and the
/// selection are Day's, `style_of` reads the state a button renders, and `apply` writes it back.
fn style_button(
    title: &'static str,
    id: day::ElementId,
    doc: Signal<StyledText>,
    sel: Signal<std::ops::Range<usize>>,
    typing: Signal<RunStyle>,
    f: impl Fn(&mut RunStyle) + Copy + 'static,
) -> impl Piece {
    button(title)
        .action(move || {
            let range = sel.get_untracked();
            if range.is_empty() {
                // No selection: the change belongs to the next keystroke.
                typing.update(|s| f(s));
            } else {
                doc.update(|d| d.apply(range.clone(), Font::Body, f));
            }
        })
        .id(id)
}

// ---------------------------------------------------------------------------
// A toy Rust highlighter: enough to show live re-styling, not a parser.
// ---------------------------------------------------------------------------

/// Tokenize `src` into runs: the piece's own Rust tokenizer, in this page's palette. Byte
/// offsets throughout, which is what the document indexes by, and why a multi-byte character in
/// a comment cannot shift the styling of the code after it.
fn highlight_rust(src: &str) -> Vec<TextRun> {
    let mut palette = Palette::default();
    palette.keyword = crate::palette::VIOLET;
    palette.string = crate::palette::TEAL;
    palette.number = crate::palette::CORAL;
    palette.comment = crate::palette::SLATE;
    highlight(Language::Rust, src, &palette)
}
