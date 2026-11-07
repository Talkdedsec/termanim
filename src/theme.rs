use crate::{Canvas, Rgb, mix};

/// Colour themes applied after an effect draws: every colour is mapped by its
/// brightness onto the theme's gradient, so any effect can be recoloured.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Theme {
    #[default]
    Original,
    Matrix,
    Amber,
    Neon,
    Gold,
    Ice,
    Fire,
    Mono,
}

impl Theme {
    pub const ALL: [Theme; 8] = [Theme::Original, Theme::Matrix, Theme::Amber, Theme::Neon, Theme::Gold, Theme::Ice, Theme::Fire, Theme::Mono];

    pub fn name(self) -> &'static str {
        match self {
            Theme::Original => "original",
            Theme::Matrix => "matrix",
            Theme::Amber => "amber",
            Theme::Neon => "neon",
            Theme::Gold => "gold",
            Theme::Ice => "ice",
            Theme::Fire => "fire",
            Theme::Mono => "mono",
        }
    }

    pub fn parse(s: &str) -> Option<Theme> {
        Theme::ALL.into_iter().find(|t| t.name() == s)
    }

    /// The theme `step` places away in [`Theme::ALL`], wrapping.
    pub fn cycle(self, step: i32) -> Theme {
        let i = Theme::ALL.iter().position(|&t| t == self).unwrap_or(0) as i32;
        Theme::ALL[(i + step).rem_euclid(Theme::ALL.len() as i32) as usize]
    }

    fn stops(self) -> &'static [Rgb] {
        match self {
            Theme::Original => &[],
            Theme::Matrix => &[(0, 40, 10), (0, 170, 60), (120, 255, 140), (220, 255, 220)],
            Theme::Amber => &[(50, 25, 0), (200, 110, 0), (255, 176, 0), (255, 230, 170)],
            Theme::Neon => &[(40, 0, 70), (180, 0, 200), (255, 60, 200), (0, 240, 255)],
            Theme::Gold => &[(40, 40, 40), (120, 120, 120), (255, 214, 0), (255, 245, 180)],
            Theme::Ice => &[(0, 30, 70), (0, 120, 200), (120, 210, 255), (240, 250, 255)],
            Theme::Fire => &[(60, 0, 0), (200, 30, 0), (255, 150, 0), (255, 250, 200)],
            Theme::Mono => &[(40, 40, 40), (140, 140, 140), (255, 255, 255)],
        }
    }

    fn map(self, c: Rgb) -> Rgb {
        let s = self.stops();
        let max = c.0.max(c.1).max(c.2) as f64 / 255.0;
        let lum = (0.3 * c.0 as f64 + 0.59 * c.1 as f64 + 0.11 * c.2 as f64) / 255.0;
        let v = (max * 0.7 + lum * 0.3) * (s.len() - 1) as f64;
        let i = (v.floor() as usize).min(s.len() - 2);
        mix(s[i], s[i + 1], v - i as f64)
    }

    pub fn apply(self, c: &mut Canvas) {
        if self == Theme::Original {
            return;
        }
        for cell in c.cells_mut() {
            if cell.ch != ' ' {
                cell.fg = self.map(cell.fg);
            }
            cell.bg = cell.bg.map(|b| self.map(b));
        }
    }
}
