    // The strictly interior box excludes every rounded corner, every AA
    // ramp and the entire border. Its intersection with the analogous
    // clip interior has full coverage, independent of pixel scale.
    float4 colors = unpack_f16x4(q.fill);
    float4 r = unpack_f16x4(q.radii);
    float corner = max(max(r.x, r.y), max(r.z, r.w));
    float edge = max(0.0, unpack_f16x4(q.border).x) + 1.0;
    float2 solid_lo = q.rect.xy + edge;
    float2 solid_hi = q.rect.xy + q.rect.zw - edge;
    bool ok = q.kind == 0u && colors.a > 0.0005;
    float3 dither_slope = 0.0;
    if (ok && colors.a < 1.0 && sh.x > 0.01 && sh.w > 0.001) {
        // At more than 6.25 sigma inside both straight edges, poly_erf
        // rounds to 1 in float32. Stay inside the shadow's corner radii,
        // where the curved-segment correction weight is zero.
        float distance = max(corner, 6.25 * max(sh.x * 0.5, 0.5)) + 1.0;
        float2 offset = float2(0, sh.y);
        solid_lo = max(solid_lo, q.rect.xy + offset + distance);
        solid_hi = min(solid_hi, q.rect.xy + q.rect.zw + offset - distance);
        colors.a += sh.w * (1.0 - saturate(colors.a));
        float3 unpre = colors.rgb / max(colors.a, 1e-6);
        dither_slope = clamp(2.27488 * pow(max(unpre, 0.0031308), 7.0 / 12.0),
                             1.0 / 12.92, 1.0);
    }
    float4 clip_box = q.clip;
    float clip_edge = 0.0;
    if ((q.flags & 32u) != 0u) {
        uint slot = q.flags >> 16u;
        if (slot < clip_count) {
            ClipRect cr = clips[slot];
            clip_box = cr.rect;
            clip_edge = max(max(cr.radii.x, cr.radii.y), max(cr.radii.z, cr.radii.w)) + 1.0;
            ok = ok && all(clip_box.zw < 1e9);
        } else {
            ok = false;
        }
    }
    if (any(clip_box != 0.0)) {
        solid_lo = max(solid_lo, clip_box.xy + clip_edge);
        solid_hi = min(solid_hi, clip_box.xy + clip_box.zw - clip_edge);
    }
    outv.solid = ok ? float4(solid_lo, solid_hi) : float4(1,1,0,0);
    outv.ink = colors;
    outv.ramp = float4(dither_slope, corner);
