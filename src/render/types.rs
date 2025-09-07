use crate::core::{HighSample, Voxel};
use ratatui::{buffer::Buffer, layout::Rect};

/// パイプライン全体で引き回される、描画に関するすべての情報を持つコンテキスト。
pub struct RenderContext<'a> {
    pub area: Rect,
    pub time: f64,
    pub scene_sampler: &'a dyn Fn(f32, f32, f64) -> Option<Voxel>,
    pub working_buffer: Vec<Vec<HighSample>>,
    pub output_buffer: &'a mut Buffer,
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
        output_buffer: &mut Buffer,
        area: Rect,
        time: f64,
        scene_sampler: &'a dyn Fn(f32, f32, f64) -> Option<Voxel>,
    ) {
        let working_buffer =
            vec![vec![HighSample::default(); area.width as usize]; area.height as usize];

        let mut context = RenderContext {
            area,
            time,
            scene_sampler,
            working_buffer,
            output_buffer,
        };

        for layer in &self.layers {
            layer.process(&mut context);
        }
    }
}