#!/usr/bin/env python3
"""Build a zero-import ui.web application and stage the locked Blood browser runtime."""

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CACHE = Path(
    os.environ.get(
        "BLOOD_PKG_CACHE",
        Path(os.environ.get("LOCALAPPDATA", Path.home() / ".cache"))
        / "blood"
        / ("cache/v1/pkgs" if os.name == "nt" else "v1/pkgs"),
    )
)


def package(name):
    for record in (ROOT / "package.lock").read_text().split("LockedDep {")[1:]:
        if f'name: "{name}"' in record:
            digest = re.search('hash: "blake3:([0-9a-f]{64})"', record)[1]
            return CACHE / digest
    raise ValueError(f"Missing dependency {name}")


def replace(src, needle, replacement):
    if src.count(needle) != 1:
        raise ValueError(f"Blood host changed. Review adapter for {needle[:60]}")
    return src.replace(needle, replacement)


def adapt_window(src):
    src = replace(
        src,
        "      const flags = d.getUint8(A11Y.flags)",
        """      const flags = d.getUint8(A11Y.flags)
      const reserved = d.getUint16(A11Y.reserved, true)
      const padWord = d.getUint32(A11Y.pad, true)""",
    )
    src = replace(
        src,
        "        overlay: !!(flags & CTRL_OVERLAY),",
        """        passive: !!(reserved & 2),
        invalid: !!(flags & 64),
        multiline: !!(reserved & 1),
        textAlign: (reserved >>> 2) & 3,
        hiddenInk: !!(reserved & 16),
        pad: (reserved & 32) ? [padWord & 255, (padWord >>> 8) & 255, (padWord >>> 16) & 255, (padWord >>> 24) & 255] : null,
        overlay: !!(flags & CTRL_OVERLAY),""",
    )
    src = replace(
        src,
        "        const controls = readControls(buffer, nctrl, nnames)",
        """        const nodes = readControls(buffer, nctrl, nnames)
        const controls = nodes.filter(node => !node.passive)
        const labels = nodes.filter(node => node.passive && (!(flags & FLAG_MODAL) || node.overlay))""",
    )
    src = replace(
        src,
        "          controls,\n          surfaces,",
        "          controls, labels,\n          surfaces,",
    )
    src = replace(
        src,
        "        lastFocusRev = focusRev\n        return {\n          abi,",
        """        lastFocusRev = focusRev
        const theme = e.bloodhero_theme(handle) >>> 0
        return {
          abi, dark: !!(theme & 1), preset: (theme >>> 1) & 127, focusRGB: theme >>> 8,""",
    )
    return replace(
        src,
        "    get dead() { return dead },",
        """    get dead() { return dead },
    studio() {
      return guard(() => {
        ensurePlane(planes.input, 8192)
        const {ptr} = planes.input
        const n = e.bloodhero_studio(handle, ptr, 8192) >>> 0
        if (!n || n > 8192) throw Error('Invalid theme response')
        return JSON.parse(decoder.decode(new Uint8Array(e.memory.buffer, ptr, n)))
      })
    },
    configure(options) {
      const payload = encoder.encode(JSON.stringify(options))
      if (payload.length > 4096) return false
      return guard(() => {
        ensurePlane(planes.input, Math.max(payload.length, 1))
        new Uint8Array(e.memory.buffer, planes.input.ptr, payload.length).set(payload)
        return !!e.bloodhero_configure(handle, planes.input.ptr, payload.length)
      })
    },""",
    )


def adapt_host(src):
    src = replace(src, "font: 13px system-ui;", "font: 14px BloodInter,system-ui,sans-serif;")
    # Keep Blood's public ABI, clock, pointer queue, text and IME algorithms.
    src = replace(
        src,
        "    const nextS = Math.min(rawDpr || 1, 3)",
        """    // A standalone tile may be magnified well beyond its logical
    // size. Rasterize at the displayed density, including transform-only
    // resizes. Keep within a 4K frame and the portable 2D texture limit.
    const zoom = Math.max(1, (surface.getBoundingClientRect().width || 1) / (nextW || 1))
    const nextS = Math.min((rawDpr || 1) * zoom, 8192 / Math.max(1, nextW, nextH),
      Math.sqrt(8388608 / Math.max(1, nextW * nextH)))""",
    )
    src = replace(
        src,
        "if (typeof document !== 'undefined' && document.getElementById('surface')) {\n  start().catch(fail)\n}",
        "",
    )
    src = replace(
        src,
        "    teardown.announce = announcer.announce",
        """    teardown.announce = announcer.announce
    teardown.resize = resize
    teardown.studio = () => ui.studio()
    teardown.configure = options => {
      if (tornDown || ui.dead || !ui.configure(options)) return false
      return !!send()
    }
    if (opts.initial && !ui.configure(opts.initial)) throw Error('Unsupported gallery configuration')""",
    )
    src = replace(
        src,
        "      sync(frame, type === ev.down)",
        """      sync(frame, type === ev.down)
      opts.onFrame?.(frame, kind)""",
    )
    src = replace(src, "    fail(err)\n", "    opts.onError?.(err)\n    fail(err)\n")
    src = replace(
        src,
        "const keyCode = key => key === 'Enter' ? 13",
        """const navCodes = Object.freeze({ ArrowUp:63232, ArrowDown:63233, ArrowLeft:63234, ArrowRight:63235, Home:63273, End:63275, PageUp:63276, PageDown:63277 })
const keyCode = key => Object.hasOwn(navCodes, key) ? navCodes[key] : key === 'Enter' ? 13""",
    )
    src = replace(
        src,
        "      if (e.target.isComposing?.()) return",
        """      if (e.target.isComposing?.()) return
      if (e.target.tagName !== 'TEXTAREA' && ['ArrowDown','ArrowUp','Enter'].includes(e.key)) {
        e.preventDefault()
        send(ev.key, e.shiftKey ? 2 : 0, keyCode(e.key))
        return
      }""",
    )
    src = replace(
        src,
        "    listen(window, 'blur', () => { releasePointer(); send(ev.cancel) })",
        """    listen(window, 'keydown', e => {
      if ((e.ctrlKey || e.metaKey) && !e.isComposing && e.key.toLowerCase() === 'k') {
        e.preventDefault()
        if (!e.repeat) send(ev.key, e.ctrlKey ? 8 : 1, 107)
      }
    })
    listen(window, 'blur', () => { releasePointer(); send(ev.cancel) })""",
    )
    src = replace(
        src,
        "const isInputElement = node => !!node && (typeof HTMLInputElement !== 'undefined' ? node instanceof HTMLInputElement : node.tagName === 'INPUT')",
        "const isInputElement = node => !!node && (node.tagName === 'INPUT' || node.tagName === 'TEXTAREA')",
    )
    # Some embedded browser hosts update activeElement before delivering focus.
    # Establish admission for that exact, live DOM node without accepting stale edits.
    src = replace(
        src,
        "          return commit(cid, op, anchor, caret, text, basis)",
        """          if (lastFocus !== id && document.activeElement === b && b.isConnected && !b.disabled && !b.readOnly) {
            action(focus, id)
            if (lastFocus !== id || nodes.get(id) !== b) return false
          }
          return commit(cid, op, anchor, caret, text, basis)""",
    )
    src = replace(
        src,
        "    const code = keyCode(e.key)",
        """    const code = keyCode(e.key)
    if (code && e.target === document.activeElement && e.target.dataset?.id && !e.target.disabled) {
      const owner = BigInt('0x' + e.target.dataset.id)
      if (lastFocus !== owner && nodes.get(owner) === e.target) action(focus, owner)
    }""",
    )
    src = replace(
        src, "function create(id, input) {", "function create(id, input, multiline) {"
    )
    src = replace(
        src,
        "document.createElement(input ? 'input' : 'button')",
        "document.createElement(multiline ? 'textarea' : input ? 'input' : 'button')",
    )
    src = replace(
        src,
        "        const input = c.role === ROLE.textField",
        """        const input = c.role === ROLE.textField
        const multiline = input && c.multiline""",
    )
    src = replace(
        src,
        "if (b && input !== isInputElement(b))",
        """if (b && (input !== isInputElement(b) || multiline !== (b.tagName === 'TEXTAREA')))""",
    )
    src = replace(
        src, "b ??= create(c.id, input)", "b ??= create(c.id, input, multiline)"
    )
    src = replace(
        src,
        "        if (b.ariaLabel !== c.name) b.ariaLabel = c.name",
        """        const name = c.name || c.value
        if (b.ariaLabel !== name) b.ariaLabel = name""",
    )
    src = replace(
        src,
        "        if (input) b.syncEditor(c, frame)",
        """        if (input) {
          b.placeholder = c.name
          const align = c.textAlign === 1 ? 'center' : c.textAlign === 2 ? 'right' : 'left'
          if (b.style.textAlign !== align) b.style.textAlign = align
          const pad = c.pad ? `${c.pad[0]}px ${c.pad[1]}px ${c.pad[2]}px ${c.pad[3]}px` : ''
          if (b._bloodPad !== pad) { b._bloodPad = pad; b.style.padding = pad }
          if (c.hiddenInk) { if (!b.dataset.hiddenInk) b.dataset.hiddenInk = '1' }
          else if (b.dataset.hiddenInk) delete b.dataset.hiddenInk
          b.syncEditor(c, frame)
        }
        if (!input && (c.flags & 8) && c.value === 'Busy') b.setAttribute('aria-busy','true')
        else b.removeAttribute('aria-busy')
        if (c.invalid) b.setAttribute('aria-invalid','true')
        else b.removeAttribute('aria-invalid')""",
    )
    # Blood 0.0.23 gives both checkboxes and switches the native Switch
    # role. Carry the platform state into DOM roles without inspecting labels.
    src = replace(
        src,
        "        const isPlainButton = !input && c.role !== ROLE.switch",
        """        const isRadio = !input && c.role !== ROLE.switch && !!(c.flags & A11Y_FLAG.selectable) && c.value === 'Radio option'
        const isPlainButton = !input && c.role !== ROLE.switch && !isRadio""",
    )
    src = replace(
        src,
        "        if (isPlainButton && (c.flags & A11Y_FLAG.expanded)) b.setAttribute('aria-expanded', 'true')",
        """        if (isPlainButton && (c.flags & A11Y_FLAG.expanded)) b.setAttribute('aria-expanded', 'true')
        else if (isPlainButton && c.value === 'Collapsed') b.setAttribute('aria-expanded', 'false')""",
    )
    src = replace(
        src,
        """        if (c.role === ROLE.switch) {
          const wantRole = isMixedSwitch ? 'checkbox' : 'switch'""",
        """        if (c.role === ROLE.switch || isRadio) {
          const wantRole = isRadio ? 'radio' : isMixedSwitch || !c.value ? 'checkbox' : 'switch'""",
    )
    return replace(
        src,
        "        const desc = !input && c.value && c.value !== c.name && !isMixedSwitch ? c.value : ''",
        "        const desc = isPlainButton && c.value && c.value !== c.name ? c.value : ''",
    )


def gpu_text(src):
    # Keep Blood's shape, clipping and layout code intact. The browser
    # compositor must not read its own WebGPU presentation canvas between
    # bands. Insert the text pipeline at the native band boundary instead.
    src = (
        "import { makeTextAtlas, paintLines } from './atlas.js'\n"
        "import { frostOpacity, makeFrost } from './frost.js'\n" + src
    )
    src = replace(
        src,
        "      gpu.configure({ device, format, viewFormats: [target], alphaMode: 'premultiplied' })",
        """      gpu.configure({ device, format, viewFormats: [target], alphaMode: 'premultiplied',
        usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING })""",
    )
    src = replace(
        src,
        "  const encodeLayers = (command, view, layers) => {",
        "  const encodeLayers = (command, view, layers, loadOp = 'clear') => {",
    )
    src = replace(
        src,
        "      view, loadOp: 'clear', clearValue:",
        "      view, loadOp, clearValue:",
    )
    src = replace(
        src, "      bounds, radii, band,", "      bounds, radii, band, alpha,"
    )
    src = replace(
        src,
        "      const format = navigator.gpu.getPreferredCanvasFormat()",
        """      device.addEventListener('uncapturederror', event => {
        if (!destroyed) fail(Error('WebGPU: ' + event.error.message))
      })
      const format = navigator.gpu.getPreferredCanvasFormat()""",
    )
    src = replace(
        src,
        "  const allocate = (size, usage) => device.createBuffer",
        "  const [text, frost] = await Promise.all([makeTextAtlas(device, format, paintRun), makeFrost(device, format)])\n"
        "  const allocate = (size, usage) => device.createBuffer",
    )
    src = replace(
        src,
        "    try { uniforms.destroy?.() } catch {}",
        "    text.destroy()\n    frost.release()\n    try { uniforms.destroy?.() } catch {}",
    )
    src = replace(
        src,
        "  return { prepare, encodeLayers, submitLayers, destroy }",
        "  return { prepare, encodeLayers, submitLayers, text, frost, destroy }",
    )
    src = replace(
        src,
        """      if (!layer.qTotal && !layer.sTotal) continue
      const max = Math.max(layer.qMax, layer.sMax)""",
        """      const max = Math.max(layer.qMax, layer.sMax, text.plan.max[layer.plane])""",
    )
    src = replace(
        src,
        "        if (sn > 0) queue('stroke', layer.sFirst ? layer.sFirst[b] : layer.sBase, sn)",
        """        if (sn > 0) queue('stroke', layer.sFirst ? layer.sFirst[b] : layer.sBase, sn)
        const key = layer.plane * 256 + b
        if (text.plan.counts[key]) {
          flush()
          text.draw(pass, key)
          activeKind = null
        }""",
    )
    src = replace(
        src,
        "        const makeLayer = wantOverlay => ({",
        """        const makeLayer = wantOverlay => ({
          plane: wantOverlay ? 1 : 0,""",
    )
    a = src.index("        const baseShapes = part.baseCount")
    b = src.index("        const makeLayer = wantOverlay", a)
    src = src[:a] + src[b:]
    a = src.index("        // When a shape in a higher band")
    b = src.index("      const destroy = () =>", a)
    return (
        src[:a]
        + """        const mixed = showShapes && showLabels && !!baseInk
        passApi.text.prepare(mixed ? frame.runs : [], back.width, back.height, scale)
        const baseView = gpu.getCurrentTexture().createView({ format: target })
        const command = device.createCommandEncoder()
        // Blend on the linear render target. A second canvas is required
        // only when HTML editors or embedded surfaces live between layers.
        const hasOv = ovLayer.qTotal + ovLayer.sTotal > 0 || passApi.text.plan.max[1] >= 0
        const split = overlayGpu && hasOv && (
          frame.controls.some(c => c.role === ROLE.textField && !c.overlay) ||
          frame.surfaces.some(s => s.visible && !s.overlay))
        const strength = !split && ovLayer.qTotal ? frostOpacity(frame, w, h, decodeHalf) : 0
        if (strength) {
          passApi.encodeLayers(command, baseView, [baseLayer])
          passApi.frost.encode(command, baseView, w, h, strength)
          passApi.encodeLayers(command, baseView, [ovLayer], 'load')
        } else if (split) {
          passApi.encodeLayers(command, baseView, [baseLayer])
        } else {
          passApi.encodeLayers(command, baseView, [baseLayer, ovLayer])
        }
        if (split || overlayDirty) {
          const ovView = overlayGpu.getCurrentTexture().createView({ format: target })
          passApi.encodeLayers(command, ovView, split ? [ovLayer] : [])
        }
        overlayDirty = !!split
        device.queue.submit([command.finish()])
        if (!strength && frame.wakeup.kind !== 'now') passApi.frost.release()
        // The labels-only inspector still uses Blood's original Canvas painter.
        if (!mixed || inkDirty) {
          const runs = mixed ? [] : frame.runs
          if (baseInk) labels(baseInk, runs, w, h, scale, overlayGpu ? 'base' : 'all', true)
          if (overlayInk) labels(overlayInk, runs, w, h, scale, 'overlay', true)
          inkDirty = !mixed
        }
        return true
      }
"""
        + src[b:]
    )


def adapt_render(src):
    if src.count("{s}px system-ui,sans-serif") != 5:
        raise ValueError("Check upstream sans-serif face bindings")
    src = src.replace("{s}px system-ui,sans-serif", "{s}px BloodInter,system-ui,sans-serif")
    src = gpu_text(src)
    src = replace(
        src,
        "        ctx.fillStyle = color(p + QUAD.fill)",
        """        // A neutral full-screen dimmer is encoded for linear-light
        // blending. Canvas 2D composites its CSS layers in display sRGB.
        const fill = p + QUAD.fill
        if ((flags & QUAD_OVERLAY) && kind === QUAD_KIND.rect && x === 0 && y === 0 &&
            Math.round(w * scale) === ctx.canvas.width && Math.round(h * scale) === ctx.canvas.height &&
            half(fill) === 0 && half(fill + 2) === 0 && half(fill + 4) === 0) {
          ctx.fillStyle = 'rgba(0,0,0,' + (1 - linToSrgbByte(1 - half(fill + 6))/255) + ')'
        } else ctx.fillStyle = color(fill)""",
    )
    src = replace(
        src,
        "  let baseDirty = false\n  const draw = (frame, w, h, scale, targets = null) => {",
        """  let baseDirty = false, previousFrost = 0
  const draw = (frame, w, h, scale, targets = null) => {
    const strength = ovCtx ? frostOpacity(frame, w, h, decodeHalf) : 0
    if (strength !== previousFrost) {
      const style = strength ? 'blur(' + (22 * strength) + 'px)' : ''
      ovCtx.canvas.style.backdropFilter = style
      previousFrost = strength
    }""",
    )
    src = replace(
        src,
        "      let overlayDirty = false\n      const draw =",
        "      let overlayDirty = false, inkDirty = false\n      const draw =",
    )
    # The zero-import ui.web host estimates one average advance per scalar. Fit
    # actual system glyphs in the measured run to avoid clipping wide capitals.
    # Retain the host's line break and clip rectangles including rounded corners.
    a = src.index("    // Intersect with the shifted screen-space run box")
    b = src.index("    if (", a)
    src = (
        src[:a]
        + "    // Respect the original clip and fit system glyphs to the declared advance.\n"
        + src[b:]
    )
    src = replace(
        src, "      ink.fillText(text, tx, 0)", "      ink.fillText(text, tx, 0, w)"
    )
    return replace(
        src,
        "      ink.fillText(text, tx, cy)",
        "      paintLines(ink, r, tx, cy, scale)",
    )


def build(out, module=None):
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="bloodhero-wasm-") as tmp:
        stage = Path(tmp)
        if module:
            shutil.copyfile(module, stage / "surface.wasm")
        else:
            subprocess.run(
                [
                    "blood",
                    "build",
                    "gallery",
                    "--emit",
                    "cdylib",
                    "--target",
                    "wasm32-unknown-unknown",
                    "-o",
                    str(stage / "surface.wasm"),
                ],
                cwd=ROOT,
                check=True,
            )
        for file in [
            "abi.js",
            "editor.js",
            "host.js",
            "render.js",
            "trap.js",
            "window.js",
        ]:
            src = (package("ui.web") / "js" / file).read_text()
            if file == "window.js":
                src = adapt_window(src)
            if file == "render.js":
                src = adapt_render(src)
            if file == "host.js":
                src = adapt_host(src)
            (stage / file).write_text(src)
        shutil.copyfile(package("ui") / "linux/shaders.wgsl.inc", stage / "ui.wgsl")
        for path in (ROOT / "gallery/browser").iterdir():
            if path.is_file() and path.suffix in {".html", ".css", ".js"}:
                shutil.copyfile(path, stage / path.name)
        fonts = ROOT / "assets" / "inter"
        shutil.copyfile(fonts / "inter-latin.woff2", stage / "inter-latin.woff2")
        (stage / "NOTICE.txt").write_bytes(
            (ROOT / "NOTICE").read_bytes() + b"\n\n" + (fonts / "OFL.txt").read_bytes()
        )
        digest = hashlib.sha256()
        for file in sorted(stage.iterdir()):
            digest.update(file.name.encode())
            digest.update(file.read_bytes())
        stamp = digest.hexdigest()[:16]
        (stage / "bundle.json").write_text(
            json.dumps({"id": stamp, "bytes": (stage / "surface.wasm").stat().st_size})
            + "\n"
        )
        for file in sorted(stage.iterdir(), key=lambda x: x.name == "index.html"):
            shutil.copyfile(file, out / file.name)
        print(
            f"Gallery {stamp} · {(out / 'surface.wasm').stat().st_size} bytes · {out}"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ROOT / "dist/wasm32-web")
    parser.add_argument("--module", type=Path, help="Stage an already-built module")
    args = parser.parse_args()
    build(args.out.resolve(), args.module)
