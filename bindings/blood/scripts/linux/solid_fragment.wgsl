    let inside = min(in.pt - in.solid.xy, in.solid.zw - in.pt);
    if (min(inside.x, inside.y) >= 0.0 && max(inside.x, inside.y) >= in.ramp.w) {
        if (in.ramp.x > 0.0) {
            let rgb = max(in.ink.rgb + ign_dither(in.pos.xy) * in.ramp.xyz * in.ink.a, vec3<f32>(0.0));
            return vec4<f32>(rgb, in.ink.a);
        }
        return in.ink;
    }
