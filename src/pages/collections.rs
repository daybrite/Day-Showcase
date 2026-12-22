// Copyright © The Daybrite Project
// SPDX-License-Identifier: MPL-2.0

//! The same keyed pattern library under a regular and a custom layout.
use crate::palette::{AMBER, AZURE, CORAL, INK, SKY, TEAL, VIOLET};
use day::prelude::*;
use std::ops::Range;

const COUNT: usize = 24_000;
const GAP: f64 = 6.;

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
fn pattern(item: ItemSlot<usize, usize>, selected: Signal<Vec<usize>>) -> impl Piece {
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
                .action(move || target.set(Some(CollectionTarget::new(COUNT - 1))))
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
        collection(indexed_items(|| COUNT, |i| i, |i| *i), move |item| {
            pattern(item, selected)
        })
        .multi_selection(selected)
        .viewport(viewport)
        .scroll_to_item(target)
        .layout_by(move || {
            let tiles = grid_layout().columns(Columns::adaptive(108.)).spacing(GAP);
            match layout.get() {
                1 => Box::new(Mosaic),
                2 => {
                    let mut sections = section_layout(Mosaic).spacing(GAP);
                    for start in (6..COUNT).step_by(30) {
                        sections = sections.starting_at(start, tiles);
                        if start + 24 < COUNT {
                            sections = sections.starting_at(start + 24, Mosaic);
                        }
                    }
                    Box::new(sections)
                }
                _ => Box::new(tiles),
            }
        })
        .grow(Dimension::Both),
    ))
    .spacing(Space::S)
    .padding(Space::M)
    .grow(Dimension::Both)
    .any()
}
