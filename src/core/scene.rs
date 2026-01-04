use crate::core::Voxel;

/// シーンのロジックをカプセル化するトレイト。
/// 将来的にはGPUリソースのバインドなどもここで管理する。
pub trait Scene {
    /// 指定されたUV座標と時間におけるVoxelをサンプリングする。
    fn sample(&self, u: f32, v: f32, time: f64) -> Option<Voxel>;
}

/// 単純な関数ベースのシーンアダプター。
pub struct SimpleScene<F>
where
    F: Fn(f32, f32, f64) -> Option<Voxel>,
{
    f: F,
}

impl<F> SimpleScene<F>
where
    F: Fn(f32, f32, f64) -> Option<Voxel>,
{
    pub fn new(f: F) -> Self {
        Self { f }
    }
}

impl<F> Scene for SimpleScene<F>
where
    F: Fn(f32, f32, f64) -> Option<Voxel>,
{
    fn sample(&self, u: f32, v: f32, time: f64) -> Option<Voxel> {
        (self.f)(u, v, time)
    }
}
