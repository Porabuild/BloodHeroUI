// Keep normal batching on hardware. On software adapters a full-window
// constant color needs neither an instance lookup nor an SDF per fragment.
static bool hero_flat_quad(const UiGpu *g, const QuadInst *q) {
    if (!g->hero_flat || q->kind != 0u || (q->flags & 32u) ||
        q->rect[2] <= 0.0f || q->rect[3] <= 0.0f || q->rect[2] * q->rect[3] < 4096.0f ||
        !(q->fill[3] > 0.0005f) || !(q->border[0] <= 0.01f) ||
        (q->shadow[0] > 0.01f && q->shadow[3] > 0.001f)) return false;
    if ((float)g->width_pt * g->scale != (float)g->px_w ||
        (float)g->height_pt * g->scale != (float)g->px_h) return false;
    for (unsigned i = 0; i < 4; ++i) {
        float pixel = q->rect[i] * g->scale;
        if (!isfinite(pixel) || fabsf(pixel) > 65536.0f || floorf(pixel) != pixel ||
            !isfinite(q->clip[i]) || !(q->radii[i] <= 0.01f) ||
            !(q->fill[i] >= 0.0f && q->fill[i] <= 1.0f)) return false;
    }
    if (q->clip[0] || q->clip[1] || q->clip[2] || q->clip[3]) {
        if (q->clip[0] > q->rect[0] || q->clip[1] > q->rect[1] ||
            q->clip[0] + q->clip[2] < q->rect[0] + q->rect[2] ||
            q->clip[1] + q->clip[3] < q->rect[1] + q->rect[3]) return false;
    }
    return true;
}

static WGPURenderPipeline hero_quad_pipeline(const UiGpu *g, const QuadInst *q) {
    if (q->kind == 1u) return g->vibrancy_pso;
    return hero_flat_quad(g, q) ? g->hero_flat : g->quad_pso;
}

// Only the uninterrupted opaque prefix of the first draw band is eligible.
// This runs after upload so a failed upload cannot become a visible clear.
static uint32_t hero_background(const UiGpu *g, uint32_t count, WGPUColor *clear) {
    uint32_t first = 0;
    while (first < count) {
        const QuadInst *q = g->quads + first;
        if (!hero_flat_quad(g, q) || ui_draw_band(q->flags) != 0u ||
            q->fill[3] != 1.0f || q->rect[0] > 0 || q->rect[1] > 0 ||
            q->rect[0] + q->rect[2] < (float)g->width_pt ||
            q->rect[1] + q->rect[3] < (float)g->height_pt) break;
        *clear = (WGPUColor){ q->fill[0], q->fill[1], q->fill[2], 1.0 };
        ++first;
    }
    return first;
}
