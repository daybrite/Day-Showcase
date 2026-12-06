use day::prelude::*;

use crate::gallery;
use crate::{Dest, Group};

/// The app identity is shared with Settings. Directory links follow the same destination
/// table as the sidebar, including the current platform's availability checks.
pub(crate) fn about_page() -> AnyPiece {
    let destinations = crate::destinations();
    let mut sections = Vec::new();
    for group in [
        Group::Controls,
        Group::Layout,
        Group::Navigation,
        Group::Data,
        Group::Graphics,
        Group::Platform,
        Group::App,
    ] {
        let links: Vec<_> = destinations
            .iter()
            .filter(|dest| dest.group == group)
            .map(destination_link)
            .collect();
        if !links.is_empty() {
            sections.push(
                directory_section((group.title())(), gallery::actions(links))
                    .id(day::id!(about_group, group.id()))
                    .any(),
            );
        }
    }
    crate::widgets::page_cards(
        crate::res::str::nav_about(),
        day::id!(about_title),
        column((
            crate::prefs().about_page(),
            gallery::balanced(2, sections),
            directory_section(
                crate::res::str::about_links_title(),
                gallery::actions((
                    link(
                        crate::res::str::about_link_docs(),
                        "https://daybrite.dev/docs",
                    )
                    .id(day::id!(about_docs)),
                    link(crate::res::str::about_link_source(), crate::SOURCE_REPO)
                        .id(day::id!(about_source)),
                    link(
                        crate::res::str::about_link_day(),
                        "https://github.com/daybrite/day",
                    )
                    .id(day::id!(about_day)),
                )),
            )
            .id(day::id!(about_links)),
        ))
        .spacing(Space::L)
        .align(HAlign::Leading)
        .grow(Dimension::Width),
    )
    .any()
}

fn destination_link(dest: &Dest) -> AnyPiece {
    let section = dest.section;
    button((dest.title)())
        .action(move || {
            navigate_to(&section);
        })
        .id(day::id!(about_open, section.key()))
        .any()
}

fn directory_section(title: LocalizedText, links: impl Piece) -> impl Piece {
    column((label(title).font(Font::Headline), links))
        .spacing(Space::S)
        .align(HAlign::Leading)
        .grow(Dimension::Width)
}
