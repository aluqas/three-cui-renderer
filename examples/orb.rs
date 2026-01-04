use noise::{NoiseFn, Perlin};
use ratatui::{prelude::*, style::Color};
use std::io;
use three_cui_renderer::{
    app,
    core::{Voxel, SimpleScene},
    render::{
        RenderPipeline,
        RenderArea,
        layers::{AsciiArtLayer, SamplingLayer},
        mappers::{Gradient, LuminanceRamp},
        target::RatatuiTarget,
    },
};

// --- 調整可能な定数 ---
const CHAR_ASPECT_RATIO: f32 = 0.45; // 文字の縦横比。0.5を基本に調整

// --- 1. シーン定義（サンプラー関数） ---

fn sample_orb_at(u: f32, v: f32, time: f64, char_aspect_ratio: f32) -> Option<Voxel> {
    let perlin = Perlin::new(1);
    let perlin2 = Perlin::new(42);
    let perlin3 = Perlin::new(123);

    // 時間に応じた色相変化
    let hue_shift = (time * 0.3).sin() as f32;
    let color_dark = (
        5. + hue_shift * 15.,
        10. + hue_shift * 20.,
        25. + hue_shift * 30.,
    );
    let color_bright = (
        150. + hue_shift * 80.,
        200. + (time * 0.4).cos() as f32 * 40.,
        255. - hue_shift * 30.,
    );

    // 文字のアスペクト比をここで適用
    let base_uv = (u * char_aspect_ratio, v);

    // 複数レイヤーの表面揺らぎ（より複雑で有機的な動き）
    let time_f = time as f32;

    // 大きな波動（全体的な形状変化）
    let large_wave_coord = [base_uv.0 as f64 * 0.8, base_uv.1 as f64 * 0.8, time * 0.2];
    let large_wave = perlin.get(large_wave_coord) as f32 * 0.08;

    // 中程度の波動（表面のテクスチャ）
    let medium_wave_coord = [base_uv.0 as f64 * 2.5, base_uv.1 as f64 * 2.5, time * 0.6];
    let medium_wave = perlin2.get(medium_wave_coord) as f32 * 0.04;

    // 細かい波動（微細なディテール）
    let fine_wave_coord = [base_uv.0 as f64 * 5.0, base_uv.1 as f64 * 5.0, time * 1.2];
    let fine_wave = perlin3.get(fine_wave_coord) as f32 * 0.02;

    // 回転運動による動的変化
    let rotation_angle = time_f * 0.5;
    let cos_rot = rotation_angle.cos();
    let sin_rot = rotation_angle.sin();
    let rotated_u = base_uv.0 * cos_rot - base_uv.1 * sin_rot;
    let rotated_v = base_uv.0 * sin_rot + base_uv.1 * cos_rot;

    let total_wave = large_wave + medium_wave + fine_wave;
    let uv = (rotated_u + total_wave, rotated_v + total_wave * 0.7);

    // 動的なオーブサイズ（呼吸するような効果）
    let breathing = (time * 1.5).sin() as f32 * 0.1;
    let radius = 0.75 + breathing;
    let dist_from_center = (uv.0.powi(2) + uv.1.powi(2)).sqrt();

    if dist_from_center < radius {
        let z = (radius.powi(2) - dist_from_center.powi(2)).sqrt();
        let normal = vec3_normalize((uv.0, uv.1, z));

        // 単一のコアがゆっくりと動き、オーブ全体を照らす効果
        let core_cycle = time * 0.4; // よりゆっくりとした動き
        let core_x = (core_cycle).cos() as f32 * 0.25; // より小さな軌道
        let core_y = (core_cycle * 0.6).sin() as f32 * 0.15; // 異なる周期で縦移動
        let core_pos = (core_x, core_y);

        // 現在位置からコアまでの距離
        let dist_to_core = ((uv.0 - core_pos.0).powi(2) + (uv.1 - core_pos.1).powi(2)).sqrt();

        // コアの強度計算（より大きな影響範囲）
        let core_base_radius = 0.2; // コアの基本サイズを大きく
        let core_pulsing = (time * 1.5).sin() as f32 * 0.08; // ゆっくりとした脈動
        let core_radius = core_base_radius + core_pulsing;

        // コアの影響をオーブ全体に広げる
        let core_influence_radius = radius * 1.2; // オーブ全体に影響
        let core_intensity = if dist_to_core < core_influence_radius {
            let core_distance_factor = 1.0 - (dist_to_core / core_influence_radius);
            let core_power = if dist_to_core < core_radius {
                // コア中心部：最大強度
                1.0 + (time * 2.0).sin() as f32 * 0.3
            } else {
                // コア外部：距離に応じて減衰
                core_distance_factor.powf(1.5) * (0.8 + (time * 1.8).sin() as f32 * 0.2)
            };
            core_power * core_distance_factor
        } else {
            0.0
        };

        // オーブ全体に広がるエネルギー波（よりゆっくり）
        let wave_cycle = time * 0.8;
        let wave_distance = ((uv.0 * 1.5).powi(2) + (uv.1 * 1.5).powi(2)).sqrt();
        let energy_wave = (wave_distance * 4.0 - wave_cycle as f32 * 2.0).sin();
        let wave_intensity =
            energy_wave.max(0.0) * 0.4 * (1.0 - dist_from_center / radius).powf(1.0);

        // コアからの放射状の光（オーブ全体を照らす効果）
        let radial_vector = (uv.0 - core_pos.0, uv.1 - core_pos.1);
        let radial_distance = (radial_vector.0.powi(2) + radial_vector.1.powi(2)).sqrt();
        let radial_effect = if radial_distance > 0.01 {
            let radial_intensity = (1.0 - radial_distance / radius).max(0.0);
            let radial_wave = (radial_distance * 6.0 - time_f * 1.5).sin().max(0.0);
            radial_intensity * radial_wave * 0.3
        } else {
            0.0
        };

        // 基本的な球体シェーディング（強化版）
        let view_dot = vec3_dot(normal, (0.0, 0.0, 1.0));
        let base_glow = view_dot.powf(1.5) * (1.0 + (time * 2.0).sin() as f32 * 0.2);

        // 動的ライティング（光源が回転）
        let light_rotation = time_f * 0.7;
        let dynamic_light_dir = vec3_normalize((
            light_rotation.cos() * 0.5,
            light_rotation.sin() * 0.3 + 0.7,
            -0.5,
        ));
        let diffuse = vec3_dot(normal, dynamic_light_dir).max(0.0).powf(1.0);

        // 距離に基づく減衰（より複雑な計算）
        let distance_factor = 1.0 - dist_from_center / radius;
        let distance_falloff = distance_factor.powf(0.8);

        // フレネル効果（端が光る効果）
        let fresnel = (1.0 - view_dot.abs()).powf(2.0) * 0.6;

        // 全体的な発光効果を追加
        let ambient_glow = 0.3 + (time * 1.8).sin() as f32 * 0.1;
        let edge_enhancement = distance_factor.powf(3.0) * fresnel;

        // すべての効果を統合（コアによるオーブ全体の照明効果を強化）
        let base_brightness =
            (base_glow * 0.4 + diffuse * 0.3 + ambient_glow * 0.3) * distance_falloff;
        let core_illumination = core_intensity * 0.6; // コアによる全体照明
        let enhanced_brightness = base_brightness
            + core_illumination
            + wave_intensity * 0.3
            + radial_effect
            + edge_enhancement;
        let final_brightness = enhanced_brightness.clamp(0.0, 1.0).powf(0.7);

        // 色の濃淡計算（コアの影響をより強く反映）
        let color_intensity = final_brightness.powf(0.6);
        let color_factor = color_intensity.clamp(0.0, 1.0);

        // コア部分の色の変化（オーブ全体への色の影響）
        let core_color_boost = (core_intensity * 0.4).clamp(0.0, 0.6);
        let wave_color_boost = wave_intensity * 0.2;
        let radial_color_boost = radial_effect * 0.3;
        let adjusted_color_factor =
            (color_factor + core_color_boost + wave_color_boost + radial_color_boost)
                .clamp(0.0, 1.0);

        // より劇的で明るい色の変化（コアの動きに応じて変化）
        let brightness_boost = 1.2 + (time * 0.8).sin() as f32 * 0.3 + core_intensity * 0.2;
        let r = (color_dark.0 + (color_bright.0 - color_dark.0) * adjusted_color_factor)
            * brightness_boost;
        let g = (color_dark.1 + (color_bright.1 - color_dark.1) * adjusted_color_factor)
            * brightness_boost;
        let b = (color_dark.2 + (color_bright.2 - color_dark.2) * adjusted_color_factor)
            * brightness_boost;

        Some(Voxel {
            luminance: final_brightness,
            color: (
                r.clamp(0.0, 255.0) as u8,
                g.clamp(0.0, 255.0) as u8,
                b.clamp(0.0, 255.0) as u8,
            ),
        })
    } else {
        None
    }
}

fn vec3_normalize(v: (f32, f32, f32)) -> (f32, f32, f32) {
    let mag = (v.0.powi(2) + v.1.powi(2) + v.2.powi(2)).sqrt();
    if mag == 0.0 {
        return (0.0, 0.0, 0.0);
    }
    (v.0 / mag, v.1 / mag, v.2 / mag)
}

fn vec3_dot(a: (f32, f32, f32), b: (f32, f32, f32)) -> f32 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2
}

// --- 2. メイン関数 ---

fn main() -> io::Result<()> {
    let mut pipeline = RenderPipeline::new();
    pipeline.add_layer(Box::new(SamplingLayer::new(1)));
    let char_mapper = LuminanceRamp::new(" .:-=+*#%@");
    let color_mapper = Gradient::new(Color::Rgb(10, 20, 40), Color::Rgb(150, 220, 255));
    pipeline.add_layer(Box::new(AsciiArtLayer::new(char_mapper, color_mapper)));

    app::run(move |app, frame| {
        let area = frame.size();
        let render_area = RenderArea::new(area.x, area.y, area.width, area.height);

        // サンプラーにアスペクト比を渡すように変更
        let sampler = SimpleScene::new(|u, v, time| {
            sample_orb_at(
                u,
                v,
                time,
                CHAR_ASPECT_RATIO * (area.width as f32 / area.height as f32),
            )
        });
        // Use RatatuiTarget wrapper
        let mut target = RatatuiTarget::new(frame.buffer_mut(), area);
        pipeline.execute(&mut target, render_area, app.time, &sampler);
    })
}
