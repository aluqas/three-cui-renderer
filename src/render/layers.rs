use super::types::{RenderContext, RenderLayer};
use super::mappers::{CharMapper, ColorMapper};

// --- 具体的なレイヤーの実装 ---

/// シーンの情報をサンプリングして、中間バッファ(working_buffer)に書き込むレイヤー
pub struct SamplingLayer {
    vertical_super_sampling: u32,
}

impl SamplingLayer {
    pub fn new(vertical_super_sampling: u32) -> Self {
        Self { vertical_super_sampling: vertical_super_sampling.max(1) }
    }
}

impl RenderLayer for SamplingLayer {
    fn process(&self, ctx: &mut RenderContext) {
        let area_width = ctx.area.width as usize;
        let area_height = ctx.area.height as usize;
        let new_height = area_height * self.vertical_super_sampling as usize;

        // サンプリング層は最初に実行されることを想定し、working_bufferを適切なサイズで初期化する
        ctx.working_buffer = vec![vec![Default::default(); area_width]; new_height];

        for y in 0..new_height {
            for x in 0..area_width {
                let u = (x as f32 + 0.5) / area_width as f32 * 2.0 - 1.0;
                let v = -(((y as f32 + 0.5) / new_height as f32) * 2.0 - 1.0);

                if let Some(voxel) = (ctx.scene_sampler)(u, v, ctx.time) {
                    ctx.working_buffer[y][x] = voxel.into();
                } else {
                    // サンプリングされなかった場所はデフォルト値（黒）で埋める
                    ctx.working_buffer[y][x] = Default::default();
                }
            }
        }
    }
}

/// 中間バッファを解釈し、ハーフブロック文字(▀)を使って描画するレイヤー
pub struct HalfBlockLayer;

impl RenderLayer for HalfBlockLayer {
    fn process(&self, _ctx: &mut RenderContext) {
        // ... (実装は省略) ...
    }
}

/// 中間バッファを解釈し、文字と前景色を使って描画するレイヤー
pub struct AsciiArtLayer<C: CharMapper, L: ColorMapper> {
    char_mapper: C,
    color_mapper: L,
}

impl<C: CharMapper, L: ColorMapper> AsciiArtLayer<C, L> {
    pub fn new(char_mapper: C, color_mapper: L) -> Self {
        Self { char_mapper, color_mapper }
    }
}

impl<C: CharMapper, L: ColorMapper> RenderLayer for AsciiArtLayer<C, L> {
    fn process(&self, ctx: &mut RenderContext) {
        let buffer_height = ctx.working_buffer.len();
        if buffer_height == 0 { return; }
        let buffer_width = ctx.working_buffer[0].len();

        for y in 0..buffer_height {
            for x in 0..buffer_width {
                let sample = &ctx.working_buffer[y][x];
                let char_to_draw = self.char_mapper.map(sample);
                
                // 透明（空白）でなければ色を付ける
                if char_to_draw != ' ' {
                    let color_to_draw = self.color_mapper.map(sample);
                    let cell = ctx.output_buffer.get_mut(x as u16, y as u16);
                    cell.set_char(char_to_draw);
                    cell.set_fg(color_to_draw);
                }
            }
        }
    }
}