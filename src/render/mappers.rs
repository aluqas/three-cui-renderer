use crate::core::HighSample;
use ratatui::style::Color;

// --- トレイト定義 ---

/// `HighSample`データから表示する文字を決定するロジックのトレイト。
pub trait CharMapper {
    fn map(&self, sample: &HighSample) -> char;
}

/// `HighSample`データから表示する色を決定するロジックのトレイト。
pub trait ColorMapper {
    fn map(&self, sample: &HighSample) -> Color;
}

// --- 具体的な実装 ---

/// 輝度ランプに基づいて文字を決定するマッパー。
pub struct LuminanceRamp<'a> {
    ramp: &'a str,
}

impl<'a> LuminanceRamp<'a> {
    pub fn new(ramp: &'a str) -> Self {
        Self { ramp }
    }
}

impl CharMapper for LuminanceRamp<'_> {
    fn map(&self, sample: &HighSample) -> char {
        let ramp_index = (sample.lum * (self.ramp.chars().count() - 1) as f32).round() as usize;
        self.ramp.chars().nth(ramp_index).unwrap_or(' ')
    }
}

/// 2色間のグラデーションで色を決定するマッパー。
pub struct Gradient {
    start_color: (f64, f64, f64),
    end_color: (f64, f64, f64),
}

impl Gradient {
    pub fn new(start: Color, end: Color) -> Self {
        let (sr, sg, sb) = to_f64_rgb(start);
        let (er, eg, eb) = to_f64_rgb(end);
        Self { start_color: (sr, sg, sb), end_color: (er, eg, eb) }
    }
}

impl ColorMapper for Gradient {
    fn map(&self, sample: &HighSample) -> Color {
        let factor = sample.lum.powf(1.5) as f64;
        let r = self.start_color.0 + (self.end_color.0 - self.start_color.0) * factor;
        let g = self.start_color.1 + (self.end_color.1 - self.start_color.1) * factor;
        let b = self.start_color.2 + (self.end_color.2 - self.start_color.2) * factor;
        Color::Rgb(r as u8, g as u8, b as u8)
    }
}

fn to_f64_rgb(color: Color) -> (f64, f64, f64) {
    if let Color::Rgb(r, g, b) = color {
        (r as f64, g as f64, b as f64)
    } else {
        (0.0, 0.0, 0.0)
    }
}
