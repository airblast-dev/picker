// settings.rs — application settings module

pub use crate::color::ColorSpace;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Theme {
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CopyFormat {
    Hex,
    CssRgb,
    CssHsl,
    Oklch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SamplingMode {
    SinglePixel,
    Radius,
    Rectangle,
    MultiPixel,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub editor_window_pos: Option<(f32, f32)>,
    pub editor_window_size: (f32, f32),
    pub default_color_space: ColorSpace,
    pub theme: Theme,
    pub accent_color: Option<(u8, u8, u8)>,
    pub magnifier_zoom: f32,
    pub magnifier_size: usize,
    pub sampling_mode: SamplingMode,
    pub sample_radius: u32,
    pub direct_copy_format: Option<CopyFormat>,
    pub color_history: Vec<String>,
    pub max_history: usize,
    pub restore_editor_geometry: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            editor_window_pos: None,
            editor_window_size: (400.0, 600.0),
            default_color_space: ColorSpace::Rgb,
            theme: Theme::System,
            accent_color: None,
            magnifier_zoom: 10.0,
            magnifier_size: 21,
            sampling_mode: SamplingMode::SinglePixel,
            sample_radius: 1,
            direct_copy_format: None,
            color_history: Vec::new(),
            max_history: 10,
            restore_editor_geometry: true,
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
        assert_eq!(s.theme, Theme::System);
        assert_eq!(s.accent_color, None);
        assert_eq!(s.magnifier_zoom, 10.0);
        assert_eq!(s.magnifier_size, 21);
        assert_eq!(s.sampling_mode, SamplingMode::SinglePixel);
        assert_eq!(s.sample_radius, 1);
        assert_eq!(s.direct_copy_format, None);
        assert!(s.color_history.is_empty());
        assert_eq!(s.max_history, 10);
        assert!(s.restore_editor_geometry);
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
        assert_eq!(loaded.theme, s.theme);
        assert_eq!(loaded.accent_color, s.accent_color);
        assert_eq!(loaded.magnifier_zoom, s.magnifier_zoom);
        assert_eq!(loaded.magnifier_size, s.magnifier_size);
        assert_eq!(loaded.sampling_mode, s.sampling_mode);
        assert_eq!(loaded.sample_radius, s.sample_radius);
        assert_eq!(loaded.direct_copy_format, s.direct_copy_format);
        assert_eq!(loaded.color_history, s.color_history);
        assert_eq!(loaded.max_history, s.max_history);
        assert_eq!(loaded.restore_editor_geometry, s.restore_editor_geometry);
    }

    #[test]
    fn save_and_load_non_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        let mut s = Settings::default();
        s.theme = Theme::Dark;
        s.accent_color = Some((255, 136, 0));
        s.magnifier_zoom = 15.0;
        s.magnifier_size = 31;
        s.sampling_mode = SamplingMode::Radius;
        s.sample_radius = 5;
        s.direct_copy_format = Some(CopyFormat::Hex);
        s.color_history = vec!["FF0080".to_string(), "00FF00".to_string()];
        s.max_history = 20;
        s.restore_editor_geometry = false;
        s.save_to(&path).unwrap();
        let loaded = Settings::load_from(&path).unwrap();
        assert_eq!(loaded.theme, Theme::Dark);
        assert_eq!(loaded.accent_color, Some((255, 136, 0)));
        assert_eq!(loaded.magnifier_zoom, 15.0);
        assert_eq!(loaded.magnifier_size, 31);
        assert_eq!(loaded.sampling_mode, SamplingMode::Radius);
        assert_eq!(loaded.sample_radius, 5);
        assert_eq!(loaded.direct_copy_format, Some(CopyFormat::Hex));
        assert_eq!(loaded.color_history, vec!["FF0080", "00FF00"]);
        assert_eq!(loaded.max_history, 20);
        assert!(!loaded.restore_editor_geometry);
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
