// settings.rs — application settings module

pub use crate::color::ColorSpace;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub editor_window_pos: Option<(f32, f32)>,
    pub editor_window_size: (f32, f32),
    pub default_color_space: ColorSpace,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            editor_window_pos: None,
            editor_window_size: (400.0, 600.0),
            default_color_space: ColorSpace::Rgb,
        }
    }
}

impl Settings {
    fn config_path() -> Result<std::path::PathBuf> {
        Ok(dirs::config_dir()
            .ok_or_else(|| "Could not find config directory".to_string())?
            .join("picker")
            .join("settings.toml"))
    }

    pub fn load_from(path: &std::path::Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = std::fs::read_to_string(path)?;
        match toml::from_str(&contents) {
            Ok(settings) => Ok(settings),
            Err(e) => {
                eprintln!("Failed to parse settings: {e}");
                Ok(Self::default())
            }
        }
    }

    pub fn save_to(&self, path: &std::path::Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let contents = toml::to_string_pretty(self)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        Self::load_from(&path)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        self.save_to(&path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_values() {
        let s = Settings::default();
        assert_eq!(s.editor_window_pos, None);
        assert_eq!(s.editor_window_size, (400.0, 600.0));
        assert_eq!(s.default_color_space, ColorSpace::Rgb);
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        let s = Settings::default();
        s.save_to(&path).unwrap();
        let loaded = Settings::load_from(&path).unwrap();
        assert_eq!(loaded.editor_window_size, s.editor_window_size);
        assert_eq!(loaded.default_color_space, s.default_color_space);
    }

    #[test]
    fn load_missing_file_returns_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nonexistent.toml");
        let loaded = Settings::load_from(&path).unwrap();
        assert_eq!(loaded.editor_window_size, (400.0, 600.0));
    }

    #[test]
    fn load_corrupt_file_returns_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.toml");
        std::fs::write(&path, "not valid toml {{{{").unwrap();
        let loaded = Settings::load_from(&path).unwrap();
        assert_eq!(loaded.editor_window_size, (400.0, 600.0));
    }
}
