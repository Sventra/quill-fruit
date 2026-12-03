// Added by the Quill project (2026). See third_party/gpui-pre-wgpu/QUILL-CHANGES.md.
//
// The flare (`FlareQuad`): Quill's Fruit design background, concatenated
// after `shaders.wgsl` (for `globals`, `Bounds`, `ContentMask`,
// `clip_to_mask`, `to_device_position_impl`, `rounded_mask_coverage` and
// `blend_color`) and `shaders_storage.wgsl` (which `shaders.wgsl` calls).
// A line-by-line port of `quill::fruit::flare` (src/fruit/flare.rs), as is
// `flare_fragment` in gpui-pre-windows' shaders_flare.hlsl.

// QUILL: instance layouts, in bytes: each struct's size and the offset of
// its `content_mask`. src/ui/rounded_mask_tests.rs checks these lines
// against the Rust structs, so a struct changed on one side fails a test.
// QUILL-LAYOUT FlareQuad size=176 mask=24

struct FlareQuad {
    order: u32,
    pad: u32,
    bounds: Bounds,
    content_mask: ContentMask,
    colors: array<vec4<f32>, 5>,
    time: f32,
    flare: f32,
    grain: f32,
    glow_from_bottom: u32,
    scale_factor: f32,
    pad2: u32,
}

@group(1) @binding(4) var<storage, read> b_flares: array<FlareQuad>;

const FLARE_PERIOD_S: f32 = 60.0;
const FLARE_TAU: f32 = 6.28318530718;

fn flare_fract(x: f32) -> f32 {
    return x - floor(x);
}

fn flare_hash(x: f32, y: f32) -> f32 {
    var px = flare_fract(x * 123.34);
    var py = flare_fract(y * 456.21);
    let d = px * (px + 45.32) + py * (py + 45.32);
    px += d;
    py += d;
    return flare_fract(px * py);
}

fn flare_noise(x: f32, y: f32) -> f32 {
    let ix = floor(x);
    let iy = floor(y);
    let fx = x - ix;
    let fy = y - iy;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    return mix(
        mix(flare_hash(ix, iy), flare_hash(ix + 1.0, iy), ux),
        mix(flare_hash(ix, iy + 1.0), flare_hash(ix + 1.0, iy + 1.0), ux),
        uy,
    );
}

fn flare_fbm(x0: f32, y0: f32) -> f32 {
    var x = x0;
    var y = y0;
    var value = 0.0;
    var amplitude = 0.5;
    for (var i = 0; i < 5; i++) {
        value += amplitude * flare_noise(x, y);
        x = x * 2.03 + 1.7;
        y = y * 2.03 + 9.2;
        amplitude *= 0.5;
    }
    return value;
}

// `d` and `reach` of `quill::fruit::flare::field`.
fn flare_field(f: FlareQuad, x: f32, v: f32, aspect: f32) -> vec2<f32> {
    let phase = FLARE_TAU * flare_fract(f.time / FLARE_PERIOD_S);
    let c = cos(phase);
    let s = sin(phase);
    let arc = 0.16 + 0.10 * (1.0 - (2.0 * x - 1.0) * (2.0 * x - 1.0));
    let qx = x * aspect * 2.2 + 0.6 * c;
    let qy = v * 0.8 + 0.6 * s;
    let warp = flare_fbm(
        qx + flare_fbm(qx * 1.6 + 0.4 * c, qy * 1.6 + 0.4 * s),
        qy + flare_fbm(qx * 1.3 - 0.3 * c, qy * 1.3 - 0.3 * s),
    );
    let streak = flare_fbm(x * aspect * 7.0 + warp * 2.2 + 0.25 * c, v * 1.1 + 1.15 * s);
    let b1 = pow(0.5 + 0.5 * sin(5.0 * phase + 4.0 * x + 3.0 * warp), 6.0);
    let b2 = pow(0.5 + 0.5 * sin(3.0 * phase - 6.5 * x + 1.3 + 2.0 * warp), 9.0);
    let streak2 = streak * streak;
    let reach = f.flare * (0.06 + 0.30 * streak2 + 0.35 * (b1 + b2) * streak2);
    return vec2<f32>((v - arc) / (0.55 + reach), reach);
}

fn flare_step(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn flare_ramp(f: FlareQuad, s: f32) -> vec3<f32> {
    var c = f.colors[0].rgb;
    c = mix(c, f.colors[1].rgb, flare_step(-0.10, 0.05, s));
    c = mix(c, f.colors[2].rgb, flare_step(0.04, 0.20, s));
    c = mix(c, f.colors[3].rgb, flare_step(0.20, 0.42, s));
    c = mix(c, f.colors[4].rgb, flare_step(0.42, 0.85, s));
    return c;
}

struct FlareVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) flare_id: u32,
}

@vertex
fn vs_flare(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) instance_id: u32) -> FlareVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    let f = b_flares[instance_id];
    let clipped = clip_to_mask(unit_vertex, f.bounds, f.content_mask.bounds);
    var out = FlareVarying();
    out.position = to_device_position_impl(clipped.position);
    out.flare_id = instance_id;
    return out;
}

@fragment
fn fs_flare(input: FlareVarying) -> @location(0) vec4<f32> {
    let f = b_flares[input.flare_id];
    let size = max(f.bounds.size, vec2<f32>(1.0, 1.0));
    // The pixel, counted from the flare's top left, as the CPU raster counts.
    let pixel = floor(input.position.xy - f.bounds.origin);
    let x = (pixel.x + 0.5) / size.x;
    let from_top = (pixel.y + 0.5) / size.y;
    let v = select(from_top, 1.0 - from_top, f.glow_from_bottom != 0u);
    let field = flare_field(f, x, v, size.x / size.y);
    let scatter = flare_hash(pixel.x, pixel.y);
    let film = flare_hash(pixel.y * 1.3, pixel.x * 1.3 + f.time);
    let s = field.x + (scatter - 0.5) * 0.07 * f.grain - field.y * 0.25;
    let color = clamp(flare_ramp(f, s) + (film - 0.5) * 0.06 * f.grain, vec3<f32>(0.0), vec3<f32>(1.0));
    let coverage = rounded_mask_coverage(input.position.xy, f.content_mask.rounded);
    return blend_color(vec4<f32>(color, 1.0), coverage);
}
