use ratatui::{prelude::*, style::Color};
use std::io;
use three_cui_renderer::{
    app,
    core::{SimpleScene, Voxel},
    render::{
        GpuComputeLayer, RenderArea, RenderPipeline,
        layers::AsciiArtLayer,
        mappers::{Gradient, LuminanceRamp},
        target::RatatuiTarget,
    },
};

const SHADER: &str = r#"
struct Uniforms {
    time: f32,
    width: f32,
    height: f32,
    _pad: f32,
};

struct HighSample {
    lum: f32,
    _pad1: f32,
    _pad2: f32,
    _pad3: f32,
    rgb: vec3<f32>,
    _pad4: f32,
    normal: vec3<f32>,
    _pad5: f32,
    depth: f32,
    feature: f32,
    _pad6: f32,
    _pad7: f32,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var<storage, read_write> output: array<HighSample>;

fn sdf_sphere(p: vec3<f32>, r: f32) -> f32 {
    return length(p) - r;
}

fn rotate_y(p: vec3<f32>, angle: f32) -> vec3<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec3<f32>(c * p.x + s * p.z, p.y, -s * p.x + c * p.z);
}

@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let x = f32(global_id.x);
    let y = f32(global_id.y);
    let width = uniforms.width;
    let height = uniforms.height;

    if (x >= width || y >= height) {
        return;
    }

    let index = global_id.y * u32(width) + global_id.x;

    let uv = vec2<f32>(x / width, y / height) * 2.0 - 1.0;
    let aspect = width / height;
    let p = vec2<f32>(uv.x * aspect, -uv.y); // Y is flipped in 2D

    // Raymarching
    let ro = vec3<f32>(0.0, 0.0, -3.0);
    let rd = normalize(vec3<f32>(p, 1.5));

    // Rotate camera/object
    let ro_rot = rotate_y(ro, uniforms.time * 0.5);
    let rd_rot = rotate_y(rd, uniforms.time * 0.5);

    var t = 0.0;
    var hit = false;
    for (var i = 0; i < 64; i++) {
        let pos = ro_rot + rd_rot * t;
        let d = sdf_sphere(pos, 1.0);
        if (d < 0.01) {
            hit = true;
            break;
        }
        t += d;
        if (t > 10.0) {
            break;
        }
    }

    var color = vec3<f32>(0.0);
    var lum = 0.0;

    if (hit) {
        let pos = ro_rot + rd_rot * t;
        let normal = normalize(pos); // For sphere centered at 0
        let light = normalize(vec3<f32>(1.0, 1.0, -1.0));
        let diff = max(dot(normal, light), 0.0);

        let col_base = 0.5 + 0.5 * cos(uniforms.time + vec3<f32>(0.0, 2.0, 4.0));
        color = col_base * diff;
        lum = diff;
    } else {
        // Background
        lum = 0.0;
        color = vec3<f32>(0.0);
    }

    var sample_out: HighSample;
    sample_out.lum = lum;
    sample_out.rgb = color;
    sample_out.normal = vec3<f32>(0.0); // Not calculated here
    sample_out.depth = t;
    sample_out.feature = 0.0;
    // Padding should be zeroed implicitly or ignored

    output[index] = sample_out;
}
"#;

fn main() -> io::Result<()> {
    let mut pipeline = RenderPipeline::new();

    // Use GpuComputeLayer instead of SamplingLayer
    pipeline.add_layer(Box::new(GpuComputeLayer::new(SHADER.to_string(), 1)));

    let char_mapper = LuminanceRamp::new(" .:-=+*#%@");
    let color_mapper = Gradient::new(Color::Rgb(10, 20, 40), Color::Rgb(255, 100, 100));
    pipeline.add_layer(Box::new(AsciiArtLayer::new(char_mapper, color_mapper)));

    app::run(move |app, frame| {
        let area = frame.size();
        let render_area = RenderArea::new(area.x, area.y, area.width, area.height);

        // Dummy sampler needed for type satisfaction, though GPU layer ignores it
        let sampler = SimpleScene::new(|_, _, _| Some(Voxel::default()));

        let mut target = RatatuiTarget::new(frame.buffer_mut(), area);
        pipeline.execute(&mut target, render_area, app.time, &sampler);
    })
}
