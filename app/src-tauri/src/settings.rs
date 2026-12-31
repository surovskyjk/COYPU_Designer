//! What the app remembers between two starts: the language and the colours, and nothing about the user's work.

use std::path::{Path, PathBuf};

use coypu_designer_files as files;
use coypu_designer_sheet::language::Language;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

/// The colours of the window. The design manual of COYPU begins with the light ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// As the system is set, also when that changes.
    System,
    #[default]
    Light,
    /// Warm and softer than the light ones.
    Paper,
    Dark,
    Contrast,
}

impl Theme {
    /// The same for the frame of the window, which the page cannot colour. None follows the system.
    pub fn of_window(self) -> Option<tauri::Theme> {
        match self {
            Self::System => None,
            Self::Light | Self::Paper | Self::Contrast => Some(tauri::Theme::Light),
            Self::Dark => Some(tauri::Theme::Dark),
        }
    }
}

/// The colour of what is chosen and of links.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Accent {
    #[default]
    Blue,
    Teal,
    Violet,
    Graphite,
}

/// The settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The language; none until the user has chosen one.
    pub language: Option<Language>,
    /// The colours.
    pub theme: Theme,
    /// The accent among them. A file from before there was a choice has none.
    pub accent: Accent,
}

/// The settings file, where the system gives the app a folder.
pub fn file(app: &AppHandle) -> Option<PathBuf> {
    let folder = app.path().app_config_dir().ok()?;
    Some(folder.join("settings.json"))
}

/// Reads the settings. A missing or damaged file gives the settings of a first start: they are quickly chosen again.
pub fn read(file: Option<&Path>) -> Settings {
    let text = file.and_then(|file| files::read(file).ok());
    text.and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Writes the settings.
pub fn write(file: &Path, settings: Settings) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let text = serde_json::to_string_pretty(&settings)?;
    files::write(file, &(text + "\n"), true)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn settings_come_back_and_damaged_ones_begin_anew() {
        let folder = std::env::temp_dir().join(format!("coypu-designer-settings-{}", std::process::id()));
        let file = folder.join("deeper").join("settings.json");
        assert_eq!(read(None), Settings::default());
        assert_eq!(read(Some(&file)), Settings::default());
        for language in Language::ALL {
            for (theme, accent) in [
                (Theme::System, Accent::Blue),
                (Theme::Light, Accent::Teal),
                (Theme::Paper, Accent::Violet),
                (Theme::Dark, Accent::Graphite),
                (Theme::Contrast, Accent::Blue),
            ] {
                let settings = Settings {
                    language: Some(language),
                    theme,
                    accent,
                };
                write(&file, settings).unwrap();
                assert_eq!(read(Some(&file)), settings);
            }
        }
        // What the app wrote before there was a choice of the accent is read as it was meant.
        std::fs::write(&file, r#"{"language": "cs", "theme": "dark"}"#).unwrap();
        let before = Settings {
            language: Some(Language::Czech),
            theme: Theme::Dark,
            accent: Accent::Blue,
        };
        assert_eq!(read(Some(&file)), before);
        for damaged in ["", "{", "[]", r#"{"language": "xx"}"#, r#"{"theme": "xx"}"#] {
            std::fs::write(&file, damaged).unwrap();
            assert_eq!(read(Some(&file)), Settings::default());
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
}
