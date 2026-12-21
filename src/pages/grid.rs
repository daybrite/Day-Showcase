use day::prelude::*;

use crate::palette::{AZURE, CORAL, INK, SKY, TEAL};

day::routes! {
    /// The Grid example's sub-pages, typed (docs/grid.md): tabs on desktop, push/pop pages on
    /// mobile; the same keys either way, so deep links and dayscript address both hosts alike.
    enum GridDemo {
        Basics => "basics" (crate::res::str::grid_tab_basics()),
        Sizing => "sizing" (crate::res::str::grid_tab_sizing()),
        Spanning => "spanning" (crate::res::str::grid_tab_spanning()),
        Composite => "composite" (crate::res::str::grid_tab_composite()),
        Stress => "stress" (crate::res::str::grid_tab_stress()),
    }
}

/// The `grid` piece (docs/grid.md) from simple to stress test. Desktop (`Cap::NavSplit`) gets a
/// flat tab strip; mobile gets a menu that pushes each demo onto a navigation stack.
///
/// Each tab carries a bundled vector (docs/vectors.md), which the toolkits with icon-bearing tab
/// widgets draw beside the label and the text-only ones ignore.
pub(crate) fn grid_page() -> AnyPiece {
    if capability(Cap::NavSplit) == Support::Native {
        let tab = Signal::new(GridDemo::Basics);
        nav(tab)
            .style(NavStyle::Tabs)
            .items((
                item(GridDemo::Basics, crate::res::str::grid_tab_basics())
                    .icon(crate::res::vectors::grid_basics.clone())
                    .page(basics_demo),
                item(GridDemo::Sizing, crate::res::str::grid_tab_sizing())
                    .icon(crate::res::vectors::grid_sizing.clone())
                    .page(sizing_demo),
                item(GridDemo::Spanning, crate::res::str::grid_tab_spanning())
                    .icon(crate::res::vectors::grid_spanning.clone())
                    .page(spanning_demo),
                item(GridDemo::Composite, crate::res::str::grid_tab_composite())
                    .icon(crate::res::vectors::grid_composite.clone())
                    .page(composite_demo),
                item(GridDemo::Stress, crate::res::str::grid_tab_stress())
                    .icon(crate::res::vectors::grid_stress.clone())
                    .page(stress_demo),
            ))
            .id(day::id!(grid_tabs))
            .any()
    } else {
        let path = Signal::new(Vec::<GridDemo>::new());
        let push = |demo: GridDemo| {
            move || {
                let mut v = path.get_untracked();
                v.push(demo);
                path.set(v);
            }
        };
        let menu = crate::widgets::page(
            crate::res::str::nav_grid(),
            day::id!(grid_title),
            column((
                button(crate::res::str::grid_tab_basics())
                    .action(push(GridDemo::Basics))
                    .id(day::id!(grid_open_basics)),
                button(crate::res::str::grid_tab_sizing())
                    .action(push(GridDemo::Sizing))
                    .id(day::id!(grid_open_sizing)),
                button(crate::res::str::grid_tab_spanning())
                    .action(push(GridDemo::Spanning))
                    .id(day::id!(grid_open_spanning)),
                button(crate::res::str::grid_tab_composite())
                    .action(push(GridDemo::Composite))
                    .id(day::id!(grid_open_composite)),
                button(crate::res::str::grid_tab_stress())
                    .action(push(GridDemo::Stress))
                    .id(day::id!(grid_open_stress)),
            ))
            .spacing(Space::M)
            .align(HAlign::Leading)
            .grow(Dimension::Width)
            .card()
            .any(),
        );
        nav_stack(path, menu)
            // Five arms, five types: past two, one erasure reads better than nested `Either`s.
            .destination(|demo: &GridDemo| match demo {
                GridDemo::Basics => basics_demo().any(),
                GridDemo::Sizing => sizing_demo().any(),
                GridDemo::Spanning => spanning_demo().any(),
                GridDemo::Composite => composite_demo().any(),
                GridDemo::Stress => stress_demo().any(),
            })
            .id(day::id!(grid_stack))
            .any()
    }
    .any()
}

/// Shared sub-page scaffold: a title over scrollable padded content (the tabs.rs pane shape,
/// plus scrolling so the stress page works everywhere).
fn pane(title: LocalizedText, body: impl Piece) -> impl Piece {
    scroll(
        column((label(title).font(Font::Title2).bold(), body.card()))
            .spacing(Space::L)
            .align(HAlign::Leading)
            .padding(Space::L),
    )
}

/// Columns infer from rows; each column takes its widest cell's width. The `divider()` is a bare
/// (non-row) child, so it spans the full grid.
fn basics_demo() -> impl Piece {
    fn score_row(
        name: &'static str,
        wins: &'static str,
        points: &'static str,
    ) -> impl Piece + use<> {
        grid_row((
            label(name),
            label(wins).grid_align(Alignment::Trailing),
            label(points).grid_align(Alignment::Trailing),
        ))
    }
    pane(
        crate::res::str::grid_tab_basics(),
        grid((
            grid_row((
                label(crate::res::str::grid_col_name()).font(Font::Headline),
                label(crate::res::str::grid_col_wins())
                    .font(Font::Headline)
                    .grid_align(Alignment::Trailing),
                label(crate::res::str::grid_col_points())
                    .font(Font::Headline)
                    .grid_align(Alignment::Trailing),
            )),
            divider(),
            score_row("Ada", "3", "128"),
            score_row("Grace", "11", "1024"),
            score_row("Katherine", "7", "512"),
        ))
        .column_spacing(Space::XL)
        .row_spacing(6.0)
        .align(Alignment::Leading)
        .id(day::id!(grid_basics))
        .any(),
    )
}

/// One grid, three column behaviors: a fixed 80 pt column (`.width`), a content-sized column,
/// and a flexible column (`.grow_w`) that takes whatever width is left.
fn sizing_demo() -> impl Piece {
    fn bar(color: Color) -> impl Piece {
        capsule().fill(color).height(10.0).grow(Dimension::Width)
    }
    pane(
        crate::res::str::grid_tab_sizing(),
        grid((
            grid_row((
                label(crate::res::str::grid_sizing_fixed())
                    .font(Font::Footnote)
                    .width(80.0),
                label(crate::res::str::grid_sizing_short()),
                bar(SKY),
            )),
            grid_row((
                label(crate::res::str::grid_sizing_fixed())
                    .font(Font::Footnote)
                    .width(80.0),
                label(crate::res::str::grid_sizing_longer()),
                bar(TEAL),
            )),
            grid_row((
                label(crate::res::str::grid_sizing_fixed())
                    .font(Font::Footnote)
                    .width(80.0),
                label(crate::res::str::grid_sizing_content()),
                bar(CORAL),
            )),
        ))
        .spacing(10.0)
        .align(Alignment::Leading)
        .id(day::id!(grid_sizing))
        .any(),
    )
}

/// A week planner: a full-width title, seven day columns, and event cells spanning two and
/// three columns via `.grid_span`, with `spacer()` holding the empty day slots.
fn spanning_demo() -> impl Piece {
    fn day_cells(from: u32) -> impl Piece {
        let cells: Vec<_> = (from..from + 7)
            .map(|n| {
                label(n.to_string())
                    .tabular()
                    .width(32.0)
                    .grid_align(Alignment::Center)
            })
            .collect();
        grid_row(cells)
    }
    fn event(text: LocalizedText, color: u32, span: usize) -> impl Piece {
        label(text)
            .font(Font::Footnote)
            // Explicit ink: the pill fills are pale, so the default label color would go
            // white-on-pastel in dark mode.
            .color(INK)
            .padding(Insets::symmetric(8.0, 4.0))
            .background(Color::hex(color))
            .corner_radius(9.0)
            .grid_span(span)
    }
    pane(
        crate::res::str::grid_tab_spanning(),
        grid((
            label(crate::res::str::grid_month_title()).font(Font::Headline),
            day_cells(1),
            grid_row((
                event(crate::res::str::grid_event_focus(), 0xBBDEFB, 2),
                spacer(),
                event(crate::res::str::grid_event_review(), 0xFFD24A, 3),
            )),
            day_cells(8),
        ))
        .spacing(Space::S)
        .align(Alignment::Leading)
        .id(day::id!(grid_spanning))
        .any(),
    )
}

/// The app icon's ray amber.
const SUN: Color = crate::palette::AMBER;
const CLOUD: Color = Color {
    r: 0.62,
    g: 0.68,
    b: 0.76,
    a: 1.0,
};
const BOLT: Color = Color {
    r: 1.0,
    g: 0.84,
    b: 0.25,
    a: 1.0,
};

/// A sun: eight `line` rays around a `circle` disc, flattened into one canvas leaf.
fn sun_glyph(size: f64) -> impl Piece {
    let mut shapes = vec![circle().fill(SUN).at(0.28, 0.28, 0.44, 0.44)];
    for k in 0..8 {
        let (s, c) = (k as f64 * std::f64::consts::FRAC_PI_4).sin_cos();
        shapes.push(
            line(
                (0.5 + 0.36 * c, 0.5 + 0.36 * s),
                (0.5 + 0.48 * c, 0.5 + 0.48 * s),
            )
            .stroke(SUN, size * 0.07),
        );
    }
    // The forecast's condition is in the drawing alone, so it says it in words.
    shape_group(shapes)
        .a11y(|a| {
            a.role(Role::Image)
                .label(crate::res::str::grid_weather_sunny())
        })
        .frame(size, size)
}

/// A storm cloud: rounded-rect body, two ellipse puffs, and a `polygon` lightning bolt.
fn storm_glyph(size: f64) -> impl Piece {
    shape_group([
        rounded_rectangle(size * 0.09)
            .fill(CLOUD)
            .at(0.08, 0.3, 0.84, 0.34),
        ellipse().fill(CLOUD).at(0.14, 0.12, 0.42, 0.42),
        ellipse().fill(CLOUD).at(0.42, 0.18, 0.42, 0.42),
        polygon([
            (0.52, 0.64),
            (0.40, 0.88),
            (0.50, 0.88),
            (0.44, 1.02),
            (0.62, 0.78),
            (0.52, 0.78),
            (0.60, 0.64),
        ])
        .fill(BOLT),
    ])
    .a11y(|a| {
        a.role(Role::Image)
            .label(crate::res::str::grid_weather_storm())
    })
    .frame(size, size)
}

/// A low→high range bar whose geometry derives from the laid-out width (`shape_group_fn`).
fn range_bar(low: f64, high: f64, wmin: f64, wmax: f64) -> impl Piece {
    shape_group_fn(move |size| {
        if size.width <= 0.0 || size.height <= 0.0 {
            return Vec::new();
        }
        let h = (6.0 / size.height).min(1.0);
        let y = 0.5 - h / 2.0;
        let span = (wmax - wmin).max(1.0);
        let x0 = ((low - wmin) / span).clamp(0.0, 1.0);
        let x1 = ((high - wmin) / span).clamp(0.0, 1.0);
        let w = (x1 - x0).max(6.0 / size.width);
        vec![
            capsule().fill(SystemColor::ControlFill).at(0.0, y, 1.0, h),
            // Cold-to-warm along the palette: azure lows into coral highs.
            capsule()
                .fill(LinearGradient::new(
                    UnitPoint::LEADING,
                    UnitPoint::TRAILING,
                    vec![(0.0, AZURE), (1.0, CORAL)],
                ))
                .at(x0, y, w, h),
        ]
    })
    .height(20.0)
    .grow(Dimension::Width)
}

/// Shapes and grid together, in the Day Skies forecast shape: content-sized day and temperature
/// columns, glyph groups, and one flexible column (the range bar) taking the leftover width.
fn composite_demo() -> impl Piece {
    const DAYS: [(i64, bool, f64, f64); 5] = [
        (1, true, 14.0, 24.0),
        (2, true, 16.0, 27.0),
        (3, false, 11.0, 18.0),
        (4, false, 9.0, 15.0),
        (5, true, 12.0, 22.0),
    ];
    let wmin = 9.0;
    let wmax = 27.0;
    let rows: Vec<AnyPiece> = DAYS
        .iter()
        .map(|&(n, sunny, low, high)| {
            // Two drawn glyphs, two types: `Either` keeps both concrete.
            let glyph = if sunny {
                Either::Left(sun_glyph(26.0))
            } else {
                Either::Right(storm_glyph(26.0))
            };
            grid_row((
                label(crate::res::str::grid_day_n(n)).grid_align(Alignment::Leading),
                glyph,
                label(format!("{low:.0}°"))
                    .tabular()
                    .font(Font::Footnote)
                    .grid_align(Alignment::Trailing),
                range_bar(low, high, wmin, wmax),
                label(format!("{high:.0}°"))
                    .tabular()
                    .grid_align(Alignment::Trailing),
            ))
            .any()
        })
        .collect();
    pane(
        crate::res::str::grid_tab_composite(),
        grid(rows)
            .column_spacing(Space::M)
            .row_spacing(Space::S)
            .id(day::id!(grid_composite))
            .any(),
    )
}

/// An eager 100×8-cell grid (grows by 50 rows per tap) driven through `each`, with one
/// signal-bound cell: bumping it exercises the single-dirty-cell relayout path.
fn stress_demo() -> impl Piece {
    const COLS: i64 = 8;
    let rows = Signal::new(100i64);
    let hot = Signal::new(0i64);
    let body = grid((each(
        items(move || (0..rows.get()).collect::<Vec<i64>>(), |r: &i64| *r),
        move |slot| {
            let r = slot.key();
            let mut cells: Vec<AnyPiece> = Vec::with_capacity(COLS as usize);
            for c in 0..COLS {
                if r == 0 && c == 0 {
                    cells.push(
                        label(move || hot.get().to_string())
                            .tabular()
                            .id(day::id!(grid_stress_hot))
                            .any(),
                    );
                } else if c == COLS - 1 {
                    cells.push(
                        capsule()
                            .fill(if r % 2 == 0 { SKY } else { TEAL })
                            .height(8.0)
                            .grow(Dimension::Width)
                            .any(),
                    );
                } else {
                    cells.push(
                        label(((r * 37 + c * 11) % 97).to_string())
                            .tabular()
                            .font(Font::Footnote)
                            .grid_align(Alignment::Trailing)
                            .any(),
                    );
                }
            }
            grid_row(cells).any()
        },
    ),))
    .spacing(Space::XS)
    .align(Alignment::Leading)
    .id(day::id!(grid_stress));
    pane(
        crate::res::str::grid_tab_stress(),
        column((
            row((
                button(crate::res::str::grid_stress_add())
                    .action(move || rows.update(|r| *r += 50))
                    .id(day::id!(grid_stress_add)),
                button(crate::res::str::grid_stress_bump())
                    .action(move || hot.update(|h| *h += 1))
                    .id(day::id!(grid_stress_bump)),
            ))
            .spacing(Space::M),
            body,
        ))
        .spacing(Space::M)
        .align(HAlign::Leading)
        .any(),
    )
}
