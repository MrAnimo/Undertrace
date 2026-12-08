use super::motion::MotionConfig;
use super::palette::{Palette, ThemePalette};
use super::style::StyleConfig;

#[derive(Debug, Clone, Copy)]
pub struct ThemeConfig {
    pub palette: Palette,
    pub colors: ThemePalette,
    pub style: StyleConfig,
    pub motion: MotionConfig,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        let palette = Palette::Default;

        Self {
            palette,
            colors: ThemePalette::from_palette(palette),
            style: StyleConfig::default(),
            motion: MotionConfig::default(),
        }
    }
}

impl ThemeConfig {
    pub fn set_palette(&mut self, palette: Palette) {
        self.palette = palette;
        self.colors = ThemePalette::from_palette(palette);
    }
}
