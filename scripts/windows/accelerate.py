#!/usr/bin/env python3
"""Build a D3D12 application with an exact flat-interior fast path in the quad pipeline."""

import argparse
import shutil
import subprocess
import sys
from hashlib import sha256
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import automation
from build_wasm import package, replace
from native_ir import compile_executable

HERE = Path(__file__).resolve().parent
HLSL = "2fe37c646ef6ca6d10911929011e4f98ee047853164754aa02b5bf60ac753dc2"


def shader_source(src):
    src = replace(
        src,
        "struct QuadVOut {",
        """struct QuadVOut {
    nointerpolation float4 solid : TEXCOORD2;
    nointerpolation float4 ink : TEXCOORD3;
    nointerpolation float4 ramp : TEXCOORD4;""",
    )
    src = replace(
        src,
        "    outv.iid = iid;\n    return outv;\n}\n\nfloat4 quad_fs",
        "    outv.iid = iid;\n"
        + (HERE / "solid_vertex.hlsl").read_text()
        + "    return outv;\n}\n\nfloat4 quad_fs",
    )
    key = "float4 quad_fs(QuadVOut inp) : SV_Target0 {\n"
    return replace(src, key, key + (HERE / "solid_fragment.hlsl").read_text())


def adapt(source, work):
    if source.name in automation.DIGESTS:
        return automation.stage(source, work)
    if source.name != "d3d12_win.c":
        return source
    win = package("ui") / "win"
    shader = (win / "shaders.hlsl").read_bytes()
    if sha256(shader).hexdigest() != HLSL:
        raise ValueError("Unrecognized Blood Windows shader")
    # Only the disposable IR export is modified. Installed sources and
    # compiler caches retain their package-lock hashes.
    native = work / "native"
    shutil.copytree(source.parent.parent, native, dirs_exist_ok=True)
    stage = native / "win"
    out = stage / "shaders.hlsl"
    out.write_text(
        shader_source(shader.decode("utf-8"))
        + (HERE / "flat.hlsl").read_text()
        + (HERE / "panel.hlsl").read_text(),
        encoding="utf-8",
    )
    dxil = stage / "shaders_dxil.inc"
    header = dxil.read_text()
    for entry, profile in [
        ("quad_vs", "vs_6_0"),
        ("quad_fs", "ps_6_0"),
        ("vibrancy_fs", "ps_6_0"),
        ("flat_vs", "vs_6_0"),
        ("flat_fs", "ps_6_0"),
        ("panel_vs", "vs_6_0"),
        ("panel_fs", "ps_6_0"),
    ]:
        blob = stage / (entry + ".dxil")
        subprocess.run(
            [
                "dxc",
                "-T",
                profile,
                "-E",
                entry,
                "-O3",
                "-WX",
                "-Qstrip_debug",
                "-Qstrip_reflect",
                "-Fo",
                blob,
                out,
            ],
            check=True,
        )
        data = blob.read_bytes()
        if data[:4] != b"DXBC":
            raise ValueError("Bad DXIL output")
        values = ",".join(f"0x{x:02x}" for x in data)
        header += f"\nstatic const uint8_t hero_dxil_{entry}[] = {{\n{values}\n}};\n"
    header = (
        "// BloodHeroUI fast interiors, built with the Windows SDK.\n"
        + header[header.index("#pragma once") :]
    )
    dxil.write_text(header)
    path = stage / source.name
    code = path.read_text()
    code = replace(
        code,
        "struct UiGpu {",
        """struct UiGpu {
    ID3D12Resource *hero_base;
    struct HeroSnapshot *hero_prev;""",
    )
    code = replace(
        code,
        "static void drop_targets(UiGpu *g) {",
        """static void drop_targets(UiGpu *g) {
    COM_RELEASE(g->hero_base);
    free(g->hero_prev);
    g->hero_prev=NULL;""",
    )
    code = replace(
        code,
        "uint64_t ui_gpu_render(",
        (HERE / "retained.inc").read_text() + "\nuint64_t ui_gpu_render(",
    )
    code = replace(
        code,
        "    ID3D12GraphicsCommandList_ClearRenderTargetView(g->cmd, rtv, clear_rgba, 0u, NULL);",
        """
    // DirectWrite adds glyphs on append-only shelves starting at y=1.
    // The pinned host dirties row zero precisely on a reset or full upload.
    const D3D12_RECT changed=hero_damage(g,clear_rgba[3]==0.0f,atlas_dirty && dy0==0,
        base_q,base_g,s_src,base_s,cn,base_g_bands,base_g_band_n,
        !base_ig && !base_t && !base_i);
    const bool reraster=changed.right>changed.left && changed.bottom>changed.top;
    if (changed.left || changed.top || changed.right!=(LONG)g->px_w || changed.bottom!=(LONG)g->px_h)
        hero_restore(g,rt_res);
    uint32_t cleared=0;
    while (cleared<base_q && hero_flat(g,g->quads+cleared)) {
        const QuadInst *q=g->quads+cleared;
        if (q->fill[3]!=1.0f || ui_draw_band(q->flags)!=0 ||
            q->rect[0]>0 || q->rect[1]>0 || q->rect[0]+q->rect[2]<g->width_pt ||
            q->rect[1]+q->rect[3]<g->height_pt) break;
        for (unsigned k=0;k<4;++k) clear_rgba[k]=(float)q->fill[k];
        ++cleared;
    }
    if (reraster)
        ID3D12GraphicsCommandList_ClearRenderTargetView(g->cmd,rtv,clear_rgba,1u,&changed);
""",
    )
    code = replace(
        code,
        "    draw_layer(\n        g, g->cmd, base_max_band",
        """    if (reraster) {
        ID3D12GraphicsCommandList_RSSetScissorRects(g->cmd,1u,&changed);
        draw_layer(
        g, g->cmd, base_max_band""",
    )
    code = replace(
        code,
        "    draw_layer(\n        g, g->cmd, ov_max_band",
        """
        hero_remember(g,rt_res,changed);
        ID3D12GraphicsCommandList_RSSetScissorRects(g->cmd,1u,&scissor);
    }
    draw_layer(
        g, g->cmd, ov_max_band""",
    )
    code = replace(
        code,
        "        if (atlas_dirty && dy1 > dy0) ui_text_mark_dirty_range(g->text, dy0, dy1);",
        """
        if (g->hero_prev) g->hero_prev->valid=false;
        if (atlas_dirty && dy1 > dy0) ui_text_mark_dirty_range(g->text, dy0, dy1);""",
    )
    code = replace(
        code,
        "    ID3D12PipelineState *quad_pso;",
        """    ID3D12PipelineState *hero_panel;
    ID3D12PipelineState *hero_flat;
    ID3D12PipelineState *quad_pso;""",
    )
    code = replace(
        code,
        "    COM_RELEASE(s->quad_pso);",
        """    COM_RELEASE(s->hero_panel);
    COM_RELEASE(s->hero_flat);
    COM_RELEASE(s->quad_pso);""",
    )
    code = replace(
        code,
        "    s->quad_pso     = make_pso",
        """
    // The extra quad interpolants change rasterized edge pixels on hardware D3D12.
    if (s->is_warp) {
        s->hero_panel = make_pso(s->device,s->root_sig,hero_dxil_panel_vs,
            sizeof(hero_dxil_panel_vs),hero_dxil_panel_fs,sizeof(hero_dxil_panel_fs),false);
        s->hero_flat = make_pso(s->device,s->root_sig,hero_dxil_flat_vs,
            sizeof(hero_dxil_flat_vs),hero_dxil_flat_fs,sizeof(hero_dxil_flat_fs),false);
        s->quad_pso = make_pso(s->device,s->root_sig,hero_dxil_quad_vs,
            sizeof(hero_dxil_quad_vs),hero_dxil_quad_fs,sizeof(hero_dxil_quad_fs),false);
        s->vibrancy_pso = make_pso(s->device,s->root_sig,hero_dxil_quad_vs,
            sizeof(hero_dxil_quad_vs),hero_dxil_vibrancy_fs,sizeof(hero_dxil_vibrancy_fs),true);
    } else {
    s->quad_pso     = make_pso""",
    )
    code = replace(code, "    s->tri_pso ", "    }\n    s->tri_pso ")
    code = replace(
        code,
        "static void draw_quads(",
        (HERE / "flat.inc").read_text() + "\nstatic void draw_quads(",
    )
    code = replace(
        code,
        "        bool is_vib = (g->quads[i].kind == 1u);",
        "        ID3D12PipelineState *pipeline=hero_pipe(g,g->quads+i);",
    )
    code = replace(
        code,
        "(g->quads[j].kind == 1u) == is_vib",
        "hero_pipe(g,g->quads+j) == pipeline",
    )
    code = replace(
        code,
        "cmd, is_vib ? g->shared->vibrancy_pso : g->shared->quad_pso",
        "cmd, pipeline",
    )
    code = replace(
        code,
        "        ID3D12GraphicsCommandList_SetPipelineState(cmd, pipeline);",
        "        if (!pipeline) { i=j; continue; }\n        ID3D12GraphicsCommandList_SetPipelineState(cmd, pipeline);",
    )
    code = replace(
        code,
        "struct UiGpu {",
        (HERE / "fence.inc").read_text()
        + "\nstruct UiGpu {\n    HeroTimings *hero_timings;",
    )
    code = replace(
        code,
        "    g->fence_ev = CreateEventW(NULL, FALSE, FALSE, NULL);",
        """
    if (g->headless && env_is_one("BLOODHERO_TRACE_GPU")) g->hero_timings=calloc(1,sizeof(HeroTimings));
    g->fence_ev = CreateEventW(NULL, FALSE, FALSE, NULL);""",
    )
    code = replace(
        code,
        "    release_gpu_objects(g, false);",
        """
    hero_flush(g->hero_timings,g->shared && g->shared->is_warp);
    release_gpu_objects(g, false);""",
    )
    code = replace(
        code,
        "    if (g->headless) wait_fence_value(g, sig);",
        """
    if (g->headless) wait_fence_value(g, sig);
    if (g->hero_timings && g->hero_timings->count<1024) {
        uint64_t completed=now_us();
        unsigned area=reraster?(unsigned)(changed.right-changed.left)*(unsigned)(changed.bottom-changed.top):0u;
        g->hero_timings->values[g->hero_timings->count++]=(HeroTiming){t1-t0,completed-t1,area,ov_q};
    }""",
    )
    code = replace(
        code, "0u, base_q, 0u, base_t,", "cleared, base_q-cleared, 0u, base_t,"
    )
    path.write_text(code, encoding="utf-8")
    return path


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ir", type=Path, required=True)
    parser.add_argument("-o", "--out", type=Path, required=True)
    args = parser.parse_args()
    compile_executable(args.ir, args.out, native_edit=adapt)
