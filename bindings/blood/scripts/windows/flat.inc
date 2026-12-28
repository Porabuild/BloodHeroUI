static bool hero_flat(const UiGpu *g, const QuadInst *q) {
    if (!g->shared->is_warp || !g->shared->hero_flat || q->kind != 0u || (q->flags&32u) ||
        q->rect[2]*q->rect[3]<4096.0f || q->fill[3]<=0.0005f || q->border[0]>0.01f ||
        (q->shadow[0]>0.01f && q->shadow[3]>0.001f)) return false;
    if (g->width_pt*g->scale!=(float)g->px_w || g->height_pt*g->scale!=(float)g->px_h) return false;
    for (unsigned i=0;i<4;i++) {
        const float coord=q->rect[i]*g->scale;
        if (!isfinite(coord) || fabsf(coord)>65536.0f || floorf(coord)!=coord || q->radii[i]>0.01f)
            return false;
    }
    if (q->clip[0] || q->clip[1] || q->clip[2] || q->clip[3]) {
        if (q->clip[0]>q->rect[0] || q->clip[1]>q->rect[1] ||
            q->clip[0]+q->clip[2]<q->rect[0]+q->rect[2] ||
            q->clip[1]+q->clip[3]<q->rect[1]+q->rect[3]) return false;
    }
    return q->rect[2]>0 && q->rect[3]>0;
}

static ID3D12PipelineState *hero_pipe(const UiGpu *g,const UiPsoSet *psos,const QuadInst *q) {
    if (q->kind==0u && g->shared->is_warp && !psos->owned[UI_PSO_QUAD]) {
        const bool border=q->border[0]>0.01f && q->second_ink[3]>0.001f;
        const bool shadow=q->shadow[0]>0.01f && q->shadow[3]>0.001f;
        if (!border && !shadow && q->fill[3]<=0.0005f) return NULL;
        const float radius=(float)q->radii[0];
        if (g->shared->hero_panel && shadow && !border && !(q->flags&33u) && radius>0.01f &&
            radius<=q->rect[2]*0.5f && radius<=q->rect[3]*0.5f &&
            q->radii[1]==radius && q->radii[2]==radius && q->radii[3]==radius &&
            q->rect[2]*q->rect[3]>=16384.0f) return g->shared->hero_panel;
        if (hero_flat(g,q)) return g->shared->hero_flat;
    }
    return q->kind==1u ? psos->pso[UI_PSO_VIBRANCY] : psos->pso[UI_PSO_QUAD];
}
