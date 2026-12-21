//! Glass backdrop integration (M4c).
//!
//! The platform decides what backdrop it can offer; the appearance
//! service (`acrylic-platform` trait, Linux adapter delegates to the
//! `acrylic-glass` probe) reports its preference, and this module
//! turns the answer into a libcosmic request.
//!
//! * **Linux** — the compositor owns the blur, so "applying" it means asking
//!   the toolkit (`Action::BlurEnabled` → `iced::window::enable_blur`, the
//!   Wayland `ext-background-effect-v1` protocol) and keeping our own surfaces
//!   translucent — the editor overlay and dialog alpha do that.
//! * **Windows** — the application reports the material (Mica or Acrylic) to
//!   the libcosmic backdrop layer, which asks DWM for it and keeps
//!   the theme translucent while the material is active.
//!
//! Whether the compositor (or DWM) actually draws the blur is up to it: a
//! compositor without support shows the translucent surfaces unblurred, and a
//! Windows build without Mica keeps the opaque fallback. Neither is an error.

use acrylic_glass::GlassStyle;
use acrylic_platform::Backdrop;

use crate::settings::GlassMaterial;

/// What to request from the platform: the appearance service's preferred
/// style when glass is enabled, otherwise opaque. On Windows the user's
/// material choice picks between Mica and Acrylic.
///
/// On Linux, [`Backdrop::apply`-style blur requests] deliberately report
/// blur as not-applicable (the toolkit delegates to the compositor), so
/// the adapter's *preferred* capability is the honest answer here.
#[must_use]
pub fn plan(glass_enabled: bool, preferred: Backdrop, material: GlassMaterial) -> GlassStyle {
    if !glass_enabled {
        return GlassStyle::Opaque;
    }
    match preferred {
        Backdrop::Blur => GlassStyle::Blur,
        Backdrop::Mica | Backdrop::Acrylic => match material {
            GlassMaterial::Mica => GlassStyle::Mica,
            GlassMaterial::Acrylic => GlassStyle::Acrylic,
        },
        Backdrop::Opaque => GlassStyle::Opaque,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_glass_is_opaque() {
        for material in GlassMaterial::ALL {
            assert_eq!(plan(false, Backdrop::Blur, material), GlassStyle::Opaque);
            assert_eq!(plan(false, Backdrop::Mica, material), GlassStyle::Opaque);
        }
    }

    #[test]
    fn enabled_glass_follows_the_appearance_service() {
        assert_eq!(
            plan(true, Backdrop::Blur, GlassMaterial::Mica),
            GlassStyle::Blur
        );
        assert_eq!(
            plan(true, Backdrop::Opaque, GlassMaterial::Acrylic),
            GlassStyle::Opaque
        );
    }

    #[test]
    fn windows_material_choice_picks_mica_or_acrylic() {
        assert_eq!(
            plan(true, Backdrop::Mica, GlassMaterial::Mica),
            GlassStyle::Mica
        );
        assert_eq!(
            plan(true, Backdrop::Mica, GlassMaterial::Acrylic),
            GlassStyle::Acrylic
        );
        assert_eq!(
            plan(true, Backdrop::Acrylic, GlassMaterial::Mica),
            GlassStyle::Mica
        );
        assert_eq!(
            plan(true, Backdrop::Acrylic, GlassMaterial::Acrylic),
            GlassStyle::Acrylic
        );
    }
}
