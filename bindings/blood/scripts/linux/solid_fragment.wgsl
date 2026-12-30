    let solid_pt = frag_pt(in.pos.xy);
    let inside = min(solid_pt - in.solid.xy, in.solid.zw - solid_pt);
    if (min(inside.x, inside.y) >= 0.0 && max(inside.x, inside.y) >= in.ramp.w) {
        if (in.ramp.x > 0.0) {
            let rgb = max(in.ink.rgb + ign_dither(in.pos.xy) * in.ramp.xyz * in.ink.a, vec3<f32>(0.0));
            return vec4<f32>(rgb, in.ink.a);
        }
        return in.ink;
    }
