use crate::core::voxel::Voxel;
use glam::Vec3;

/// 2D/3Dシェーディング結果を格納する、より高精度な中間表現。
/// 量子化（文字への変換）の前に、この構造体の配列として情報を保持する。
#[derive(Debug, Clone, Copy)]
pub struct HighSample {
    /// 輝度 (0.0 - 1.0)。トーンマップ後の値。
    pub lum: f32,
    /// 線形RGB色空間での色 (各要素 0.0 - 1.0)。
    pub rgb: Vec3,
    /// 法線ベクトル。3Dやライティングで使用。
    pub normal: Option<Vec3>,
    /// 深度 (0.0 - 1.0)。
    pub depth: f32,
    /// 汎用的な特徴量。ポストエフェクトや特殊な量子化に使用（例：粗さ、温度）。
    pub feature: f32,
}

impl Default for HighSample {
    fn default() -> Self {
        Self {
            lum: 0.0,
            rgb: Vec3::ZERO,
            normal: None,
            depth: 1.0, // Far plane
            feature: 0.0,
        }
    }
}

impl From<Voxel> for HighSample {
    fn from(voxel: Voxel) -> Self {
        Self {
            lum: voxel.luminance,
            rgb: Vec3::new(
                voxel.color.0 as f32 / 255.0,
                voxel.color.1 as f32 / 255.0,
                voxel.color.2 as f32 / 255.0,
            ),
            normal: None,
            depth: 1.0, // Voxelには深度情報がないためデフォルト値
            feature: 0.0,
        }
    }
}
