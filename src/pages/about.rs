use day::prelude::*;

/// The first destination: the app's About, the same page the Settings window's About entry
/// shows (docs/settings.md). It is a whole page on every toolkit: the identity hero, then the
/// details, links and licenses `about()` in lib.rs declares, and on the phones a stack of its
/// own that the Licenses page pushes onto.
pub(crate) fn about_page() -> AnyPiece {
    crate::prefs().about_page()
}
