use eframe::egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Palette {
    #[default]
    Default,
    Dream,
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    // Structural colors
    pub background: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub foreground: Color32,
    pub muted: Color32,
    pub border: Color32,

    // Accent colors
    pub accent: Color32,
    pub accent_secondary: Color32,
    pub accent_tertiary: Color32,
}

impl ThemePalette {
    pub fn from_palette(palette: Palette) -> Self {
        let structural = Self {
            background: Color32::from_rgb(30, 34, 42),
            surface: Color32::from_rgb(39, 44, 54),
            surface_hover: Color32::from_rgb(48, 55, 67),
            foreground: Color32::from_rgb(226, 230, 237),
            muted: Color32::from_rgb(145, 154, 169),
            border: Color32::from_rgb(59, 67, 81),

            accent: Color32::from_rgb(111, 168, 220),
            accent_secondary: Color32::from_rgb(111, 168, 220),
            accent_tertiary: Color32::from_rgb(111, 168, 220),
        };

        match palette {
            Palette::Default => structural,

            Palette::Dream => Self {
                accent: Color32::from_rgb(231, 184, 216),
                accent_secondary: Color32::from_rgb(157, 219, 213),
                accent_tertiary: Color32::from_rgb(201, 185, 232),
                ..structural
            },
        }
    }
}
