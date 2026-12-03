// Added by the Quill project (2026). See third_party/gpui-pre-windows/QUILL-CHANGES.md.
//
// The flare (`FlareQuad`): Quill's Fruit design background, compiled from this
// file on its own so a shader error here can only leave the flare undrawn
// (the still flare under it shows), never fail the window's other shaders.
// It includes `shaders.hlsl` for `GlobalParams`, `BatchParams`, `Bounds`,
// `ContentMask`, `clip_to_mask`, `to_device_position_impl`,
// `rounded_mask_coverage` and `to_output`.
//
// A line-by-line port of `quill::fruit::flare` (src/fruit/flare.rs): `field`,
// `shade` and the per-pixel grain of `raster`. The CPU draws the field on a
// grid four pixels apart; here every pixel works it out, which is the same
// picture, sharper.
#include "shaders.hlsl"

// QUILL: instance layouts, in bytes: each struct's size and the offset of
// its `content_mask`. src/ui/rounded_mask_tests.rs checks these lines
// against the Rust structs, so a struct changed on one side fails a test.
// QUILL-LAYOUT FlareQuad size=176 mask=24

struct FlareQuad {
    uint order;
    uint pad;
    Bounds bounds;
    ContentMask content_mask;
    float4 colors[5];
    float time;
    float flare;
    float grain;
    uint glow_from_bottom;
    float scale_factor;
    uint pad2;
};

StructuredBuffer<FlareQuad> flares: register(t1);

static const float FLARE_PERIOD_S = 60.0;
static const float FLARE_TAU = 6.28318530718;

float flare_fract(float x) {
    return x - floor(x);
}

float flare_hash(float x, float y) {
    float px = flare_fract(x * 123.34);
    float py = flare_fract(y * 456.21);
    float d = px * (px + 45.32) + py * (py + 45.32);
    px += d;
    py += d;
    return flare_fract(px * py);
}

float flare_noise(float x, float y) {
    float ix = floor(x);
    float iy = floor(y);
    float fx = x - ix;
    float fy = y - iy;
    float ux = fx * fx * (3.0 - 2.0 * fx);
    float uy = fy * fy * (3.0 - 2.0 * fy);
    return lerp(
        lerp(flare_hash(ix, iy), flare_hash(ix + 1.0, iy), ux),
        lerp(flare_hash(ix, iy + 1.0), flare_hash(ix + 1.0, iy + 1.0), ux),
        uy);
}

float flare_fbm(float x, float y) {
    float value = 0.0;
    float amplitude = 0.5;
    [unroll]
    for (int i = 0; i < 5; i++) {
        value += amplitude * flare_noise(x, y);
        x = x * 2.03 + 1.7;
        y = y * 2.03 + 9.2;
        amplitude *= 0.5;
    }
    return value;
}

// `d` and `reach` of `quill::fruit::flare::field`.
float2 flare_field(FlareQuad f, float x, float v, float aspect) {
    float phase = FLARE_TAU * flare_fract(f.time / FLARE_PERIOD_S);
    float c = cos(phase);
    float s = sin(phase);
    float arc = 0.16 + 0.10 * (1.0 - (2.0 * x - 1.0) * (2.0 * x - 1.0));
    float qx = x * aspect * 2.2 + 0.6 * c;
    float qy = v * 0.8 + 0.6 * s;
    float warp = flare_fbm(
        qx + flare_fbm(qx * 1.6 + 0.4 * c, qy * 1.6 + 0.4 * s),
        qy + flare_fbm(qx * 1.3 - 0.3 * c, qy * 1.3 - 0.3 * s));
    float streak = flare_fbm(x * aspect * 7.0 + warp * 2.2 + 0.25 * c, v * 1.1 + 1.15 * s);
    float b1 = pow(0.5 + 0.5 * sin(5.0 * phase + 4.0 * x + 3.0 * warp), 6.0);
    float b2 = pow(0.5 + 0.5 * sin(3.0 * phase - 6.5 * x + 1.3 + 2.0 * warp), 9.0);
    float streak2 = streak * streak;
    float reach = f.flare * (0.06 + 0.30 * streak2 + 0.35 * (b1 + b2) * streak2);
    return float2((v - arc) / (0.55 + reach), reach);
}

float flare_step(float edge0, float edge1, float x) {
    float t = saturate((x - edge0) / (edge1 - edge0));
    return t * t * (3.0 - 2.0 * t);
}

float3 flare_ramp(FlareQuad f, float s) {
    float3 c = f.colors[0].rgb;
    c = lerp(c, f.colors[1].rgb, flare_step(-0.10, 0.05, s));
    c = lerp(c, f.colors[2].rgb, flare_step(0.04, 0.20, s));
    c = lerp(c, f.colors[3].rgb, flare_step(0.20, 0.42, s));
    c = lerp(c, f.colors[4].rgb, flare_step(0.42, 0.85, s));
    return c;
}

struct FlareFragmentInput {
    nointerpolation uint flare_id: TEXCOORD0;
    float4 position: SV_Position;
};

FlareFragmentInput flare_vertex(uint vertex_id: SV_VertexID, uint instance_id: SV_InstanceID) {
    float2 unit_vertex = float2(float(vertex_id & 1u), 0.5 * float(vertex_id & 2u));
    uint flare_id = batch_start_index + instance_id;
    FlareQuad f = flares[flare_id];
    ClippedVertex vertex = clip_to_mask(unit_vertex, f.bounds, f.content_mask.bounds);
    FlareFragmentInput output;
    output.position = to_device_position_impl(vertex.position);
    output.flare_id = flare_id;
    return output;
}

float4 flare_fragment(FlareFragmentInput input): SV_Target {
    FlareQuad f = flares[input.flare_id];
    float2 size = max(f.bounds.size, float2(1.0, 1.0));
    // The pixel, counted from the flare's top left, as the CPU raster counts.
    float2 pixel = floor(input.position.xy - f.bounds.origin);
    float x = (pixel.x + 0.5) / size.x;
    float from_top = (pixel.y + 0.5) / size.y;
    float v = f.glow_from_bottom != 0u ? 1.0 - from_top : from_top;
    float2 field = flare_field(f, x, v, size.x / size.y);
    float scatter = flare_hash(pixel.x, pixel.y);
    float film = flare_hash(pixel.y * 1.3, pixel.x * 1.3 + f.time);
    float s = field.x + (scatter - 0.5) * 0.07 * f.grain - field.y * 0.25;
    float3 color = saturate(flare_ramp(f, s) + (film - 0.5) * 0.06 * f.grain);
    float coverage = rounded_mask_coverage(input.position.xy, f.content_mask.rounded);
    return to_output(float4(color, coverage));
}
