use crate::core::{HighSample, Voxel};
use crate::render::target::RenderTarget;
use ratatui::layout::Rect;

/// パイプライン全体で引き回される、描画に関するすべての情報を持つコンテキスト。
pub struct RenderContext<'a> {
    pub area: Rect,
    pub time: f64,
    pub scene_sampler: &'a dyn Fn(f32, f32, f64) -> Option<Voxel>,
    /// フラットな作業バッファ。インデックスは `y * width + x` で計算される。
    pub working_buffer: Vec<HighSample>,
    /// バッファの幅
    pub buffer_width: usize,
    /// バッファの高さ
    pub buffer_height: usize,
    pub output_target: &'a mut dyn RenderTarget,
}

/// すべてのレンダリングレイヤーが実装すべきトレイト。
pub trait RenderLayer {
    fn process(&self, ctx: &mut RenderContext);
}

/// RenderLayerのリストを保持し、順番に実行するパイプライン。
pub struct RenderPipeline<'a> {
    layers: Vec<Box<dyn RenderLayer + 'a>>,
}

impl<'a> RenderPipeline<'a> {
    pub fn new() -> Self {
        Self { layers: vec![] }
    }

    pub fn add_layer(&mut self, layer: Box<dyn RenderLayer + 'a>) {
        self.layers.push(layer);
    }

    pub fn execute(
        &self,
        output_target: &mut dyn RenderTarget,
        area: Rect,
        time: f64,
        scene_sampler: &'a dyn Fn(f32, f32, f64) -> Option<Voxel>,
    ) {
        let width = area.width as usize;
        let height = area.height as usize;
        let working_buffer = vec![HighSample::default(); width * height];

        let mut context = RenderContext {
            area,
            time,
            scene_sampler,
            working_buffer,
            buffer_width: width,
            buffer_height: height,
            output_target,
        };

        for layer in &self.layers {
            layer.process(&mut context);
        }
    }
}
