// Exact coverage for pixel-snapped rectangular fills on software Vulkan.
// The CPU rejects fractional edges, partial clips, radii, borders and shadows.
struct FlatVOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) @interpolate(flat) ink: vec4<f32>,
}

@vertex
fn flat_vs(@builtin(vertex_index) vertex: u32, @builtin(instance_index) index: u32) -> FlatVOut {
    let q = quads[index];
    var result: FlatVOut;
    result.pos = to_ndc(q.rect.xy + q.rect.zw * unit_quad(vertex));
    result.ink = f16x4(q.fill);
    return result;
}

@fragment
fn flat_fs(input: FlatVOut) -> @location(0) vec4<f32> {
    return input.ink;
}
