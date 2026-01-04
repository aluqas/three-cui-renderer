use crate::core::{HighSample, Scene};
use crate::render::target::RenderTarget;

/// 基本的なサイズ構造体 (ratatuiへの依存を避けるため)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderArea {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl RenderArea {
    pub fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Self { x, y, width, height }
    }
}

/// パイプライン全体で引き回される、描画に関するすべての情報を持つコンテキスト。
pub struct RenderContext<'a> {
    pub area: RenderArea,
    pub time: f64,
    pub scene: &'a dyn Scene,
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
        area: RenderArea,
        time: f64,
        scene: &'a dyn Scene,
    ) {
        let width = area.width as usize;
        let height = area.height as usize;
        let working_buffer = vec![HighSample::default(); width * height];

        let mut context = RenderContext {
            area,
            time,
            scene,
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
