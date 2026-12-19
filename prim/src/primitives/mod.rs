//! The primitives, one per file (primlib's `primlib/primitives/`): each
//! writes the same `.prim` file as the Python's `python3 -m primlib export
//! <key>`.

pub mod r#box;
pub mod box_corner;
pub mod box_edge;
pub mod cone;
pub mod cylinder;
pub mod hex_shank;
pub mod hex_socket;
pub mod hinge;
pub mod hole;
pub mod obround;
pub mod panel;
pub mod pin;
pub mod plate;
pub mod rail15;
pub mod rail15_housing;
pub mod rail_catch;
pub mod rail_dovetail;
pub mod rail_dovetail_housing;
pub mod rail_end;
pub mod rail_mount_plate;
pub mod rotary_latch;
pub mod sleeve;
pub mod sleeve_clearance;
pub mod sphere;
pub mod stencil;
pub mod strap_anchor;
pub mod support;
pub mod support_half;
pub mod support_rect;
pub mod topeak_rail;
pub mod topeak_rail_housing;
pub mod twist_plug;
pub mod twist_socket;

use crate::primitive::Primitive;

/// Every primitive, by key, sorted.
pub fn available() -> Vec<&'static dyn Primitive> {
    let mut all: Vec<&'static dyn Primitive> = vec![
        &r#box::Box,
        &box_corner::BoxCorner,
        &box_edge::BoxEdge,
        &cone::Cone,
        &cylinder::Cylinder,
        &hex_shank::HexShankC,
        &hex_shank::HexShankE,
        &hex_socket::HexSocket,
        &hinge::Hinge,
        &hole::Hole,
        &obround::Obround,
        &panel::Panel,
        &pin::Pin,
        &plate::Plate,
        &rail15::Rail15,
        &rail15_housing::Rail15Housing,
        &rail_catch::RailCatch,
        &rail_dovetail::RailDovetail,
        &rail_dovetail_housing::RailDovetailHousing,
        &rail_end::RailEnd,
        &rail_mount_plate::RailMountPlate,
        &rotary_latch::RotaryLatch,
        &sleeve::Sleeve,
        &sleeve_clearance::SleeveClearance,
        &sphere::Sphere,
        &stencil::Stencil,
        &strap_anchor::StrapAnchor,
        &support::Support,
        &support_half::SupportHalf,
        &support_rect::SupportRect,
        &topeak_rail::TopeakRail,
        &topeak_rail_housing::TopeakRailHousing,
        &twist_plug::TwistPlug,
        &twist_socket::TwistSocket,
    ];
    all.sort_by_key(|p| p.key());
    all
}

/// The primitive `key`.
pub fn get(key: &str) -> Option<&'static dyn Primitive> {
    available().into_iter().find(|p| p.key() == key)
}
