//! プロジェクト全体で共有される基本的なデータ構造を定義するモジュール。

/// 画面上の1セル（ボクセル）が持つべき情報。
/// レンダリングパイプラインを通じて、この構造体の情報が最終的な文字や色に変換される。
#[derive(Debug, Clone, Copy)]
pub struct Voxel {
    /// 輝度 (0.0 - 1.0)。文字の種類を選択する際の主要な指標となる。
    pub luminance: f32,
    /// セルの色情報。
    pub color: (u8, u8, u8),
}

impl Default for Voxel {
    fn default() -> Self {
        Self {
            luminance: 0.0,
            color: (0, 0, 0),
        }
    }
}

/// Voxelのグリッド。`scene`モジュールによって生成され、`render`モジュールによって消費される。
/// フラットなベクタとして保持する。
pub type Surface = Vec<Voxel>;
