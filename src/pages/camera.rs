use day::async_image::{ContentMode, async_image};
use day::prelude::*;
use day_part_permissions::{self as perms, Permission, Status};
use day_piece_camera::{CameraState, Facing, Photo, camera};

use crate::res::str as tr;

#[cfg(target_os = "android")]
mod android_share;

#[cfg(any(target_os = "ios", target_os = "android"))]
fn share_photo(photo: &Photo) {
    #[cfg(target_os = "ios")]
    let opened = url::Url::from_file_path(&photo.path)
        .is_ok_and(|url| Share::url(url).anchor(day::id!(camera_share)).present());
    #[cfg(target_os = "android")]
    let opened = android_share::present(&photo.path);
    if !opened {
        day::task(async {
            alert(tr::camera_share_photo())
                .message(tr::share_demo_failed())
                .button(tr::ok(), ())
                .present()
                .await;
        });
    }
}

pub(crate) fn camera_page() -> AnyPiece {
    let permission = Signal::new(perms::status(Permission::Camera));
    let state = Signal::new(CameraState::Idle);
    let facing = Signal::new(Facing::Back);
    let shutter = Trigger::new();
    let taking = Signal::new(false);
    let photo: Signal<Option<Photo>> = Signal::new(None);
    let preview = Signal::new(None);
    Effect::new(move || {
        let shot = photo.get();
        preview.set(shot.and_then(|p| p.bytes().ok()));
        taking.set(false);
    });
    Effect::new(move || {
        if state.get() != CameraState::Running {
            taking.set(false);
        }
    });

    let ready = move || state.get() == CameraState::Running && !taking.get();
    let display = when(
        move || preview.get().is_some(),
        move || {
            let review = viewport(
                async_image(preview)
                    .content_mode(ContentMode::Fit)
                    .id(day::id!(camera_photo)),
            )
            .overlay_aligned(
                Alignment::TopTrailing,
                button(tr::camera_close_photo())
                    .icon(crate::res::vectors::xmark.symbol())
                    .icon_only()
                    .tint(Color::hex(0x343438))
                    .action(move || {
                        state.set(CameraState::Idle);
                        photo.set(None);
                    })
                    .id(day::id!(camera_close))
                    .frame(48.0, 48.0)
                    .padding(Space::S),
            );
            #[cfg(any(target_os = "ios", target_os = "android"))]
            let review = review.overlay_aligned(
                Alignment::TopLeading,
                button(tr::camera_share_photo())
                    .icon(crate::res::vectors::square_and_arrow_up.symbol())
                    .icon_only()
                    .tint(Color::hex(0x343438))
                    .action(move || {
                        if let Some(shot) = photo.get_untracked() {
                            share_photo(&shot);
                        }
                    })
                    .id(day::id!(camera_share))
                    .frame(48.0, 48.0)
                    .padding(Space::S),
            );
            review
        },
    )
    .otherwise(move || {
        let capture = button(tr::camera_take_photo())
            .icon(crate::res::vectors::camera.symbol())
            .icon_only()
            .tint(Color::WHITE)
            .enabled(ready)
            .action(move || {
                if ready() {
                    taking.set(true);
                    shutter.notify();
                }
            })
            .id(day::id!(camera_shoot))
            .frame(60.0, 60.0)
            // Material insets its native button background vertically. Fill the full
            // square behind it so the shutter disc stays concentric with the outer ring.
            .surface(
                Surface::new()
                    .fill(Color::WHITE)
                    .corner_radius(Corner::CAPSULE),
            )
            .padding(3.0)
            .surface(
                Surface::new()
                    .corner_radius(Corner::CAPSULE)
                    .border(Color::WHITE, 2.0),
            );
        let flip = button(tr::camera_flip())
            .image(crate::res::vectors::camera_switch)
            .icon_only()
            .tint(Color::hex(0x343438))
            .enabled(ready)
            .action(move || facing.update(|f| *f = f.flipped()))
            .id(day::id!(camera_flip))
            .frame(48.0, 48.0);
        let bar = capture
            .aligned(Alignment::Center)
            .grow(Dimension::Width)
            .overlay_aligned(Alignment::Trailing, flip.padding(Space::S))
            .padding(Insets::symmetric(0.0, 8.0))
            .background(Color::rgba(0.0, 0.0, 0.0, 0.74));
        viewport(
            camera()
                .facing(facing)
                .active(move || permission.get() == Status::Granted)
                .capture(shutter)
                .state(state)
                .photo(photo)
                .id(day::id!(camera_view)),
        )
        .overlay_aligned(Alignment::Bottom, bar)
    });

    let status = move || {
        label(move || {
            if taking.get() {
                tr::camera_taking()
            } else if photo.get().is_some() && preview.get().is_none() {
                tr::camera_failed()
            } else {
                match state.get() {
                    CameraState::Running => tr::camera_ready(),
                    CameraState::Starting => tr::camera_starting(),
                    CameraState::Unavailable => tr::camera_unavailable(),
                    CameraState::Error(_) => tr::camera_failed(),
                    CameraState::Idle | CameraState::Denied => tr::camera_permission_label(),
                }
            }
        })
        .font(Font::Caption)
        .secondary()
        .id(day::id!(camera_state))
    };

    crate::widgets::page(
        tr::nav_camera(),
        day::id!(camera_title),
        column((
            when(
                move || permission.get() != Status::Granted,
                move || permission_prompt(permission),
            ),
            display,
            when(move || preview.get().is_none(), status),
        ))
        .spacing(Space::S)
        .max_width(440.0)
        .aligned(Alignment::Center)
        .grow(Dimension::Width),
    )
    .any()
}

fn viewport(content: impl Piece) -> impl Piece {
    content
        .aspect_ratio(0.8)
        .grow(Dimension::Width)
        .background(Color::BLACK)
}

fn permission_prompt(permission: Signal<Status>) -> impl Piece {
    column((
        label(tr::permission_camera()).id(day::id!(camera_perm)),
        button(move || {
            let _ = permission.get();
            if perms::can_prompt(Permission::Camera) {
                tr::perm_request()
            } else {
                tr::perm_open_settings()
            }
        })
        .bordered()
        .action(move || {
            if perms::can_prompt(Permission::Camera) {
                let setter = permission.setter();
                perms::request(Permission::Camera, move |status| setter.set(status));
            } else {
                perms::open_settings(Permission::Camera);
            }
        })
        .id(day::id!(camera_perm_action)),
    ))
    .spacing(Space::S)
}
