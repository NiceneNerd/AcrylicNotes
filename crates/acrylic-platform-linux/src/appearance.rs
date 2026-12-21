//! The compositor's backdrop preference, via the `acrylic-glass` probe.
//!
//! `acrylic-glass` keeps the per-platform detection (on Linux: Wayland
//! session detection — `WAYLAND_DISPLAY`/`XDG_SESSION_TYPE`; X11 reports
//! opaque; on Windows: Mica). This adapter translates its answer into the
//! neutral [`Backdrop`] contract.

use acrylic_glass::GlassStyle;
use acrylic_platform::{AppearanceService, Backdrop};

/// The appearance service backed by the `acrylic-glass` probe.
#[derive(Debug, Clone, Copy, Default)]
pub struct GlassAppearance;

impl AppearanceService for GlassAppearance {
    fn preferred_backdrop(&self) -> Backdrop {
        to_backdrop(acrylic_glass::platform::native().probe().preferred)
    }
}

/// Map a `acrylic-glass` style to the neutral contract (exposed for tests
/// and future frontends).
#[must_use]
pub fn to_backdrop(style: GlassStyle) -> Backdrop {
    match style {
        GlassStyle::Blur => Backdrop::Blur,
        GlassStyle::Mica => Backdrop::Mica,
        GlassStyle::Acrylic => Backdrop::Acrylic,
        GlassStyle::Opaque | GlassStyle::Vibrancy | GlassStyle::LiquidGlass => Backdrop::Opaque,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_native_style_maps_to_its_backdrop() {
        assert_eq!(to_backdrop(GlassStyle::Blur), Backdrop::Blur);
        assert_eq!(to_backdrop(GlassStyle::Mica), Backdrop::Mica);
        assert_eq!(to_backdrop(GlassStyle::Acrylic), Backdrop::Acrylic);
        for opaque_like in [
            GlassStyle::Opaque,
            GlassStyle::Vibrancy,
            GlassStyle::LiquidGlass,
        ] {
            assert_eq!(to_backdrop(opaque_like), Backdrop::Opaque);
        }
    }

    #[test]
    fn the_probe_runs_and_returns_a_neutral_answer() {
        // The probe is environment-dependent (Wayland vs X11 vs Windows in
        // CI), so assert the shape, not the value.
        let backdrop = GlassAppearance.preferred_backdrop();
        assert!(matches!(
            backdrop,
            Backdrop::Opaque | Backdrop::Blur | Backdrop::Mica | Backdrop::Acrylic
        ));
    }
}
