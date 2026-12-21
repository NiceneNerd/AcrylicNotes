//! Visual appearance: what backdrop the platform can offer.
//!
//! The contract stays neutral: a frontend asks "what backdrop does the
//! platform prefer?", and the toolkit request (Wayland
//! `ext-background-effect-v1`, Windows DWM backdrop materials) is native
//! detail inside the adapter.

use serde::{Deserialize, Serialize};

/// The backdrop style the platform prefers for app windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Backdrop {
    /// Paint an opaque surface; no backdrop effect requested.
    #[serde(rename = "opaque")]
    Opaque,
    /// Ask the platform/toolkit for a blurred backdrop. Whether the
    /// compositor actually blurs stays its decision (COSMIC's
    /// frosted-windows setting); lack of blur is never an error.
    #[serde(rename = "blur")]
    Blur,
    /// Windows 11 Mica (wallpaper-sampling) material.
    #[serde(rename = "mica")]
    Mica,
    /// Windows Acrylic (blurred) material.
    #[serde(rename = "acrylic")]
    Acrylic,
}

/// Reports the platform's visual appearance preferences.
pub trait AppearanceService: Send + Sync {
    /// The backdrop the platform prefers right now.
    fn preferred_backdrop(&self) -> Backdrop;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backdrop_round_trips_through_the_wire_format() {
        for backdrop in [
            Backdrop::Opaque,
            Backdrop::Blur,
            Backdrop::Mica,
            Backdrop::Acrylic,
        ] {
            let json = serde_json::to_string(&backdrop).unwrap();
            assert_eq!(
                serde_json::from_str::<Backdrop>(&json).unwrap(),
                backdrop,
                "round trip failed for {json}"
            );
        }
    }
}
