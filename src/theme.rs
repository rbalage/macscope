use ratatui::style::Color;

/// Semantic color palette. Backgrounds are layered macOS-style: window (bg),
/// elevated panel (panel_bg), alternating rows (row_alt) and controls (key_bg).
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub bg: Color,
    pub fg: Color,
    pub dim: Color,
    pub border: Color,
    pub accent: Color,
    pub ok: Color,
    pub warn: Color,
    pub crit: Color,
    pub cpu: Color,
    pub mem: Color,
    pub net_rx: Color,
    pub net_tx: Color,
    pub disk: Color,
    pub gpu: Color,
    pub ane: Color,
    pub selected_bg: Color,
    pub header_bg: Color,
}

/// How the plot area is painted. "panel" avoids contrast holes; "terminal"
/// uses Reset so the terminal's own background and transparency show through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartBackground {
    Panel,
    Terminal,
    Subtle,
    Dark,
}

impl ChartBackground {
    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "terminal" | "reset" | "transparent" => Self::Terminal,
            "subtle" | "muted" => Self::Subtle,
            "dark" | "deep" => Self::Dark,
            _ => Self::Panel,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Panel => Self::Terminal,
            Self::Terminal => Self::Subtle,
            Self::Subtle => Self::Dark,
            Self::Dark => Self::Panel,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Panel => "panel",
            Self::Terminal => "terminal",
            Self::Subtle => "subtle",
            Self::Dark => "dark",
        }
    }

    pub fn color(self, theme: &Theme) -> Color {
        match self {
            Self::Panel => theme.panel_bg(),
            Self::Terminal => Color::Reset,
            Self::Subtle => Theme::mix(theme.panel_bg(), Color::Rgb(0, 0, 0), 0.12),
            Self::Dark => theme.graph_bg(),
        }
    }
}

impl Theme {
    pub const NAMES: &'static [&'static str] = &[
        "sonoma",
        "sequoia",
        "graphite",
        "midnight",
        "tokyo-night",
        "catppuccin",
        "gruvbox",
        "nord",
        "dracula",
        "rose-pine",
        "kanagawa",
        "everforest",
        "one-dark",
        "solarized-dark",
        "amoled",
        "amoled-violet",
        "amoled-ember",
        "mono",
    ];

    pub fn by_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "sequoia" => Self {
                name: "sequoia",
                bg: Color::Rgb(11, 16, 32),
                fg: Color::Rgb(231, 237, 247),
                dim: Color::Rgb(124, 138, 165),
                border: Color::Rgb(35, 48, 74),
                accent: Color::Rgb(94, 234, 212),
                ok: Color::Rgb(74, 222, 128),
                warn: Color::Rgb(251, 191, 36),
                crit: Color::Rgb(251, 113, 133),
                cpu: Color::Rgb(94, 234, 212),
                mem: Color::Rgb(167, 139, 250),
                net_rx: Color::Rgb(56, 189, 248),
                net_tx: Color::Rgb(74, 222, 128),
                disk: Color::Rgb(251, 191, 36),
                gpu: Color::Rgb(192, 132, 252),
                ane: Color::Rgb(244, 114, 182),
                selected_bg: Color::Rgb(27, 58, 82),
                header_bg: Color::Rgb(7, 11, 20),
            },
            "graphite" => Self {
                name: "graphite",
                bg: Color::Rgb(26, 26, 28),
                fg: Color::Rgb(232, 232, 234),
                dim: Color::Rgb(138, 138, 142),
                border: Color::Rgb(54, 54, 58),
                accent: Color::Rgb(209, 209, 214),
                ok: Color::Rgb(161, 201, 160),
                warn: Color::Rgb(217, 194, 122),
                crit: Color::Rgb(217, 133, 133),
                cpu: Color::Rgb(199, 199, 204),
                mem: Color::Rgb(174, 174, 178),
                net_rx: Color::Rgb(154, 213, 232),
                net_tx: Color::Rgb(161, 201, 160),
                disk: Color::Rgb(217, 194, 122),
                gpu: Color::Rgb(184, 184, 190),
                ane: Color::Rgb(214, 163, 200),
                selected_bg: Color::Rgb(44, 44, 48),
                header_bg: Color::Rgb(17, 17, 19),
            },
            "midnight" => Self {
                name: "midnight",
                bg: Color::Rgb(13, 17, 23),
                fg: Color::Rgb(230, 237, 243),
                dim: Color::Rgb(139, 148, 158),
                border: Color::Rgb(48, 54, 61),
                accent: Color::Rgb(88, 166, 255),
                ok: Color::Rgb(63, 185, 80),
                warn: Color::Rgb(210, 153, 34),
                crit: Color::Rgb(248, 81, 73),
                cpu: Color::Rgb(88, 166, 255),
                mem: Color::Rgb(188, 140, 255),
                net_rx: Color::Rgb(121, 192, 255),
                net_tx: Color::Rgb(63, 185, 80),
                disk: Color::Rgb(227, 179, 65),
                gpu: Color::Rgb(188, 140, 255),
                ane: Color::Rgb(247, 120, 186),
                selected_bg: Color::Rgb(31, 51, 80),
                header_bg: Color::Rgb(9, 12, 16),
            },
            "catppuccin" | "catppuccin-mocha" => Self {
                name: "catppuccin",
                bg: Color::Rgb(30, 30, 46),
                fg: Color::Rgb(205, 214, 244),
                dim: Color::Rgb(108, 112, 134),
                border: Color::Rgb(69, 71, 90),
                accent: Color::Rgb(137, 180, 250),
                ok: Color::Rgb(166, 227, 161),
                warn: Color::Rgb(249, 226, 175),
                crit: Color::Rgb(243, 139, 168),
                cpu: Color::Rgb(137, 180, 250),
                mem: Color::Rgb(203, 166, 247),
                net_rx: Color::Rgb(137, 220, 235),
                net_tx: Color::Rgb(166, 227, 161),
                disk: Color::Rgb(250, 179, 135),
                gpu: Color::Rgb(245, 194, 231),
                ane: Color::Rgb(180, 190, 254),
                selected_bg: Color::Rgb(49, 50, 68),
                header_bg: Color::Rgb(24, 24, 37),
            },
            "gruvbox" => Self {
                name: "gruvbox",
                bg: Color::Rgb(40, 40, 40),
                fg: Color::Rgb(235, 219, 178),
                dim: Color::Rgb(146, 131, 116),
                border: Color::Rgb(80, 73, 69),
                accent: Color::Rgb(131, 165, 152),
                ok: Color::Rgb(184, 187, 38),
                warn: Color::Rgb(250, 189, 47),
                crit: Color::Rgb(251, 73, 52),
                cpu: Color::Rgb(131, 165, 152),
                mem: Color::Rgb(211, 134, 155),
                net_rx: Color::Rgb(142, 192, 124),
                net_tx: Color::Rgb(215, 153, 33),
                disk: Color::Rgb(250, 189, 47),
                gpu: Color::Rgb(177, 98, 134),
                ane: Color::Rgb(104, 157, 106),
                selected_bg: Color::Rgb(60, 56, 54),
                header_bg: Color::Rgb(29, 32, 33),
            },
            "nord" => Self {
                name: "nord",
                bg: Color::Rgb(46, 52, 64),
                fg: Color::Rgb(216, 222, 233),
                dim: Color::Rgb(76, 86, 106),
                border: Color::Rgb(67, 76, 94),
                accent: Color::Rgb(136, 192, 208),
                ok: Color::Rgb(163, 190, 140),
                warn: Color::Rgb(235, 203, 139),
                crit: Color::Rgb(191, 97, 106),
                cpu: Color::Rgb(136, 192, 208),
                mem: Color::Rgb(180, 142, 173),
                net_rx: Color::Rgb(143, 188, 187),
                net_tx: Color::Rgb(163, 190, 140),
                disk: Color::Rgb(208, 135, 112),
                gpu: Color::Rgb(129, 161, 193),
                ane: Color::Rgb(94, 129, 172),
                selected_bg: Color::Rgb(59, 66, 82),
                header_bg: Color::Rgb(38, 43, 53),
            },
            "dracula" => Self {
                name: "dracula",
                bg: Color::Rgb(40, 42, 54),
                fg: Color::Rgb(248, 248, 242),
                dim: Color::Rgb(98, 114, 164),
                border: Color::Rgb(68, 71, 90),
                accent: Color::Rgb(189, 147, 249),
                ok: Color::Rgb(80, 250, 123),
                warn: Color::Rgb(241, 250, 140),
                crit: Color::Rgb(255, 85, 85),
                cpu: Color::Rgb(139, 233, 253),
                mem: Color::Rgb(255, 121, 198),
                net_rx: Color::Rgb(139, 233, 253),
                net_tx: Color::Rgb(80, 250, 123),
                disk: Color::Rgb(255, 184, 108),
                gpu: Color::Rgb(189, 147, 249),
                ane: Color::Rgb(255, 121, 198),
                selected_bg: Color::Rgb(68, 71, 90),
                header_bg: Color::Rgb(33, 34, 44),
            },
            "rose-pine" => Self {
                name: "rose-pine",
                bg: Color::Rgb(25, 23, 36),
                fg: Color::Rgb(224, 222, 244),
                dim: Color::Rgb(110, 106, 134),
                border: Color::Rgb(38, 35, 58),
                accent: Color::Rgb(196, 167, 231),
                ok: Color::Rgb(156, 207, 216),
                warn: Color::Rgb(246, 193, 119),
                crit: Color::Rgb(235, 111, 146),
                cpu: Color::Rgb(156, 207, 216),
                mem: Color::Rgb(235, 188, 186),
                net_rx: Color::Rgb(156, 207, 216),
                net_tx: Color::Rgb(49, 116, 143),
                disk: Color::Rgb(246, 193, 119),
                gpu: Color::Rgb(196, 167, 231),
                ane: Color::Rgb(235, 111, 146),
                selected_bg: Color::Rgb(38, 35, 58),
                header_bg: Color::Rgb(31, 29, 46),
            },
            "kanagawa" => Self {
                name: "kanagawa",
                bg: Color::Rgb(31, 31, 40),
                fg: Color::Rgb(220, 215, 186),
                dim: Color::Rgb(114, 113, 105),
                border: Color::Rgb(42, 42, 55),
                accent: Color::Rgb(126, 156, 216),
                ok: Color::Rgb(152, 187, 108),
                warn: Color::Rgb(230, 195, 132),
                crit: Color::Rgb(228, 104, 118),
                cpu: Color::Rgb(126, 156, 216),
                mem: Color::Rgb(149, 127, 184),
                net_rx: Color::Rgb(127, 180, 202),
                net_tx: Color::Rgb(152, 187, 108),
                disk: Color::Rgb(255, 160, 102),
                gpu: Color::Rgb(149, 127, 184),
                ane: Color::Rgb(210, 126, 153),
                selected_bg: Color::Rgb(45, 79, 103),
                header_bg: Color::Rgb(22, 22, 29),
            },
            "everforest" => Self {
                name: "everforest",
                bg: Color::Rgb(45, 53, 59),
                fg: Color::Rgb(211, 198, 170),
                dim: Color::Rgb(133, 146, 137),
                border: Color::Rgb(61, 72, 77),
                accent: Color::Rgb(167, 192, 128),
                ok: Color::Rgb(167, 192, 128),
                warn: Color::Rgb(219, 188, 127),
                crit: Color::Rgb(230, 126, 128),
                cpu: Color::Rgb(127, 187, 179),
                mem: Color::Rgb(214, 153, 182),
                net_rx: Color::Rgb(131, 192, 146),
                net_tx: Color::Rgb(167, 192, 128),
                disk: Color::Rgb(230, 152, 117),
                gpu: Color::Rgb(214, 153, 182),
                ane: Color::Rgb(230, 126, 128),
                selected_bg: Color::Rgb(71, 82, 88),
                header_bg: Color::Rgb(35, 42, 46),
            },
            "one-dark" => Self {
                name: "one-dark",
                bg: Color::Rgb(40, 44, 52),
                fg: Color::Rgb(171, 178, 191),
                dim: Color::Rgb(92, 99, 112),
                border: Color::Rgb(62, 68, 81),
                accent: Color::Rgb(97, 175, 239),
                ok: Color::Rgb(152, 195, 121),
                warn: Color::Rgb(229, 192, 123),
                crit: Color::Rgb(224, 108, 117),
                cpu: Color::Rgb(97, 175, 239),
                mem: Color::Rgb(198, 120, 221),
                net_rx: Color::Rgb(86, 182, 194),
                net_tx: Color::Rgb(152, 195, 121),
                disk: Color::Rgb(209, 154, 102),
                gpu: Color::Rgb(198, 120, 221),
                ane: Color::Rgb(224, 108, 117),
                selected_bg: Color::Rgb(62, 68, 81),
                header_bg: Color::Rgb(33, 37, 43),
            },
            "solarized-dark" => Self {
                name: "solarized-dark",
                bg: Color::Rgb(0, 43, 54),
                fg: Color::Rgb(238, 232, 213),
                dim: Color::Rgb(147, 161, 161),
                border: Color::Rgb(7, 54, 66),
                accent: Color::Rgb(38, 139, 210),
                ok: Color::Rgb(133, 153, 0),
                warn: Color::Rgb(181, 137, 0),
                crit: Color::Rgb(220, 50, 47),
                cpu: Color::Rgb(38, 139, 210),
                mem: Color::Rgb(211, 54, 130),
                net_rx: Color::Rgb(42, 161, 152),
                net_tx: Color::Rgb(133, 153, 0),
                disk: Color::Rgb(203, 75, 22),
                gpu: Color::Rgb(108, 113, 196),
                ane: Color::Rgb(211, 54, 130),
                selected_bg: Color::Rgb(7, 54, 66),
                header_bg: Color::Rgb(0, 33, 43),
            },
            "amoled" => Self {
                name: "amoled",
                bg: Color::Rgb(0, 0, 0),
                fg: Color::Rgb(245, 245, 247),
                dim: Color::Rgb(142, 142, 147),
                border: Color::Rgb(28, 28, 30),
                accent: Color::Rgb(10, 132, 255),
                ok: Color::Rgb(48, 209, 88),
                warn: Color::Rgb(255, 214, 10),
                crit: Color::Rgb(255, 69, 58),
                cpu: Color::Rgb(10, 132, 255),
                mem: Color::Rgb(191, 90, 242),
                net_rx: Color::Rgb(100, 210, 255),
                net_tx: Color::Rgb(48, 209, 88),
                disk: Color::Rgb(255, 159, 10),
                gpu: Color::Rgb(191, 90, 242),
                ane: Color::Rgb(255, 55, 95),
                selected_bg: Color::Rgb(10, 37, 64),
                header_bg: Color::Rgb(0, 0, 0),
            },
            "amoled-violet" => Self {
                name: "amoled-violet",
                bg: Color::Rgb(0, 0, 0),
                fg: Color::Rgb(243, 232, 255),
                dim: Color::Rgb(139, 122, 158),
                border: Color::Rgb(33, 26, 43),
                accent: Color::Rgb(199, 125, 255),
                ok: Color::Rgb(126, 231, 135),
                warn: Color::Rgb(255, 214, 10),
                crit: Color::Rgb(255, 92, 138),
                cpu: Color::Rgb(179, 136, 255),
                mem: Color::Rgb(255, 121, 198),
                net_rx: Color::Rgb(125, 211, 252),
                net_tx: Color::Rgb(126, 231, 135),
                disk: Color::Rgb(240, 180, 41),
                gpu: Color::Rgb(199, 125, 255),
                ane: Color::Rgb(255, 121, 198),
                selected_bg: Color::Rgb(42, 26, 58),
                header_bg: Color::Rgb(0, 0, 0),
            },
            "amoled-ember" => Self {
                name: "amoled-ember",
                bg: Color::Rgb(0, 0, 0),
                fg: Color::Rgb(245, 237, 230),
                dim: Color::Rgb(154, 139, 128),
                border: Color::Rgb(42, 33, 28),
                accent: Color::Rgb(255, 159, 10),
                ok: Color::Rgb(48, 209, 88),
                warn: Color::Rgb(255, 214, 10),
                crit: Color::Rgb(255, 69, 58),
                cpu: Color::Rgb(255, 159, 10),
                mem: Color::Rgb(255, 107, 107),
                net_rx: Color::Rgb(100, 210, 255),
                net_tx: Color::Rgb(48, 209, 88),
                disk: Color::Rgb(255, 179, 64),
                gpu: Color::Rgb(255, 107, 107),
                ane: Color::Rgb(255, 55, 95),
                selected_bg: Color::Rgb(51, 26, 0),
                header_bg: Color::Rgb(0, 0, 0),
            },
            "mono" => Self {
                name: "mono",
                bg: Color::Reset,
                fg: Color::Reset,
                dim: Color::DarkGray,
                border: Color::DarkGray,
                accent: Color::White,
                ok: Color::Green,
                warn: Color::Yellow,
                crit: Color::Red,
                cpu: Color::White,
                mem: Color::Gray,
                net_rx: Color::Cyan,
                net_tx: Color::Green,
                disk: Color::Yellow,
                gpu: Color::Magenta,
                ane: Color::Blue,
                selected_bg: Color::DarkGray,
                header_bg: Color::Reset,
            },
            "tokyo-night" => Self {
                name: "tokyo-night",
                bg: Color::Rgb(26, 27, 38),
                fg: Color::Rgb(192, 202, 245),
                dim: Color::Rgb(86, 95, 137),
                border: Color::Rgb(59, 66, 97),
                accent: Color::Rgb(122, 162, 247),
                ok: Color::Rgb(158, 206, 106),
                warn: Color::Rgb(224, 175, 104),
                crit: Color::Rgb(247, 118, 142),
                cpu: Color::Rgb(122, 162, 247),
                mem: Color::Rgb(187, 154, 247),
                net_rx: Color::Rgb(125, 207, 255),
                net_tx: Color::Rgb(158, 206, 106),
                disk: Color::Rgb(224, 175, 104),
                gpu: Color::Rgb(187, 154, 247),
                ane: Color::Rgb(255, 158, 100),
                selected_bg: Color::Rgb(41, 46, 66),
                header_bg: Color::Rgb(22, 22, 30),
            },
            // Default: macOS Sonoma dark, SF system colors.
            _ => Self {
                name: "sonoma",
                bg: Color::Rgb(28, 28, 30),
                fg: Color::Rgb(245, 245, 247),
                dim: Color::Rgb(142, 142, 147),
                border: Color::Rgb(58, 58, 60),
                accent: Color::Rgb(10, 132, 255),
                ok: Color::Rgb(48, 209, 88),
                warn: Color::Rgb(255, 214, 10),
                crit: Color::Rgb(255, 69, 58),
                cpu: Color::Rgb(10, 132, 255),
                mem: Color::Rgb(191, 90, 242),
                net_rx: Color::Rgb(100, 210, 255),
                net_tx: Color::Rgb(48, 209, 88),
                disk: Color::Rgb(255, 159, 10),
                gpu: Color::Rgb(191, 90, 242),
                ane: Color::Rgb(255, 55, 95),
                selected_bg: Color::Rgb(22, 50, 79),
                header_bg: Color::Rgb(20, 20, 22),
            },
        }
    }

    /// Blend two colors. Non-RGB colors fall back to the nearest endpoint.
    pub fn mix(a: Color, b: Color, t: f32) -> Color {
        match (a, b) {
            (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) => {
                let t = t.clamp(0.0, 1.0);
                Color::Rgb(
                    (r1 as f32 + (r2 as f32 - r1 as f32) * t).round() as u8,
                    (g1 as f32 + (g2 as f32 - g1 as f32) * t).round() as u8,
                    (b1 as f32 + (b2 as f32 - b1 as f32) * t).round() as u8,
                )
            }
            _ => {
                if t < 0.5 {
                    a
                } else {
                    b
                }
            }
        }
    }

    pub fn lighten(color: Color, amount: f32) -> Color {
        Self::mix(color, Color::Rgb(255, 255, 255), amount)
    }

    /// Simulate opacity on a solid background: `alpha` is how much of the
    /// color remains (0.0 = background, 1.0 = the original color).
    pub fn fade(color: Color, bg: Color, alpha: f32) -> Color {
        Self::mix(color, bg, 1.0 - alpha.clamp(0.0, 1.0))
    }

    /// Soft elevated surface for cards and panels.
    pub fn panel_bg(&self) -> Color {
        if self.bg == Color::Reset {
            Color::Reset
        } else {
            Self::lighten(self.bg, 0.045)
        }
    }

    /// Zebra row background.
    pub fn row_alt(&self) -> Color {
        if self.bg == Color::Reset {
            Color::Reset
        } else {
            Self::lighten(self.bg, 0.022)
        }
    }

    /// Darker surface for charts, so grids and axes read as a real plot.
    pub fn graph_bg(&self) -> Color {
        if self.bg == Color::Reset {
            Color::Reset
        } else {
            Self::mix(self.bg, Color::Rgb(0, 0, 0), 0.45)
        }
    }

    /// Background for keycaps and controls.
    pub fn key_bg(&self) -> Color {
        if self.bg == Color::Reset {
            Color::DarkGray
        } else {
            Self::lighten(self.bg, 0.13)
        }
    }

    /// A very subtle tinted background for pills.
    pub fn tint(&self, color: Color) -> Color {
        if self.bg == Color::Reset {
            Color::Reset
        } else {
            Self::mix(color, self.bg, 0.82)
        }
    }

    pub fn wordmark_colors(&self) -> [Color; 3] {
        [self.net_rx, self.accent, self.mem]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixes_rgb() {
        let color = Theme::mix(Color::Rgb(0, 0, 0), Color::Rgb(100, 200, 255), 0.5);
        assert_eq!(color, Color::Rgb(50, 100, 128));
    }

    #[test]
    fn chart_backgrounds_cycle() {
        let panel = ChartBackground::from_name("panel");
        assert_eq!(panel.label(), "panel");
        assert_eq!(panel.next().label(), "terminal");
        assert_eq!(panel.next().next().label(), "subtle");
        assert_eq!(panel.next().next().next().label(), "dark");
        assert_eq!(
            ChartBackground::from_name("reset"),
            ChartBackground::Terminal
        );
    }

    #[test]
    fn amoled_themes_are_true_black() {
        for name in ["amoled", "amoled-violet", "amoled-ember"] {
            assert_eq!(Theme::by_name(name).bg, Color::Rgb(0, 0, 0));
        }
    }

    #[test]
    fn themes_have_distinct_accents() {
        let sonoma = Theme::by_name("sonoma");
        let sequoia = Theme::by_name("sequoia");
        assert_ne!(sonoma.accent, sequoia.accent);
        assert_eq!(Theme::by_name("unknown").name, "sonoma");
    }
}
