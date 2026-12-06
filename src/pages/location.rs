use crate::res::str as text;
use day::prelude::*;
use day_part_location::{Accuracy, Fix, LocationError, geocoder, geoguess};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

pub(crate) fn location_page() -> AnyPiece {
    crate::widgets::page_cards(
        text::nav_location(),
        day::id!(location_title),
        column((country_estimates(), live_location()))
            .spacing(Space::L)
            .grow(Dimension::Width),
    )
    .any()
}

fn country_estimates() -> AnyPiece {
    let candidates = geoguess::estimate();
    let height = 48.0 * candidates.len().max(1) as f64;
    let rows = list(
        items(
            move || candidates.clone(),
            |c: &geoguess::Candidate| c.country.to_owned(),
        ),
        |slot: ItemSlot<geoguess::Candidate, String>| {
            list_item(move || text::location_country_name(slot.get().country).format())
                .detail(move || {
                    text::fmt_percent(f64::from(slot.get().confidence_percent) / 100.0).format()
                })
                .id_of(move || day::id!(country_candidate, slot.key()))
        },
    )
    .row_height(RowHeight::Uniform(48.0))
    .empty(|| label(text::location_no_estimate()))
    .height(height)
    .id(day::id!(country_estimates));
    crate::gallery::panel(
        text::location_country_estimate(),
        (rows, crate::gallery::note(text::location_score_note())),
    )
}

fn coordinates(fix: Option<&Result<Fix, LocationError>>) -> String {
    match fix {
        Some(Ok(f)) => text::location_coords(text::LocationCoords {
            lat: format!("{:.5}", f.latitude),
            lon: format!("{:.5}", f.longitude),
        })
        .format(),
        Some(Err(LocationError::PermissionDenied)) => text::location_permission_needed().format(),
        Some(Err(LocationError::Disabled)) => text::location_disabled().format(),
        Some(Err(LocationError::Timeout)) => text::location_timeout().format(),
        Some(Err(_)) => text::location_unavailable().format(),
        None if day_part_location::is_available() => text::location_waiting().format(),
        None => text::location_unavailable().format(),
    }
}

// Reuse the name while fixes are within about 250 metres of the query, including across the date line.
fn nearby(a: (f64, f64), b: (f64, f64)) -> bool {
    let dx =
        ((a.1 - b.1 + 180.0).rem_euclid(360.0) - 180.0) * ((a.0 + b.0) / 2.0).to_radians().cos();
    (a.0 - b.0).hypot(dx) < 0.00225
}

type PlaceResult = Option<((f64, f64), Result<Option<String>, geocoder::Error>)>;

fn live_location() -> AnyPiece {
    let fix = Signal::new(None::<Result<Fix, LocationError>>);
    let place = Signal::<PlaceResult>::new(None);
    let running = Signal::new(false);
    let watch = Rc::new(RefCell::new(None::<day_part_location::Watch>));
    let generation = Arc::new(AtomicU64::new(0));
    let held = watch.clone();
    let lifecycle = generation.clone();
    Scope::current().on_cleanup(move || {
        lifecycle.fetch_add(1, Ordering::Relaxed);
        held.borrow_mut().take();
    });

    crate::gallery::panel(
        text::location_live(),
        (
            super::system::permission_row(
                text::location_permission(),
                day_part_permissions::Permission::Location,
                day::id!(location_perm),
            ),
            labeled(
                text::nav_location(),
                label(move || fix.with(|f| coordinates(f.as_ref())))
                    .selectable()
                    .id(day::id!(location_coords)),
            ),
            labeled(
                text::location_place_name(),
                label(move || {
                    let Some(Ok(f)) = fix.get() else {
                        return text::location_unknown().format();
                    };
                    match place.get() {
                        Some((point, value)) if nearby(point, (f.latitude, f.longitude)) => {
                            match value {
                                Ok(Some(name)) => name,
                                Ok(None) => text::location_place_missing().format(),
                                Err(_) => text::location_place_unavailable().format(),
                            }
                        }
                        _ => text::location_unknown().format(),
                    }
                })
                .selectable()
                .id(day::id!(location_place)),
            ),
            labeled(
                text::location_altitude(),
                label(move || {
                    fix.get()
                        .and_then(Result::ok)
                        .and_then(|f| f.altitude)
                        .map_or_else(
                            || text::location_unknown().format(),
                            |a| text::location_meters(a.round() as i64).format(),
                        )
                })
                .id(day::id!(location_altitude)),
            ),
            labeled(
                text::location_accuracy(),
                label(move || {
                    fix.get()
                        .and_then(Result::ok)
                        .and_then(|f| f.accuracy_m)
                        .map_or_else(
                            || text::location_unknown().format(),
                            |a| text::location_radius(a.round() as i64).format(),
                        )
                })
                .id(day::id!(location_accuracy)),
            ),
            button(move || {
                if running.get() {
                    text::location_stop().format()
                } else {
                    text::location_start().format()
                }
            })
            .bordered()
            .action(move || {
                generation.fetch_add(1, Ordering::Relaxed);
                if running.get() {
                    watch.borrow_mut().take();
                    running.set(false);
                    return;
                }
                // A terminal provider error can leave a stopped subscription in the slot.
                watch.borrow_mut().take();
                running.set(true);
                place.set(None);
                fix.set(None);
                let serial = generation.clone();
                let write_fix = fix.setter();
                let write_running = running.setter();
                let write_place = place.setter();
                let mut last: Option<(f64, (f64, f64))> = None;
                let retry = Arc::new(std::sync::atomic::AtomicBool::new(false));
                let handle = day_part_location::watch(Accuracy::Best, move |update| {
                    if matches!(
                        update,
                        Err(LocationError::PermissionDenied
                            | LocationError::Disabled
                            | LocationError::Unavailable)
                    ) {
                        write_running.set(false);
                    }
                    // LocationManager can deliver an old last-known fix before its first live fix.
                    let point = update
                        .as_ref()
                        .ok()
                        .filter(|f| {
                            f.timestamp_ms
                                .is_none_or(|t| day::now_epoch_millis().abs_diff(t) <= 300_000)
                        })
                        .map(|f| (f.latitude, f.longitude));
                    write_fix.set(Some(update));
                    let Some(point) = point else {
                        return;
                    };
                    let now = day::frame::now_secs();
                    if last.is_some_and(|(time, origin)| {
                        now - time < 60.0
                            || (nearby(point, origin) && !retry.load(Ordering::Relaxed))
                    }) {
                        return;
                    }
                    last = Some((now, point));
                    retry.store(false, Ordering::Relaxed);
                    let retry = retry.clone();
                    let serial = serial.clone();
                    let request = serial.fetch_add(1, Ordering::Relaxed) + 1;
                    geocoder::reverse(point.0, point.1, move |places| {
                        if serial.load(Ordering::Relaxed) != request {
                            return;
                        }
                        retry.store(places.is_err(), Ordering::Relaxed);
                        let name = places.map(|places| {
                            places.into_iter().find_map(|p| {
                                [p.address, p.name, p.locality, p.country]
                                    .into_iter()
                                    .flatten()
                                    .find(|s| !s.trim().is_empty())
                            })
                        });
                        write_place.set(Some((point, name)));
                    });
                });
                *watch.borrow_mut() = Some(handle);
            })
            .id(day::id!(location_toggle)),
        ),
    )
}
