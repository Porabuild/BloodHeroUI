    float2 inside = min(inp.pt - inp.solid.xy, inp.solid.zw - inp.pt);
    [branch] if (min(inside.x, inside.y) >= 0.0 && max(inside.x, inside.y) >= inp.ramp.w) {
        float4 fast = inp.ink;
        if (inp.ramp.x > 0.0) {
            fast.rgb = max(fast.rgb + ign_dither(inp.pos.xy) * inp.ramp.xyz * fast.a, 0.0);
        }
        return fast;
    }
