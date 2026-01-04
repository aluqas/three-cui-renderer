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
        // working_bufferはフラットなベクタ
        ctx.working_buffer = vec![Default::default(); area_width * new_height];
        ctx.buffer_width = area_width;
        ctx.buffer_height = new_height;

        for y in 0..new_height {
            for x in 0..area_width {
                let u = (x as f32 + 0.5) / area_width as f32 * 2.0 - 1.0;
                let v = -(((y as f32 + 0.5) / new_height as f32) * 2.0 - 1.0);

                let index = y * area_width + x;
                if let Some(voxel) = (ctx.scene_sampler)(u, v, ctx.time) {
                    ctx.working_buffer[index] = voxel.into();
                } else {
                    // サンプリングされなかった場所はデフォルト値（黒）で埋める
                    ctx.working_buffer[index] = Default::default();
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
        let buffer_width = ctx.buffer_width;
        let buffer_height = ctx.buffer_height;
        if buffer_width == 0 || buffer_height == 0 { return; }

        for y in 0..buffer_height {
            for x in 0..buffer_width {
                let index = y * buffer_width + x;
                let sample = &ctx.working_buffer[index];
                let char_to_draw = self.char_mapper.map(sample);
                
                // 透明（空白）でなければ色を付ける
                if char_to_draw != ' ' {
                    let color_to_draw = self.color_mapper.map(sample);
                    // Use RenderTarget abstraction
                    ctx.output_target.set_char(x as u16, y as u16, char_to_draw);
                    ctx.output_target.set_fg(x as u16, y as u16, color_to_draw);
                }
            }
        }
    }
}
