//! The app icons, carried inside the binary so a bare one (a release download, `cargo run`) looks the
//! same as an installed one. Text is set in the desktop's own font.

use std::path::PathBuf;

use gtk4::glib;

const APP_ID: &str = "local.meridian.Meridian";

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        /// The app icons to choose from in Settings, by name.
        pub const ICONS: &[(&str, &[u8])] =
            &[$(($name, include_bytes!(concat!("../../site/shared/icons/", $name, ".png")))),*];
    };
}
icons!(
    "checklist-dark",
    "checklist-light",
    "checkmark-dark",
    "checkmark-light",
    "columns-dark",
    "columns-light",
    "cycle-dark",
    "cycle-light",
    "focus-dark",
    "focus-light",
    "forward-dark",
    "forward-light",
    "modules-dark",
    "modules-light",
    "progress-dark",
    "progress-light",
    "roadmap-dark",
    "roadmap-light",
    "stack-dark",
    "stack-light",
);
pub const DEFAULT_ICON: &str = "columns-dark";

/// The app icon `name` (or the default) as a texture, for the title bar.
pub fn icon_texture(name: &str) -> Option<gtk4::gdk::Texture> {
    let bytes = ICONS.iter().find(|(n, _)| *n == name).map_or(ICONS[4].1, |(_, b)| b);
    gtk4::gdk::Texture::from_bytes(&glib::Bytes::from_static(bytes)).ok()
}

/// Where launchers look for the app icon.
pub fn icon_path() -> PathBuf {
    glib::user_data_dir().join(format!("icons/hicolor/256x256/apps/{APP_ID}.png"))
}

/// Writes the icon `name` where launchers look for it.
pub fn set_icon(name: &str) -> std::io::Result<()> {
    let bytes = ICONS.iter().find(|(n, _)| *n == name).map_or(ICONS[4].1, |(_, b)| b);
    let path = icon_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, bytes)
}

/// Puts the chosen (or default) icon in place on the first run of a bare binary, and again when the
/// one there is an older version's drawing.
pub fn ensure_icon(chosen: &str) {
    let there = std::fs::read(icon_path()).unwrap_or_default();
    if !ICONS.iter().any(|(_, png)| *png == there) {
        let _ = set_icon(if chosen.is_empty() { DEFAULT_ICON } else { chosen });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn carries_every_icon() {
        assert_eq!(super::ICONS[4].0, super::DEFAULT_ICON);
        assert!(super::ICONS.iter().all(|(_, png)| png.starts_with(b"\x89PNG")));
    }
}
