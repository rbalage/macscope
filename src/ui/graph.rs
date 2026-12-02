use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Color;
use ratatui::widgets::Widget;

use crate::theme::Theme;

/// A filled area graph rendered with braille dots (2×4 sub-cells per cell).
/// This is the btop/macmon look: smooth curves, vertical color gradients and
/// very high resolution without any external font.
pub struct BrailleGraph<'a> {
    data: &'a [u64],
    max: u64,
    low: Color,
    high: Color,
}

impl<'a> BrailleGraph<'a> {
    pub fn new(data: &'a [u64], max: u64, low: Color, high: Color) -> Self {
        Self {
            data,
            max,
            low,
            high,
        }
    }
}

impl Widget for BrailleGraph<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 || self.data.is_empty() {
            return;
        }
        let sub_w = area.width as usize * 2;
        let sub_h = area.height as usize * 4;
        let max = self.max.max(1) as f64;
        let heights = heights(self.data, sub_w, sub_h, max);

        for cx in 0..area.width as usize {
            for cy in 0..area.height as usize {
                let mut bits = 0u8;
                for dx in 0..2 {
                    let height = heights[cx * 2 + dx];
                    if height == 0 {
                        continue;
                    }
                    for dy in 0..4 {
                        let sy = cy * 4 + dy;
                        if sy >= sub_h - height {
                            bits |= dot_bit(dx, dy);
                        }
                    }
                }
                if bits == 0 {
                    continue;
                }
                let ch = char::from_u32(0x2800 + bits as u32).unwrap_or(' ');
                // Vertical gradient: the top of the area is the brightest.
                let t = 1.0 - (cy as f32 + 0.5) / area.height as f32;
                let color = Theme::mix(self.low, self.high, 0.15 + t * 0.85);
                let mut tmp = [0u8; 4];
                let symbol = ch.encode_utf8(&mut tmp);
                if let Some(cell) =
                    buf.cell_mut(Position::new(area.x + cx as u16, area.y + cy as u16))
                {
                    cell.set_symbol(symbol);
                    let style = cell.style().fg(color);
                    cell.set_style(style);
                }
            }
        }
    }
}

/// Mirrored dual-area graph: RX above the baseline, TX below. Used for the
/// network panel so both directions are visible at once without overlapping.
pub struct DualBrailleGraph<'a> {
    rx: &'a [u64],
    tx: &'a [u64],
    max: u64,
    rx_color: Color,
    tx_color: Color,
}

impl<'a> DualBrailleGraph<'a> {
    pub fn new(rx: &'a [u64], tx: &'a [u64], max: u64, rx_color: Color, tx_color: Color) -> Self {
        Self {
            rx,
            tx,
            max,
            rx_color,
            tx_color,
        }
    }
}

impl Widget for DualBrailleGraph<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let sub_w = area.width as usize * 2;
        let sub_h = area.height as usize * 4;
        let mid = (sub_h / 2).max(1);
        let upper = mid;
        let lower = sub_h - mid;
        let max = self.max.max(1) as f64;
        let rx_heights = heights(self.rx, sub_w, upper, max);
        let tx_heights = heights(self.tx, sub_w, lower, max);

        for cx in 0..area.width as usize {
            for cy in 0..area.height as usize {
                let mut bits = 0u8;
                let mut upper_pixels = 0usize;
                let mut lower_pixels = 0usize;
                for dx in 0..2 {
                    let sx = cx * 2 + dx;
                    let hrx = rx_heights[sx];
                    let htx = tx_heights[sx];
                    for dy in 0..4 {
                        let sy = cy * 4 + dy;
                        if sy < mid {
                            if hrx > 0 && sy >= mid - hrx {
                                bits |= dot_bit(dx, dy);
                                upper_pixels += 1;
                            }
                        } else if htx > 0 && sy < mid + htx {
                            bits |= dot_bit(dx, dy);
                            lower_pixels += 1;
                        }
                    }
                }
                if bits == 0 {
                    continue;
                }
                let ch = char::from_u32(0x2800 + bits as u32).unwrap_or(' ');
                let color = if upper_pixels >= lower_pixels {
                    let t = upper_pixels as f32 / 8.0;
                    Theme::mix(self.rx_color, Theme::lighten(self.rx_color, 0.45), t)
                } else {
                    let t = lower_pixels as f32 / 8.0;
                    Theme::mix(self.tx_color, Theme::lighten(self.tx_color, 0.45), t)
                };
                let mut tmp = [0u8; 4];
                let symbol = ch.encode_utf8(&mut tmp);
                if let Some(cell) =
                    buf.cell_mut(Position::new(area.x + cx as u16, area.y + cy as u16))
                {
                    cell.set_symbol(symbol);
                    let style = cell.style().fg(color);
                    cell.set_style(style);
                }
            }
        }
    }
}

/// One sample per terminal cell, right-aligned. The left sub-column is the
/// sample and the right sub-column interpolates toward the next sample, which
/// gives smooth braille slopes while the graph scrolls exactly one cell per
/// new sample. No stretching: old points really move left.
fn heights(data: &[u64], width: usize, height: usize, max: f64) -> Vec<usize> {
    let mut heights = vec![0usize; width];
    if data.is_empty() || height == 0 || width == 0 {
        return heights;
    }
    let cells = width / 2;
    let take = data.len().min(cells);
    let start_cell = cells - take;
    let scale = |value: u64| -> usize {
        ((value as f64 / max.max(1.0)).clamp(0.0, 1.0) * height as f64).round() as usize
    };

    for cell in 0..cells {
        let (value, next) = if cell < start_cell || take == 0 {
            (0, 0)
        } else {
            let index = data.len() - take + (cell - start_cell);
            let value = data[index];
            (value, data.get(index + 1).copied().unwrap_or(value))
        };
        let left = scale(value);
        let right = scale((value + next) / 2);
        heights[cell * 2] = left;
        heights[cell * 2 + 1] = right;
    }
    heights
}

fn dot_bit(dx: usize, dy: usize) -> u8 {
    // Braille dot numbering: left column 1-4, right column 5-8.
    const BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x08], [0x10, 0x20, 0x40, 0x80]];
    BITS[dx][dy]
}

/// A compact one-line bar sparkline using block glyphs. Cleaner than braille
/// at one row high, which is why the KPI cards use this.
pub struct MiniBars<'a> {
    data: &'a [u64],
    max: u64,
    low: Color,
    high: Color,
}

impl<'a> MiniBars<'a> {
    pub fn new(data: &'a [u64], max: u64, low: Color, high: Color) -> Self {
        Self {
            data,
            max,
            low,
            high,
        }
    }
}

impl Widget for MiniBars<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 || self.data.is_empty() {
            return;
        }
        const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let max = self.max.max(1) as f64;
        let width = area.width as usize;
        let take = self.data.len().min(width);
        let start = width - take;
        for x in 0..width {
            if let Some(cell) = buf.cell_mut(Position::new(area.x + x as u16, area.y)) {
                if x < start || take == 0 {
                    cell.set_symbol(" ");
                    continue;
                }
                let value = self.data[self.data.len() - take + (x - start)] as f64;
                let ratio = (value / max).clamp(0.0, 1.0);
                let level = ((ratio * 8.0).ceil() as usize).clamp(1, 8);
                let color = Theme::mix(self.low, self.high, ratio as f32);
                cell.set_symbol(&BARS[level - 1].to_string());
                let style = cell.style().fg(if ratio == 0.0 { self.low } else { color });
                cell.set_style(style);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[test]
    fn heights_are_right_aligned_and_interpolated() {
        let interpolated = heights(&[0, 50, 100], 6, 4, 100.0);
        assert_eq!(interpolated, vec![0, 1, 2, 3, 4, 4]);

        // Two samples occupy only the two rightmost cells; the left is blank.
        let right_aligned = heights(&[100, 100], 10, 4, 100.0);
        assert_eq!(&right_aligned[..6], &[0, 0, 0, 0, 0, 0]);
        assert!(right_aligned[6..].iter().all(|value| *value == 4));
    }

    #[test]
    fn new_samples_shift_old_data_left() {
        let before = heights(&[10, 20, 30, 40], 8, 4, 100.0);
        let after = heights(&[20, 30, 40, 50], 8, 4, 100.0);
        assert_eq!(&after[..4], &before[2..6]);
    }

    #[test]
    fn renders_braille_area() {
        let mut terminal = Terminal::new(TestBackend::new(24, 4)).unwrap();
        terminal
            .draw(|frame| {
                frame.render_widget(
                    BrailleGraph::new(
                        &[0, 10, 50, 100, 40, 20],
                        100,
                        Color::Rgb(0, 100, 255),
                        Color::Rgb(0, 255, 255),
                    ),
                    frame.area(),
                );
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let rendered: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(
            rendered
                .chars()
                .any(|ch| ('\u{2800}'..='\u{28ff}').contains(&ch))
        );
    }
}
