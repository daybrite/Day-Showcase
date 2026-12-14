// Copyright © The Daybrite Project
// SPDX-License-Identifier: MPL-2.0

//! The Galaxy simulation shared with the GPU surface piece’s standalone demo.

use day::prelude::*;

pub(crate) fn gpu_surface_page() -> AnyPiece {
    day_piece_gpu_surface_wgpu::galaxy_page().any()
}
