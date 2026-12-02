use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Color;
use ratatui::widgets::Widget;

use crate::theme::Theme;

/// Heights of a bar in eighths of a cell: `▁` (1/8) up to `█` (8/8).
const BAR_CHARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
const BAR_LEVELS: u64 = 8;

/// A solid block bar graph in the style of macmon: one bar per sample,
/// right-aligned, growing from the bottom. The newest sample is on the right.
pub struct BarGraph<'a> {
    data: &'a [u64],
    max: u64,
    low: Color,
    high: Color,
    bg: Color,
}

impl<'a> BarGraph<'a> {
    pub fn new(data: &'a [u64], max: u64, low: Color, high: Color, bg: Color) -> Self {
        Self {
            data,
            max,
            low,
            high,
            bg,
        }
    }
}

impl Widget for BarGraph<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        if area.is_empty() || self.data.is_empty() {
            return;
        }
        let max = self.max.max(1);
        let levels = u64::from(area.height) * BAR_LEVELS;
        let width = area.width as usize;
        let take = self.data.len().min(width);
        let start = width - take;

        for x in 0..width {
            if x < start {
                continue;
            }
            let value = self.data[self.data.len() - take + (x - start)];
            let level = bar_level(value, max, levels);
            if level == 0 {
                continue;
            }
            let ratio = value as f32 / max as f32;
            let base = Theme::mix(self.low, self.high, 0.10 + ratio * 0.30);
            let color = Theme::fade(base, self.bg, 0.64);
            draw_up(
                buf,
                area.x + x as u16,
                area.y,
                area.height,
                level,
                color,
                self.bg,
            );
        }
    }
}

/// Mirrored block bar graph: the first series above the middle baseline, the
/// second below. Used for network RX/TX and disk read/write.
pub struct DualBarGraph<'a> {
    upper: &'a [u64],
    lower: &'a [u64],
    max: u64,
    upper_color: Color,
    lower_color: Color,
    bg: Color,
}

impl<'a> DualBarGraph<'a> {
    pub fn new(
        upper: &'a [u64],
        lower: &'a [u64],
        max: u64,
        upper_color: Color,
        lower_color: Color,
        bg: Color,
    ) -> Self {
        Self {
            upper,
            lower,
            max,
            upper_color,
            lower_color,
            bg,
        }
    }
}

impl Widget for DualBarGraph<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        if area.is_empty() || area.height < 2 {
            return;
        }
        let max = self.max.max(1);
        let upper_h = area.height / 2;
        let lower_h = area.height - upper_h;
        let upper_levels = u64::from(upper_h) * BAR_LEVELS;
        let lower_levels = u64::from(lower_h) * BAR_LEVELS;
        let width = area.width as usize;

        for x in 0..width {
            let upper_value = sample(self.upper, x, width);
            let upper_level = bar_level(upper_value, max, upper_levels);
            if upper_level > 0 {
                let ratio = upper_value as f32 / max as f32;
                let base = Theme::mix(
                    self.upper_color,
                    Theme::lighten(self.upper_color, 0.35),
                    ratio * 0.5,
                );
                let color = Theme::fade(base, self.bg, 0.64);
                draw_up(
                    buf,
                    area.x + x as u16,
                    area.y,
                    upper_h,
                    upper_level,
                    color,
                    self.bg,
                );
            }

            let lower_value = sample(self.lower, x, width);
            let lower_level = bar_level(lower_value, max, lower_levels);
            if lower_level > 0 {
                let ratio = lower_value as f32 / max as f32;
                let base = Theme::mix(
                    self.lower_color,
                    Theme::lighten(self.lower_color, 0.35),
                    ratio * 0.5,
                );
                let color = Theme::fade(base, self.bg, 0.64);
                draw_down(
                    buf,
                    area.x + x as u16,
                    area.y + upper_h,
                    lower_h,
                    lower_level,
                    color,
                    self.bg,
                );
            }
        }
    }
}

fn sample(data: &[u64], x: usize, width: usize) -> u64 {
    let take = data.len().min(width);
    let start = width - take;
    if x < start || take == 0 {
        return 0;
    }
    data[data.len() - take + (x - start)]
}

/// Height of `value` in eighths of a cell out of `levels`, rounded up. A
/// non-zero value always gets at least one eighth.
fn bar_level(value: u64, max: u64, levels: u64) -> u64 {
    if value == 0 || levels == 0 {
        return 0;
    }
    let level = (u128::from(value) * u128::from(levels)).div_ceil(u128::from(max.max(1)));
    level.min(u128::from(levels)) as u64
}

/// Draw a bar growing up from the bottom of `top..top + height`. Full cells
/// use the left seven-eighths block, leaving a 1/8-cell separator on the right
/// whose background fades out from the top of the bar to its baseline.
fn draw_up(
    buf: &mut Buffer,
    x: u16,
    top: u16,
    height: u16,
    mut level: u64,
    color: Color,
    bg: Color,
) {
    let filled_rows = level.div_ceil(BAR_LEVELS) as u16;
    let bar_top = top + height.saturating_sub(filled_rows);
    let partial = !level.is_multiple_of(BAR_LEVELS);
    let first_full = bar_top + u16::from(partial);
    let baseline = (top + height).saturating_sub(1);

    for y in (top..top + height).rev() {
        if level == 0 {
            break;
        }
        let eighths = level.min(BAR_LEVELS) as usize;
        if eighths == BAR_LEVELS as usize {
            let t = if baseline <= first_full {
                0.0
            } else {
                y.saturating_sub(first_full) as f32 / (baseline - first_full) as f32
            };
            set_cell(buf, x, y, '▉', color, separator(color, t));
        } else {
            set_cell(buf, x, y, BAR_CHARS[eighths - 1], color, bg);
        }
        level -= eighths as u64;
    }
}

/// Draw a bar hanging down from the top of `top..top + height`. The lowest
/// cell uses the upper block glyphs, because the filled part touches the top.
/// The separator fades from the baseline down to the bar's bottom.
fn draw_down(buf: &mut Buffer, x: u16, top: u16, height: u16, level: u64, color: Color, bg: Color) {
    let filled_rows = level.div_ceil(BAR_LEVELS) as u16;
    let partial = !level.is_multiple_of(BAR_LEVELS);
    let last_full = top + filled_rows.saturating_sub(1 + u16::from(partial));
    let mut remaining = level;

    for y in top..top + height {
        if remaining == 0 {
            break;
        }
        let eighths = remaining.min(BAR_LEVELS) as usize;
        if eighths == BAR_LEVELS as usize {
            let t = if last_full <= top {
                0.0
            } else {
                (y - top) as f32 / (last_full - top) as f32
            };
            set_cell(buf, x, y, '▉', color, separator(color, t));
        } else {
            set_cell(buf, x, y, upper_bar_symbol(eighths), color, bg);
        }
        remaining -= eighths as u64;
    }
}

fn separator(color: Color, t: f32) -> Color {
    let dark = Theme::mix(color, Color::Rgb(255, 255, 255), 0.16);
    Theme::mix(dark, color, t.clamp(0.0, 1.0))
}

fn upper_bar_symbol(eighths: usize) -> char {
    match eighths {
        0 => ' ',
        1..=2 => '▔',
        3..=6 => '▀',
        _ => '█',
    }
}

fn set_cell(buf: &mut Buffer, x: u16, y: u16, symbol: char, fg: Color, bg: Color) {
    if let Some(cell) = buf.cell_mut(Position::new(x, y)) {
        let mut tmp = [0u8; 4];
        cell.set_symbol(symbol.encode_utf8(&mut tmp));
        let style = cell.style().fg(fg).bg(bg);
        cell.set_style(style);
    }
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

    fn rows(buffer: &Buffer) -> Vec<String> {
        (0..buffer.area.height)
            .map(|y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect()
            })
            .collect()
    }

    #[test]
    fn bars_are_right_aligned_and_grow_in_eighths() {
        let mut terminal = Terminal::new(TestBackend::new(5, 2)).unwrap();
        terminal
            .draw(|frame| {
                frame.render_widget(
                    BarGraph::new(
                        &[100, 50, 0, 25],
                        100,
                        Color::Rgb(0, 100, 255),
                        Color::Rgb(0, 255, 255),
                        Color::Rgb(28, 28, 30),
                    ),
                    frame.area(),
                );
            })
            .unwrap();
        let rendered = rows(terminal.backend().buffer());
        assert_eq!(rendered, [" ▉   ", " ▉▉ ▄"]);
    }

    #[test]
    fn new_samples_shift_old_bars_left() {
        let mut before = Buffer::empty(Rect::new(0, 0, 4, 2));
        BarGraph::new(
            &[10, 20, 30, 40],
            100,
            Color::Rgb(0, 100, 255),
            Color::Rgb(0, 255, 255),
            Color::Rgb(28, 28, 30),
        )
        .render(before.area, &mut before);
        let before_rows = rows(&before);

        let mut after = Buffer::empty(Rect::new(0, 0, 4, 2));
        BarGraph::new(
            &[20, 30, 40, 50],
            100,
            Color::Rgb(0, 100, 255),
            Color::Rgb(0, 255, 255),
            Color::Rgb(28, 28, 30),
        )
        .render(after.area, &mut after);
        let after_rows = rows(&after);

        let slice = |row: &str, skip: usize| row.chars().skip(skip).take(3).collect::<String>();
        assert_eq!(slice(&after_rows[0], 0), slice(&before_rows[0], 1));
        assert_eq!(slice(&after_rows[1], 0), slice(&before_rows[1], 1));
    }

    #[test]
    fn dual_bars_mirror_around_the_middle() {
        let mut terminal = Terminal::new(TestBackend::new(4, 4)).unwrap();
        terminal
            .draw(|frame| {
                frame.render_widget(
                    DualBarGraph::new(
                        &[100, 50],
                        &[50, 100],
                        100,
                        Color::Rgb(0, 100, 255),
                        Color::Rgb(0, 255, 0),
                        Color::Rgb(28, 28, 30),
                    ),
                    frame.area(),
                );
            })
            .unwrap();
        let rendered = rows(terminal.backend().buffer());
        assert_eq!(rendered, ["  ▉ ", "  ▉▉", "  ▉▉", "   ▉"]);
    }

    #[test]
    fn chart_bars_use_softer_colors() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 1));
        BarGraph::new(
            &[100],
            100,
            Color::Rgb(0, 100, 255),
            Color::Rgb(0, 255, 255),
            Color::Rgb(28, 28, 30),
        )
        .render(buffer.area, &mut buffer);
        assert!(buffer[(0, 0)].fg != Color::Rgb(0, 255, 255));
        assert!(buffer[(0, 0)].fg != Color::Rgb(28, 28, 30));
    }
}
