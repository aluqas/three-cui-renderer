use crate::core::voxel::Voxel;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// 2D/3Dシェーディング結果を格納する、より高精度な中間表現。
/// 量子化（文字への変換）の前に、この構造体の配列として情報を保持する。
/// GPUバッファとの直接転送(Pod)に対応するため、Optionなどの不定サイズ型を廃止。
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct HighSample {
    /// 輝度 (0.0 - 1.0)。トーンマップ後の値。
    pub lum: f32,
    /// パディング (GPUのアライメント要件のため)。
    pub _pad1: f32,
    /// パディング (GPUのアライメント要件のため)。
    pub _pad2: f32,
    /// パディング (GPUのアライメント要件のため)。
    pub _pad3: f32,

    /// 線形RGB色空間での色 (各要素 0.0 - 1.0)。
    pub rgb: Vec3,
    /// パディング (Vec3は12バイト、アライメントのため4バイト追加)。
    pub _pad4: f32,

    /// 法線ベクトル。3Dやライティングで使用。0ベクトルなら「なし」扱い。
    pub normal: Vec3,
    /// パディング。
    pub _pad5: f32,

    /// 深度 (0.0 - 1.0)。
    pub depth: f32,
    /// 汎用的な特徴量。ポストエフェクトや特殊な量子化に使用（例：粗さ、温度）。
    pub feature: f32,
    /// パディング。
    pub _pad6: f32,
    /// パディング。
    pub _pad7: f32,
}

impl Default for HighSample {
    fn default() -> Self {
        Self {
            lum: 0.0,
            _pad1: 0.0,
            _pad2: 0.0,
            _pad3: 0.0,
            rgb: Vec3::ZERO,
            _pad4: 0.0,
            normal: Vec3::ZERO,
            _pad5: 0.0,
            depth: 1.0, // Far plane
            feature: 0.0,
            _pad6: 0.0,
            _pad7: 0.0,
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
            normal: Vec3::ZERO,
            depth: 1.0, // Voxelには深度情報がないためデフォルト値
            feature: 0.0,
            ..Default::default()
        }
    }
}
