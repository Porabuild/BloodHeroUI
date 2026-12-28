// Software D3D12 can spend longer replaying a static page than painting the
// moving control. Keep the last base layer in a private, per-window texture.
// Equality is byte-for-byte, including clip geometry. No hashes or model IDs.
// The overlay always draws separately over the freshly restored base.

enum { HERO_Q = 768, HERO_G = 4096, HERO_S = 1536, HERO_C = 2048, HERO_B = 256 };
typedef struct HeroSnapshot {
    bool valid;
    float scale;
    bool transparent;
    uint32_t width, height, qn, gn, sn, cn, bn;
    QuadInst q[HERO_Q];
    GlyphInst g[HERO_G];
    StrokeInst s[HERO_S];
    ClipRect c[HERO_C];
    UiGlyphBand bands[HERO_B];
} HeroSnapshot;

static bool hero_clip_changed(const HeroSnapshot *prior, const UiGpu *g, uint32_t n, uint32_t index) {
    if (index >= prior->cn || index >= n) return (index < prior->cn) != (index < n);
    return memcmp(prior->c+index,g->clips+index,sizeof(ClipRect))!=0;
}

// Opening an overlay inserts frame clips before DirectWrite appends its
// per-run clips. Slot addresses may move even when the effective geometry,
// feather and polarity do not. Compare the referenced rectangles as values.
static bool hero_same_glyph(const HeroSnapshot *prior,const UiGpu *g,uint32_t cn,
                            const GlyphInst *before,const GlyphInst *after) {
    if (memcmp(before,after,offsetof(GlyphInst,clip_ix)) ||
        (before->clip_ix>>16)!=(after->clip_ix>>16)) return false;
    const uint32_t a=before->clip_ix&0xffffu,b=after->clip_ix&0xffffu;
    if (a>=prior->cn || b>=cn) return a>=prior->cn && b>=cn;
    return memcmp(prior->c+a,g->clips+b,sizeof(ClipRect))==0;
}

static void hero_expand(const UiGpu *g, D3D12_RECT *box, float x0,float y0,float x1,float y1) {
    if (!isfinite(x0) || !isfinite(x1) || !isfinite(y0) || !isfinite(y1) || x1<x0 || y1<y0) {
        *box=(D3D12_RECT){0,0,(LONG)g->px_w,(LONG)g->px_h};
        return;
    }
    const float sx=(float)g->px_w/(float)g->width_pt;
    const float sy=(float)g->px_h/(float)g->height_pt;
    // Outward quantization plus two pixels protects subpixel sampling and AA.
    box->left=(LONG)fmaxf(0,fminf((float)box->left,floorf(x0*sx)-2));
    box->top=(LONG)fmaxf(0,fminf((float)box->top,floorf(y0*sy)-2));
    box->right=(LONG)fminf((float)g->px_w,fmaxf((float)box->right,ceilf(x1*sx)+2));
    box->bottom=(LONG)fminf((float)g->px_h,fmaxf((float)box->bottom,ceilf(y1*sy)+2));
}

static void hero_quad(const UiGpu *g,D3D12_RECT *box,const QuadInst *q) {
    const float pad=fmaxf(1.5f,(float)q->shadow[0]*2.4f+fabsf((float)q->shadow[1])+2.0f);
    hero_expand(g,box,q->rect[0]-pad,q->rect[1]-pad,
                q->rect[0]+q->rect[2]+pad,q->rect[1]+q->rect[3]+pad);
}

static void hero_glyph(const UiGpu *g,D3D12_RECT *box,const GlyphInst *glyph) {
    const float x=floorf(glyph->pos[0]), y=floorf(glyph->pos[1]);
    hero_expand(g,box,x/g->scale,y/g->scale,
                (x+glyph->size[0]+1.0f)/g->scale,(y+glyph->size[1]+1.0f)/g->scale);
}

static void hero_stroke(const UiGpu *g,D3D12_RECT *box,const StrokeInst *s) {
    float x=s->ctrl[0],y=s->ctrl[1],pad=s->end_w[2]+2.0f;
    if(s->meta[3]==2u) {
        pad+=s->end_w[0];
        hero_expand(g,box,x-pad,y-pad,x+pad,y+pad);
    } else {
        hero_expand(g,box,fminf(x,fminf(s->ctrl[2],s->end_w[0]))-pad,
                    fminf(y,fminf(s->ctrl[3],s->end_w[1]))-pad,
                    fmaxf(x,fmaxf(s->ctrl[2],s->end_w[0]))+pad,
                    fmaxf(y,fmaxf(s->ctrl[3],s->end_w[1]))+pad);
    }
}

static D3D12_RECT hero_damage(UiGpu *g,bool transparent,bool atlas_dirty,
    uint32_t qn,uint32_t gn,const StrokeInst *strokes,uint32_t sn,uint32_t cn,
    const UiGlyphBand *bands,uint32_t bn,bool eligible) {
    D3D12_RECT whole={0,0,(LONG)g->px_w,(LONG)g->px_h};
    if (!g->shared->is_warp || !eligible || qn>HERO_Q || gn>HERO_G || sn>HERO_S ||
        cn>HERO_C || bn>HERO_B || g->width_pt==0 || g->height_pt==0 ||
        !(g->scale>=0.001f) || (uint64_t)g->px_w*g->px_h>8388608u) {
        if (g->hero_prev) g->hero_prev->valid=false;
        return whole;
    }
    if (!g->hero_prev) g->hero_prev=calloc(1,sizeof(HeroSnapshot));
    if (!g->hero_prev) return whole;
    if (!g->hero_base) {
        g->hero_base=create_tex2d(g->shared->device,g->px_w,g->px_h,
            DXGI_FORMAT_B8G8R8A8_TYPELESS,D3D12_RESOURCE_FLAG_NONE,D3D12_RESOURCE_STATE_COPY_SOURCE,NULL);
        if (!g->hero_base) return whole;
    }
    HeroSnapshot *p=g->hero_prev;
    D3D12_RECT damage=whole;
    if (p->valid && !atlas_dirty && p->scale==g->scale && p->width==g->width_pt &&
        p->height==g->height_pt && p->transparent==transparent) {
        damage=(D3D12_RECT){whole.right,whole.bottom,0,0};
        // A newly mounted focus ring or a changing label can insert a
        // primitive. Align the identical suffix before diffing the middle
        // so an insertion doesn't invalidate every later control.
        uint32_t end_q=qn, old_q=p->qn;
        while(end_q && old_q) {
            const QuadInst *q=g->quads+end_q-1;
            if (memcmp(q,p->q+old_q-1,sizeof(*q)) ||
                ((q->flags&32u) && hero_clip_changed(p,g,cn,q->flags>>16))) break;
            --end_q;
            --old_q;
        }
        for (uint32_t i=0;i<end_q || i<old_q;++i) {
            if (i<end_q && i<old_q && memcmp(p->q+i,g->quads+i,sizeof(QuadInst))==0 &&
                (!(p->q[i].flags&32u) || !hero_clip_changed(p,g,cn,p->q[i].flags>>16))) continue;
            if (i<end_q) hero_quad(g,&damage,g->quads+i);
            if (i<old_q) hero_quad(g,&damage,p->q+i);
        }
        uint32_t end_g=gn, old_g=p->gn;
        uint32_t cur_band=bn,old_band=p->bn;
        while (end_g && old_g) {
            if (cur_band && end_g<=bands[cur_band-1].first) --cur_band;
            if (old_band && old_g<=p->bands[old_band-1].first) --old_band;
            const uint32_t z=cur_band?bands[cur_band-1].band:0;
            const uint32_t prev_z=old_band?p->bands[old_band-1].band:0;
            const GlyphInst *glyph=g->glyphs+end_g-1;
            if (z!=prev_z || !hero_same_glyph(p,g,cn,p->g+old_g-1,glyph)) break;
            --end_g;
            --old_g;
        }
        cur_band=old_band=0;
        for (uint32_t i=0;i<end_g || i<old_g;++i) {
            if (cur_band+1<bn && i>=bands[cur_band+1].first) ++cur_band;
            if (old_band+1<p->bn && i>=p->bands[old_band+1].first) ++old_band;
            const uint32_t z=bn?bands[cur_band].band:0;
            const uint32_t prev_z=p->bn?p->bands[old_band].band:0;
            if (z==prev_z && i<end_g && i<old_g && hero_same_glyph(p,g,cn,p->g+i,g->glyphs+i)) continue;
            if (i<end_g) hero_glyph(g,&damage,g->glyphs+i);
            if (i<old_g) hero_glyph(g,&damage,p->g+i);
        }
        uint32_t end_s=sn,old_s=p->sn;
        while (end_s && old_s) {
            const StrokeInst *stroke=strokes+end_s-1;
            if (memcmp(stroke,p->s+old_s-1,sizeof(*stroke)) ||
                hero_clip_changed(p,g,cn,stroke->meta[0])) break;
            --end_s;
            --old_s;
        }
        for (uint32_t i=0;i<end_s || i<old_s;++i) {
            if (i<end_s && i<old_s && memcmp(p->s+i,strokes+i,sizeof(StrokeInst))==0 &&
                !hero_clip_changed(p,g,cn,p->s[i].meta[0])) continue;
            if (i<end_s) hero_stroke(g,&damage,strokes+i);
            if (i<old_s) hero_stroke(g,&damage,p->s+i);
        }
    }
    p->width=g->width_pt; p->height=g->height_pt; p->scale=g->scale;
    p->transparent=transparent;
    p->qn=qn; p->gn=gn; p->sn=sn; p->cn=cn; p->bn=bn;
    if (qn) memcpy(p->q,g->quads,qn*sizeof(QuadInst));
    if (gn) memcpy(p->g,g->glyphs,gn*sizeof(GlyphInst));
    if (sn) memcpy(p->s,strokes,sn*sizeof(StrokeInst));
    if (cn) memcpy(p->c,g->clips,cn*sizeof(ClipRect));
    if (bn) memcpy(p->bands,bands,bn*sizeof(UiGlyphBand));
    p->valid=true;
    return damage;
}

static void hero_restore(UiGpu *g,ID3D12GraphicsCommandList *cmd,ID3D12Resource *target) {
    barrier_transition(cmd,target,D3D12_RESOURCE_STATE_RENDER_TARGET,D3D12_RESOURCE_STATE_COPY_DEST);
    ID3D12GraphicsCommandList_CopyResource(cmd,target,g->hero_base);
    barrier_transition(cmd,target,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_RENDER_TARGET);
}

static void hero_remember(UiGpu *g,ID3D12GraphicsCommandList *cmd,ID3D12Resource *target,D3D12_RECT r) {
    if (!g->hero_base || !g->hero_prev || !g->hero_prev->valid) return;
    barrier_transition(cmd,target,D3D12_RESOURCE_STATE_RENDER_TARGET,D3D12_RESOURCE_STATE_COPY_SOURCE);
    barrier_transition(cmd,g->hero_base,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_COPY_DEST);
    D3D12_TEXTURE_COPY_LOCATION src={.pResource=target,.Type=D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX};
    D3D12_TEXTURE_COPY_LOCATION dst={.pResource=g->hero_base,.Type=D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX};
    D3D12_BOX box={(UINT)r.left,(UINT)r.top,0,(UINT)r.right,(UINT)r.bottom,1};
    ID3D12GraphicsCommandList_CopyTextureRegion(cmd,&dst,box.left,box.top,0,&src,&box);
    barrier_transition(cmd,g->hero_base,D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_COPY_SOURCE);
    barrier_transition(cmd,target,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_RENDER_TARGET);
}
