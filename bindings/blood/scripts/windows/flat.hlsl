
// Only selected for snapped, unclipped plain rectangles. A rectangle with
// zero radius and no border has a binary fill coverage in the main shader.
struct FlatVOut {
    float4 position : SV_Position;
    nointerpolation float4 fill : TEXCOORD0;
};

FlatVOut flat_vs(uint vid : SV_VertexID, uint inst : SV_InstanceID) {
    QuadInst q = quads[base_instance + inst];
    FlatVOut result;
    result.position = to_ndc(q.rect.xy + q.rect.zw * unit_quad(vid));
    result.fill = unpack_f16x4(q.fill);
    return result;
}

float4 flat_fs(FlatVOut input) : SV_Target0 {
    return input.fill;
}
