//! Acrylic Notes — libcosmic GUI (M4a shell).
//!
//! One window: sidebar file tree, tabs, a syntax-highlighted source editor
//! (iced `text_editor` + syntect Markdown grammar) and a reading view
//! rendered from `acrylic-md`'s IR. The M0 glass spike is gone; glass returns
//! in M4c through `acrylic-glass`.

mod app;
mod drag;
mod editor_text;
mod glass;
mod highlight;
mod live;
mod panels;
mod reading;
mod scroll;
mod settings;
mod view;

use app::AcrylicNotes;

fn main() -> cosmic::iced::Result {
    let settings = cosmic::app::Settings::default().size(cosmic::iced::Size::new(1180.0, 760.0));

    cosmic::app::run::<AcrylicNotes>(settings, ())
}
