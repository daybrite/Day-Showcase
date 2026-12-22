// Copyright © The Daybrite Project
// SPDX-License-Identifier: MPL-2.0

//! The same keyed pattern library under a regular and a custom layout.
use crate::palette::{AMBER, AZURE, CORAL, INK, SKY, TEAL, VIOLET};
use day::prelude::*;
use std::ops::Range;

const COUNT: usize = 24_000;
const GAP: f64 = 6.;
const GROUP: usize = 30;
const STRIDE: usize = GROUP + 1;
const GROUPS: usize = COUNT / GROUP;

fn position(i: usize) -> usize {
    i + i / GROUP + 1
}
fn pattern_index(position: usize) -> usize {
    position - position / STRIDE - 1
}

fn sections(mode: usize) -> CollectionSections {
    let heading = grid_layout().item_length(34.);
    let grid = grid_layout().columns(Columns::adaptive(108.)).spacing(GAP);
    let mut sections = section_layout(heading).pin_header().spacing(GAP);
    for group in 0..GROUPS {
        let header = group * STRIDE;
        if header > 0 {
            sections = sections.starting_at(header, heading).pin_header();
        }
        sections = match mode {
            1 => sections.starting_at(header + 1, Mosaic),
            2 => sections
                .starting_at(header + 1, Mosaic)
                .starting_at(header + 7, grid),
            _ => sections.starting_at(header + 1, grid),
        };
    }
    sections
}

/// Three tiles per group. The large tile alternates sides. Compute the
/// intersecting groups directly even when jumping to the final screen.
struct Mosaic;
fn metrics(w: f64) -> (usize, f64) {
    let groups = (w / 360.).floor().max(1.) as usize;
    (groups, (w + GAP) / groups as f64 / 3.)
}
impl CollectionLayout for Mosaic {
    fn extent(&self, count: usize, w: f64) -> f64 {
        let (groups, u) = metrics(w);
        (count.div_ceil(groups * 3) as f64 * 2. * u - GAP).max(0.)
    }
    fn frame(&self, i: usize, w: f64) -> Rect {
        let (groups, u) = metrics(w);
        let g = i / 3;
        let large = i.is_multiple_of(3);
        let flip = (g / groups + g % groups) % 2 == 1;
        let x = match (large, flip) {
            (true, true) => 1.,
            (false, false) => 2.,
            _ => 0.,
        };
        let side = if large { u * 2. } else { u };
        let y = 2 * (g / groups) + usize::from(i % 3 == 2);
        Rect::new(
            (g % groups) as f64 * 3. * u + x * u,
            y as f64 * u,
            (side - GAP).max(1.),
            (side - GAP).max(1.),
        )
    }
    fn indices(&self, range: Range<f64>, count: usize, w: f64) -> Vec<usize> {
        let (groups, u) = metrics(w);
        let first = (range.start / (2. * u)).floor() as usize * groups * 3;
        let end = (range.end / (2. * u)).ceil() as usize * groups * 3;
        (first..end.min(count))
            .filter(|&i| {
                let r = self.frame(i, w);
                r.origin.y < range.end && r.origin.y + r.size.height > range.start
            })
            .collect()
    }
}
fn pattern(
    item: ItemSlot<usize, usize>,
    selected: Signal<Vec<usize>>,
    hover: Signal<Option<usize>>,
    order: Signal<Vec<usize>>,
) -> impl Piece {
    canvas(move |draw: &mut Draw, size: Size| {
        let i = item.get();
        let colors = [INK, AMBER, TEAL, AZURE, VIOLET, CORAL, SKY];
        let a = colors[i % colors.len()];
        let b = colors[(i + 1 + i / 7 % 6) % colors.len()];
        let c = colors[(i + 3 + i / 42 % 4) % colors.len()];
        let d = size.width.min(size.height);
        draw.fill(Shape::RoundedRect(Rect::new(0., 0., d, d), 8.), a);
        let n = 2 + i / 13 % 4;
        let u = 0.84 * d / n as f64;
        for row in 0..n {
            for col in 0..n {
                let x = d * 0.08 + col as f64 * u;
                let y = d * 0.08 + row as f64 * u;
                let flip = ((i + 1).rotate_left((row * n + col) as u32) % 11) < 5;
                let (base, accent) = if flip { (b, c) } else { (c, b) };
                draw.fill(Shape::Ellipse(Rect::new(x, y, u, u)), base);
                let h = u * 0.5;
                let dx = if (col + i).is_multiple_of(2) { 0. } else { h };
                let dy = if (row + i / 5).is_multiple_of(2) {
                    0.
                } else {
                    h
                };
                draw.fill(Shape::Rect(Rect::new(x + dx, y + dy, h, h)), base);
                draw.fill(
                    Shape::Ellipse(Rect::new(
                        x + dx * 0.7 + u * 0.12,
                        y + dy * 0.7 + u * 0.12,
                        u * 0.41,
                        u * 0.41,
                    )),
                    accent,
                );
            }
        }
        if hover
            .get()
            .is_some_and(|at| order.with(|ids| ids[pattern_index(at)] == i))
        {
            draw.fill(
                Shape::RoundedRect(Rect::new(0., 0., d, d), 8.),
                Color::rgba(1., 1., 1., 0.45),
            );
        }
        if selected.with(|v| v.contains(&i)) {
            draw.fill(
                Shape::Ellipse(Rect::new(d - 31., 5., 26., 26.)),
                Color::hex(0xffffff),
            );
            draw.fill(Shape::Ellipse(Rect::new(d - 26., 10., 16., 16.)), INK);
        }
    })
    .grow(Dimension::Both)
    .id_of(move || day::id!(pattern, item.key()))
    .a11y(move |a| {
        a.role(Role::Button)
            .label(move || crate::res::str::patterns_tile((item.get() + 1).to_string()).format())
            .selected(move || selected.with(|v| v.contains(&item.key())))
    })
}
pub(crate) fn collections_page() -> AnyPiece {
    let layout = Signal::new(0_usize);
    let order = Signal::new((0..COUNT).collect::<Vec<_>>());
    let hover = Signal::new(None);

    let selected = Signal::new(Vec::<usize>::new());
    let target = Signal::new(None);
    let viewport = Signal::new(CollectionViewport::default());
    column((
        label(crate::res::str::patterns_title()).font(Font::Title2),
        label(crate::res::str::patterns_hint()).secondary(),
        row((
            picker(
                layout,
                [
                    (0, crate::res::str::patterns_grid()),
                    (1, crate::res::str::patterns_mosaic()),
                    (2, crate::res::str::patterns_mixed()),
                ],
            )
            .segmented()
            .id(day::id!(pattern_layout)),
            spacer(),
            button(crate::res::str::patterns_first())
                .action(move || target.set(Some(CollectionTarget::new(0))))
                .id(day::id!(patterns_first)),
            button(crate::res::str::patterns_last())
                .action(move || target.set(Some(CollectionTarget::new(position(COUNT - 1)))))
                .id(day::id!(patterns_last)),
        ))
        .spacing(Space::S),
        label(move || {
            crate::res::str::patterns_status(crate::res::str::PatternsStatus {
                count: COUNT.to_string(),
                live: viewport.with(|v| v.realized.len()).to_string(),
                chosen: selected.with(Vec::len).to_string(),
            })
            .format()
        })
        .font(Font::Footnote)
        .tabular()
        .id(day::id!(patterns_status)),
        collection(
            indexed_items(
                move || order.with(Vec::len) + GROUPS,
                move |i| {
                    if i.is_multiple_of(STRIDE) {
                        COUNT + i / STRIDE
                    } else {
                        order.with_untracked(|ids| ids[pattern_index(i)])
                    }
                },
                |i| *i,
            ),
            move |item| {
                if item.get() >= COUNT {
                    row((
                        label(move || {
                            crate::res::str::patterns_group((item.get() - COUNT + 1).to_string())
                                .format()
                        })
                        .font(Font::Headline)
                        .a11y(|a| a.role(Role::Heading(2))),
                        spacer(),
                    ))
                    .padding(Space::S)
                    .grow(Dimension::Both)
                    .background(Ink::system(SystemColor::Background))
                    .id_of(move || day::id!(pattern_group, item.get() - COUNT))
                    .any()
                } else {
                    pattern(item, selected, hover, order).any()
                }
            },
        )
        .template(|i| u64::from(i.is_multiple_of(STRIDE)))
        .multi_selection(selected)
        .viewport(viewport)
        .scroll_to_item(target)
        .reorder_hover(hover)
        .on_reorder(move |from, to| {
            order.update(|ids| {
                let moved = ids.remove(pattern_index(from));
                ids.insert(pattern_index(to), moved);
            });
        })
        .locate(move |id| {
            order.with_untracked(|ids| ids.iter().position(|i| i == id).map(position))
        })
        .layout_by(move || Box::new(sections(layout.get())))
        .animate_layout(210)
        .grow(Dimension::Both),
    ))
    .spacing(Space::S)
    .padding(Space::M)
    .grow(Dimension::Both)
    .any()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn headers_do_not_count_as_patterns() {
        for i in 0..COUNT {
            assert_eq!(pattern_index(position(i)), i);
            assert!(!position(i).is_multiple_of(STRIDE));
        }
        assert_eq!(position(COUNT - 1), COUNT + GROUPS - 1);
    }
}
